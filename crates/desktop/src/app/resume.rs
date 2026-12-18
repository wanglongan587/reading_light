use super::*;
use glow_core::{
    Book,
    book_context::{self, SpoilerSafeContext},
};

#[derive(Clone, PartialEq, Eq)]
pub(super) struct BookSource {
    id: String,
    modified: std::time::SystemTime,
    len: u64,
}

impl BookSource {
    pub(super) fn read(path: &std::path::Path, id: &str) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        Some(Self {
            id: id.to_owned(),
            modified: metadata.modified().ok()?,
            len: metadata.len(),
        })
    }
}

// Only for on-screen previews. Authorization for AI requests still verifies the
// current file and position independently, including when a reply arrives.
type PreviewLoadResult = (
    SpoilerSafeContext,
    Option<usize>,
    Option<usize>,
    Option<String>,
);

struct PreviewInput {
    source: Option<BookSource>,
    title: String,
    author: String,
    cfi: Option<String>,
    chapter: Option<String>,
    progress: Option<f32>,
    highlights: Vec<(String, bool)>,
}

impl PreviewInput {
    fn matches(&self, source: &Option<BookSource>, book: &Book) -> bool {
        self.source == *source
            && self.title == book.title
            && self.author == book.author
            && self.cfi.as_ref() == book.location.as_ref().map(|l| &l.cfi)
            && self.chapter == book.chapter
            && self.progress == book.progress
            && self
                .highlights
                .iter()
                .map(|(cfi, empty)| (cfi, *empty))
                .eq(book
                    .highlights
                    .iter()
                    .map(|h| (&h.cfi, h.text.trim().is_empty())))
    }

    fn load(&self, path: PathBuf) -> Option<PreviewLoadResult> {
        let parsed = book_context::parse_epub_book(&fs::read(path).ok()?).ok()?;
        let ctx = book_context::context_from_parsed(
            &parsed,
            &self.title,
            &self.author,
            self.cfi.as_deref(),
            self.chapter.as_deref(),
            self.progress,
        )
        .ok()?;
        // At the opening character of a chapter, the spoiler context's recent_tail
        // deliberately falls back to the previous chapter for AI safety. The shelf
        // preview should instead show the opening of the chapter named above it.
        // Only show the chapter opening when the boundary is trustworthy: a fresh
        // book at 0% (progress <= 1%) or a resolved boundary with verified read text.
        // A CFI at offset 0 that conflicts with progress > 0 resolves to the earliest
        // boundary and must not leak unread chapter text into the shelf preview.
        let boundary_consistent = ctx.progress_percent > 0 || self.progress.unwrap_or(0.0) <= 0.01;
        let chapter_start_excerpt = if boundary_consistent {
            parsed
                .chapter(ctx.cutoff_chapter_index)
                .and_then(chapter_opening_excerpt)
        } else {
            None
        };
        let near_tail = ReadingApp::resume_excerpt(&ctx);
        // At the exact chapter opening, the spoiler context's `recent_tail`
        // intentionally falls back to the previous chapter; prefer the opening
        // of the chapter named on the card. Mid-chapter, prefer the verified
        // tail and only fall back to the chapter opening when the tail has no
        // prose yet (e.g. boundary sits on a heading or first paragraph CFI).
        let excerpt = if ctx.cutoff_char_offset == 0 && boundary_consistent {
            chapter_start_excerpt.or(near_tail)
        } else {
            near_tail.or(chapter_start_excerpt)
        };
        let mut latest = None;
        let mut nonempty = None;
        for (index, (cfi, empty)) in self.highlights.iter().enumerate().rev() {
            if book_context::cfi_within_parsed_boundary(&parsed, cfi, &ctx) {
                latest.get_or_insert(index);
                if !empty {
                    nonempty = Some(index);
                    break;
                }
            }
        }
        Some((ctx, latest, nonempty, excerpt))
    }
}

fn chapter_opening_excerpt(chapter: &glow_core::book_context::BookChapter) -> Option<String> {
    let title = chapter.title.trim();
    let mut picked: Vec<&str> = Vec::new();
    for para in &chapter.paragraphs {
        let clean = para.trim();
        if clean.is_empty() || clean == title {
            continue;
        }
        picked.push(clean);
        if picked.iter().map(|p| p.chars().count()).sum::<usize>() >= 120 || picked.len() >= 2 {
            break;
        }
    }
    if picked.is_empty() && !chapter.text.trim().is_empty() {
        picked.push(chapter.text.trim());
    }
    let joined = picked.join(" ");
    let trimmed = joined.trim();
    if trimmed.is_empty() {
        None
    } else if trimmed.chars().count() > 176 {
        Some(format!(
            "{}…",
            trimmed.chars().take(176).collect::<String>().trim_end()
        ))
    } else {
        Some(trimmed.to_owned())
    }
}

pub(super) struct ShelfExcerptCache {
    pub(super) book_id: String,
    input: Arc<PreviewInput>,
    pub(super) context: Option<SpoilerSafeContext>,
    pub(super) excerpt: Option<String>,
    pub(super) latest: Option<usize>,
    pub(super) nonempty: Option<usize>,
}

impl ShelfExcerptCache {
    fn apply(
        &mut self,
        (context, latest, nonempty, excerpt): (
            SpoilerSafeContext,
            Option<usize>,
            Option<usize>,
            Option<String>,
        ),
    ) {
        self.excerpt = excerpt;
        self.context = Some(context);
        self.latest = latest;
        self.nonempty = nonempty;
    }
}

impl ReadingApp {
    pub(super) fn ensure_resume_preview(&mut self, cx: &mut Context<Self>) {
        let book =
            if self.page == Page::Reader {
                self.store.state.books.iter().find(|b| {
                    Some(&b.id) == self.active_book.as_ref() && self.is_reunion_eligible(b)
                })
            } else {
                self.current_study_resume_book().map(|(_, b)| b)
            };
        let Some(book) = book else {
            if self.page == Page::Shelf {
                self.shelf_excerpt_cache = None;
            }
            return;
        };
        let path = self
            .store
            .root
            .join("books")
            .join(&book.id)
            .join("book.epub");
        let source = BookSource::read(&path, &book.id);
        if self
            .shelf_excerpt_cache
            .as_ref()
            .is_some_and(|cache| cache.book_id == book.id && cache.input.matches(&source, book))
        {
            return;
        }
        let input = Arc::new(PreviewInput {
            source,
            title: book.title.clone(),
            author: book.author.clone(),
            cfi: book.location.as_ref().map(|l| l.cfi.clone()),
            chapter: book.chapter.clone(),
            progress: book.progress,
            highlights: book
                .highlights
                .iter()
                .map(|h| (h.cfi.clone(), h.text.trim().is_empty()))
                .collect(),
        });
        self.shelf_excerpt_cache = Some(ShelfExcerptCache {
            book_id: book.id.clone(),
            input: input.clone(),
            context: None,
            excerpt: None,
            latest: None,
            nonempty: None,
        });
        let Some(source) = &input.source else { return };
        // Tiny bundled essays can finish in the same layout pass. This keeps
        // the controls below the excerpt stable on the first interactive frame.
        if source.len <= 8192 && input.highlights.len() <= 4 {
            if let Some(result) = input.load(path)
                && let Some(cache) = &mut self.shelf_excerpt_cache
            {
                cache.apply(result);
            }
            return;
        }
        let request = input.clone();
        let task = cx
            .background_executor()
            .spawn(async move { request.load(path) });
        cx.spawn(async move |this, cx| {
            let Some(result) = task.await else {
                return;
            };
            let _ = this.update(cx, |app, cx| {
                let Some(cache) = &mut app.shelf_excerpt_cache else {
                    return;
                };
                // A rewind, book change or replacement invalidates pending work too.
                if !Arc::ptr_eq(&cache.input, &input) {
                    return;
                }
                cache.apply(result);
                if matches!(app.page, Page::Shelf | Page::Reader) {
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
