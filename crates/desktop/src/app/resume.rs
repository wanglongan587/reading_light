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

    fn load(&self, path: PathBuf) -> Option<(SpoilerSafeContext, Option<usize>, Option<usize>)> {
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
        Some((ctx, latest, nonempty))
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
        (context, latest, nonempty): (SpoilerSafeContext, Option<usize>, Option<usize>),
    ) {
        self.excerpt = ReadingApp::resume_excerpt(&context);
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
