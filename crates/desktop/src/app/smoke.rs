use super::*;
use std::sync::atomic::Ordering;

impl ReadingApp {
    fn smoke_artifacts_dir(&self) -> PathBuf {
        std::env::var_os("GLOW_SMOKE_ARTIFACTS_DIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| self.store.root.join("artifacts"))
    }

    fn smoke_capture(&self, window: &mut Window, name: &str) {
        let dir = self.smoke_artifacts_dir();
        if let Err(err) = fs::create_dir_all(&dir) {
            eprintln!("Native visual capture dir error ({name}): {err}");
            return;
        }
        match window.render_to_image() {
            Ok(image) => {
                if let Err(err) = image.save(dir.join(format!("{name}.png"))) {
                    eprintln!("Native visual capture save error ({name}): {err}");
                }
            }
            Err(err) => eprintln!("Native visual capture ({name}): {err}"),
        }
    }

    fn smoke_advance(&mut self, next_step: u8, cx: &mut Context<Self>) {
        self.smoke_step = next_step;
        self.smoke_step_started = Instant::now();
        self.smoke_target_render = self.smoke_render_count;
        cx.notify();
    }

    fn smoke_fail(&mut self, window: &mut Window, cx: &mut Context<Self>, tag: &str, msg: &str) {
        self.smoke_capture(window, tag);
        self.smoke_dump_error_context(window, cx, tag);
        eprintln!("GLOW_SMOKE_FAILED {msg}");
        crate::SMOKE_FAILED.store(true, Ordering::SeqCst);
        self.save();
        cx.quit();
    }

    fn smoke_log_webview_probe(&self, cx: &Context<Self>, tag: &'static str) {
        if let Some(view) = &self.webview {
            let js = "window.__glowDebug?JSON.stringify(window.__glowDebug()):'no-debug-probe'";
            let _ = view
                .read(cx)
                .raw()
                .evaluate_script_with_callback(js, move |value| {
                    println!("GLOW_SMOKE webview_probe[{tag}] {value}");
                });
        }
    }

    fn smoke_request_restore_probe(
        &self,
        cx: &Context<Self>,
        tag: &'static str,
        pre_cfi: &str,
        expected_mode: &str,
    ) {
        if let Ok(mut slot) = self.smoke_restore_probe.lock() {
            *slot = None;
        }
        if let Some(view) = &self.webview {
            let pre_json = serde_json::to_string(pre_cfi).unwrap_or_else(|_| "\"\"".into());
            let mode_json = serde_json::to_string(expected_mode).unwrap_or_else(|_| "\"\"".into());
            let js = format!(
                "window.__glowCheckRestore?JSON.stringify(window.__glowCheckRestore({pre_json},{mode_json})):'no-check-probe'"
            );
            let slot = self.smoke_restore_probe.clone();
            let _ = view
                .read(cx)
                .raw()
                .evaluate_script_with_callback(&js, move |value| {
                    if let Ok(mut guard) = slot.lock() {
                        *guard = Some((tag.to_owned(), value));
                    }
                });
        }
    }

    fn smoke_take_restore_probe(&self, expected_tag: &str) -> Option<serde_json::Value> {
        let raw = {
            let mut guard = self.smoke_restore_probe.lock().ok()?;
            match guard.as_ref() {
                Some((tag, _)) if tag == expected_tag => guard.take().map(|(_, v)| v)?,
                _ => return None,
            }
        };
        let parsed: serde_json::Value = serde_json::from_str(&raw).ok()?;
        match parsed {
            serde_json::Value::String(inner) => serde_json::from_str(&inner).ok(),
            other => Some(other),
        }
    }

    /// On failure, persist the raw reader context (current page/href/cfi,
    /// searching state, last WebView error) to stderr and the artifacts dir so
    /// CI failures can be traced back to the failing navigation (issue #15).
    fn smoke_enter_step40(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let drawer_before = self.drawer.clone();
        let pre_cfi = self
            .store
            .state
            .books
            .iter()
            .find(|b| Some(&b.id) == self.active_book.as_ref())
            .and_then(|b| b.location.as_ref())
            .map(|l| l.cfi.clone())
            .unwrap_or_default();
        self.smoke_step40_drawer_before = drawer_before.clone();
        self.smoke_step40_pre_cfi = pre_cfi.clone();
        self.smoke_expected_mode = self.store.state.mode.clone();
        self.smoke_target_location_seq = self.smoke_location_seq;
        let req_before = self.request;
        self.act(Action::CloseEcho, window, cx);
        if self.request == req_before {
            // Drawer was already empty so CloseEcho did not send Restore; explicitly
            // request a same-session position sync using the frozen v1 Restore command (P1-12).
            self.send(BridgeCommand::Restore {}, cx);
            self.smoke_step40_cmd_sent = "explicit_restore".into();
        } else {
            self.smoke_step40_cmd_sent = "close_echo_restore".into();
        }
        self.smoke_step40_req_id = self.request;
        println!(
            "GLOW_SMOKE step40_enter drawer_before={:?} session={} cmd_sent={} req_id={} pre_loc_seq={} pre_cfi={:?}",
            drawer_before,
            self.session,
            self.smoke_step40_cmd_sent,
            self.smoke_step40_req_id,
            self.smoke_target_location_seq,
            pre_cfi,
        );
        self.smoke_advance(40, cx);
    }

    fn smoke_dump_error_context(&mut self, window: &Window, cx: &Context<Self>, tag: &str) {
        let active = self
            .store
            .state
            .books
            .iter()
            .find(|book| Some(&book.id) == self.active_book.as_ref());
        let cfi = active
            .and_then(|book| book.location.as_ref())
            .map(|location| location.cfi.as_str())
            .unwrap_or("");
        let chapter = active
            .and_then(|book| book.chapter.as_deref())
            .unwrap_or("");
        let vp = window.viewport_size();
        let context = format!(
            "step={} page={:?} drawer={} opened={} session={} req_id={} last_event={} last_cmd={} confirmed={} step40_drawer={:?} step40_cmd={} step40_req_id={} searching={} search_results={} mode={} font_size={:?} viewport={:.0}x{:.0} narrow={} scale={} loc_seq={} target_loc_seq={} cfi={:?} chapter={:?} toc={} error={:?} last_reader_error={:?}",
            self.smoke_step,
            self.page,
            self.drawer,
            self.opened,
            self.session,
            self.request,
            self.last_event,
            self.smoke_last_command,
            self.session_location_confirmed,
            self.smoke_step40_drawer_before,
            self.smoke_step40_cmd_sent,
            self.smoke_step40_req_id,
            self.searching,
            self.search_results.len(),
            self.store.state.mode,
            self.store.state.reader_font_size,
            f32::from(vp.width),
            f32::from(vp.height),
            self.is_narrow_reader(window),
            window.scale_factor(),
            self.smoke_location_seq,
            self.smoke_target_location_seq,
            cfi,
            chapter,
            self.toc.len(),
            self.error,
            self.smoke_last_reader_error,
        );
        eprintln!("GLOW_SMOKE_CONTEXT {context}");
        let dir = self.smoke_artifacts_dir();
        if fs::create_dir_all(&dir).is_ok() {
            let path = dir.join(format!("{tag}-context.txt"));
            if let Err(err) = fs::write(&path, format!("{context}\n")) {
                eprintln!("Native smoke context write error: {err}");
            }
        }
        // Also pull the WebView-side failure trail (last failing command,
        // underlying reason, current cfi/href). The callback arrives on the
        // WebView thread, so write the artifact directly from there.
        if let Some(view) = &self.webview {
            let js = "window.ipc&&window.__glowDebug?JSON.stringify(window.__glowDebug()):'no-debug-probe'";
            let path = dir.join(format!("{tag}-webview.txt"));
            let result = view
                .read(cx)
                .raw()
                .evaluate_script_with_callback(js, move |value| {
                    eprintln!("GLOW_SMOKE_WEBVIEW_CONTEXT {value}");
                    let _ = fs::write(&path, format!("{value}\n"));
                });
            if let Err(err) = result {
                eprintln!("Native smoke webview context probe error: {err}");
            }
        }
    }

    pub(super) fn smoke_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.smoke_global_started.elapsed() > Duration::from_secs(75) {
            let tag = format!("failure-timeout-step-{}", self.smoke_step);
            let msg = format!(
                "global_timeout step={} error={:?}",
                self.smoke_step, self.error
            );
            self.smoke_fail(window, cx, &tag, &msg);
            return;
        }
        if self.smoke_step_started.elapsed() > Duration::from_secs(20) {
            let tag = format!("failure-timeout-step-{}", self.smoke_step);
            let msg = format!(
                "step_timeout step={} error={:?}",
                self.smoke_step, self.error
            );
            self.smoke_fail(window, cx, &tag, &msg);
            return;
        }
        if self.smoke_step > 0
            && let Some(err) = self.error.clone()
        {
            let tag = format!("failure-error-step-{}", self.smoke_step);
            let msg = format!("error step={} error={err}", self.smoke_step);
            self.smoke_fail(window, cx, &tag, &msg);
            return;
        }

        let active_book = self
            .store
            .state
            .books
            .iter()
            .find(|book| Some(&book.id) == self.active_book.as_ref());
        let active_has_location = active_book.and_then(|b| b.location.as_ref()).is_some();
        let active_progress = active_book.and_then(|b| b.progress);

        match self.smoke_step {
            0 => {
                self.store.state.privacy_seen = true;
                // The native smoke test must be hermetic: it never calls a real AI provider.
                // The mood worker is replaced with a deterministic fake unless the operator
                // explicitly opts into the real one with GLOW_SMOKE_REAL_MOOD=1.
                if std::env::var_os("GLOW_SMOKE_REAL_MOOD").is_none() {
                    self.custom_mood_worker_override = true;
                    self.mood_worker = |_, _| {
                        Ok(EchoResult {
                            quotes: vec![],
                            reply: "这是原生端到端测试生成的模拟回复。书页、书签和日记保存流程均已走通。"
                                .into(),
                            demo: false,
                        })
                    };
                    println!("GLOW_SMOKE mock_mood");
                }
                if std::env::var_os("GLOW_SMOKE_REAL_AUDIO").is_none() {
                    println!("GLOW_SMOKE mock_radio");
                }
                if let Some(path) = std::env::var_os("GLOW_SMOKE_IMPORT") {
                    match self.store.import_book(&PathBuf::from(path), None) {
                        Ok(id) => {
                            self.active_book = Some(id);
                            println!("GLOW_SMOKE external_import_ok");
                        }
                        Err(error) => {
                            self.error = Some(error.to_string());
                            eprintln!("GLOW_SMOKE external_import_failed: {error}");
                        }
                    }
                }
                self.smoke_advance(10, cx);
            }
            10 if self.smoke_render_count > self.smoke_target_render
                && self.store.state.privacy_seen
                && !self.store.state.books.is_empty() =>
            {
                self.smoke_capture(window, "shelf");
                if let Some(b) = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|book| Some(&book.id) == self.active_book.as_ref())
                    .or_else(|| self.store.state.books.first())
                {
                    let id = b.id.clone();
                    if std::env::var_os("GLOW_SMOKE_DEFER_OPEN").is_some() {
                        cx.defer_in(window, move |this, window, cx| {
                            this.act(Action::Open(id), window, cx);
                        });
                    } else {
                        self.act(Action::Open(id), window, cx);
                    }
                    self.smoke_advance(1, cx);
                }
            }
            1 if self.opened => {
                let vp = window.viewport_size();
                println!(
                    "GLOW_SMOKE opened toc={} scale={} viewport={:.0}x{:.0} narrow={} loc_seq={}",
                    self.toc.len(),
                    window.scale_factor(),
                    f32::from(vp.width),
                    f32::from(vp.height),
                    self.is_narrow_reader(window),
                    self.smoke_location_seq,
                );
                self.smoke_target_location_seq = self.smoke_location_seq;
                if let Some(entry) = self.toc.get(3).or_else(|| self.toc.first()) {
                    self.act(Action::Locate(entry.href.clone()), window, cx);
                }
                self.smoke_advance(12, cx);
            }
            12 if self.opened
                && ((self.toc.is_empty() && active_has_location)
                    || self.smoke_location_seq > self.smoke_target_location_seq) =>
            {
                if let Some(view) = &self.webview {
                    let script = r#"(()=>{let tries=0;const timer=setInterval(()=>{if(++tries>100){clearInterval(timer);return;}const docs=Array.from(document.querySelectorAll('iframe')).map(f=>f.contentDocument).filter(d=>d?.documentElement?.dataset.glowBound==='yes');const d=docs.find(d=>Array.from(d.querySelectorAll('p')).some(p=>p.textContent.trim().length>12));if(!d)return;const p=Array.from(d.querySelectorAll('p')).find(p=>p.textContent.trim().length>12);const r=d.createRange();r.selectNodeContents(p);const s=d.getSelection();s.removeAllRanges();s.addRange(r);p.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));setTimeout(()=>{const button=document.querySelector('#echo');if(!button.hidden){clearInterval(timer);button.click();}},60);},150);})()"#;
                    if let Err(e) = view.read(cx).raw().evaluate_script(script) {
                        self.error = Some(e.to_string());
                    }
                }
                self.smoke_advance(11, cx);
            }
            11 if self.echo.is_some() => {
                self.act(Action::SaveEchoToJournal, window, cx);
                println!("GLOW_SMOKE selected_echo journal_saved");
                self.smoke_advance(37, cx);
            }
            37 if self.smoke_render_count > self.smoke_target_render
                && self.drawer == "echo"
                && self.echo_saved
                && self.smoke_step_started.elapsed() >= Duration::from_millis(250) =>
            {
                self.smoke_capture(window, "echo-panel");
                self.smoke_narrow_reflow_cfi = active_book
                    .and_then(|b| b.location.as_ref())
                    .map(|l| l.cfi.clone())
                    .unwrap_or_default();
                self.act(Action::Highlight, window, cx);
                self.act(Action::Bookmark, window, cx);
                self.act(Action::Mode, window, cx);
                self.smoke_expected_mode = self.store.state.mode.clone();
                // Open real mounted Typography control first, then step via focused real slider in step 137 (P0-11)
                self.act(Action::Typography, window, cx);
                self.smoke_advance(137, cx);
            }
            137 if self.smoke_render_count > self.smoke_target_render && self.drawer == "type" => {
                self.smoke_target_location_seq = self.smoke_location_seq;
                let size_focus = self.slider_focuses[SliderTarget::ReaderFontSize.index()].clone();
                window.focus(&size_focus, cx);
                window.dispatch_action(Box::new(Next), cx);
                self.smoke_advance(38, cx);
            }
            38 if self.smoke_render_count > self.smoke_target_render
                && self.drawer == "type"
                && self.store.state.reader_font_size.is_some()
                && !self.is_narrow_reader(window)
                && self.smoke_location_seq > self.smoke_target_location_seq =>
            {
                self.smoke_request_restore_probe(
                    cx,
                    "reflow_wide",
                    &self.smoke_narrow_reflow_cfi,
                    &self.smoke_expected_mode,
                );
                self.smoke_advance(57, cx);
            }
            57 => {
                if let Some(probe) = self.smoke_take_restore_probe("reflow_wide") {
                    let settling = probe
                        .get("settling")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let mode_matches = probe.get("mode").and_then(|v| v.as_str())
                        == Some(self.smoke_expected_mode.as_str());
                    let manager_matches = probe.get("manager").and_then(|v| v.as_str())
                        == probe.get("expectedManager").and_then(|v| v.as_str());
                    if (settling || !mode_matches || !manager_matches)
                        && self.smoke_step_started.elapsed() < Duration::from_secs(12)
                    {
                        self.smoke_request_restore_probe(
                            cx,
                            "reflow_wide",
                            &self.smoke_narrow_reflow_cfi,
                            &self.smoke_expected_mode,
                        );
                    } else if probe.get("ok").and_then(|v| v.as_bool()) != Some(true) {
                        let msg = format!("wide_restore_probe_failed probe={probe}");
                        self.smoke_fail(window, cx, "failure-wide-restore", &msg);
                        return;
                    } else {
                        let vp = window.viewport_size();
                        println!(
                            "GLOW_SMOKE reflow_wide viewport={:.0}x{:.0} narrow={} loc_seq={} probe={probe}",
                            f32::from(vp.width),
                            f32::from(vp.height),
                            self.is_narrow_reader(window),
                            self.smoke_location_seq,
                        );
                        self.smoke_verified_wide_reflow = true;
                        self.smoke_capture(window, "typography");
                        self.act(Action::Typography, window, cx);
                        self.search_input.update(cx, |state, cx| {
                            state.set_value("孤独", window, cx);
                        });
                        self.act(Action::Search, window, cx);
                        self.act(Action::SubmitSearch, window, cx);
                        self.smoke_advance(34, cx);
                    }
                }
            }
            38 if self.smoke_render_count > self.smoke_target_render
                && self.drawer == "type"
                && self.store.state.reader_font_size.is_some()
                && self.is_narrow_reader(window) =>
            {
                self.smoke_log_webview_probe(cx, "reflow_narrow_hidden");
                self.smoke_capture(window, "typography");
                self.act(Action::Typography, window, cx);
                self.smoke_advance(53, cx);
            }
            53 if self.smoke_render_count > self.smoke_target_render
                && self.drawer.is_empty()
                && self.smoke_location_seq > self.smoke_target_location_seq =>
            {
                self.smoke_request_restore_probe(
                    cx,
                    "reflow_narrow",
                    &self.smoke_narrow_reflow_cfi,
                    &self.smoke_expected_mode,
                );
                self.smoke_advance(58, cx);
            }
            58 => {
                if let Some(probe) = self.smoke_take_restore_probe("reflow_narrow") {
                    let settling = probe
                        .get("settling")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let mode_matches = probe.get("mode").and_then(|v| v.as_str())
                        == Some(self.smoke_expected_mode.as_str());
                    let manager_matches = probe.get("manager").and_then(|v| v.as_str())
                        == probe.get("expectedManager").and_then(|v| v.as_str());
                    if (settling || !mode_matches || !manager_matches)
                        && self.smoke_step_started.elapsed() < Duration::from_secs(12)
                    {
                        self.smoke_request_restore_probe(
                            cx,
                            "reflow_narrow",
                            &self.smoke_narrow_reflow_cfi,
                            &self.smoke_expected_mode,
                        );
                    } else if probe.get("ok").and_then(|v| v.as_bool()) != Some(true) {
                        let msg = format!("narrow_restore_probe_failed probe={probe}");
                        self.smoke_fail(window, cx, "failure-narrow-restore", &msg);
                        return;
                    } else {
                        let vp = window.viewport_size();
                        println!(
                            "GLOW_SMOKE reflow_narrow viewport={:.0}x{:.0} narrow={} loc_seq={} probe={probe}",
                            f32::from(vp.width),
                            f32::from(vp.height),
                            self.is_narrow_reader(window),
                            self.smoke_location_seq,
                        );
                        self.smoke_verified_narrow_reflow = true;
                        self.search_input.update(cx, |state, cx| {
                            state.set_value("孤独", window, cx);
                        });
                        self.act(Action::Search, window, cx);
                        self.act(Action::SubmitSearch, window, cx);
                        self.smoke_advance(34, cx);
                    }
                }
            }
            34 if !self.searching && !self.search_results.is_empty() => {
                println!("GLOW_SMOKE search_results={}", self.search_results.len());
                self.smoke_advance(36, cx);
            }
            36 if self.smoke_render_count > self.smoke_target_render
                && self.drawer == "search"
                && !self.search_results.is_empty() =>
            {
                self.smoke_capture(window, "search");
                self.act(Action::Highlights, window, cx);
                self.smoke_advance(35, cx);
            }
            35 if self.smoke_render_count > self.smoke_target_render
                && self.drawer == "highlights" =>
            {
                self.smoke_capture(window, "highlights");
                self.smoke_target_location_seq = self.smoke_location_seq;
                self.act(Action::CloseEcho, window, cx);
                window.resize(size(px(1024.), px(720.)));
                self.smoke_advance(39, cx);
            }
            39 if self.smoke_render_count > self.smoke_target_render
                && self.drawer.is_empty()
                && ((f32::from(window.viewport_size().width) <= 1060.0
                    && self.smoke_location_seq > self.smoke_target_location_seq)
                    || self.smoke_step_started.elapsed() > Duration::from_secs(2)) =>
            {
                self.smoke_capture(window, "reader-1024");
                if self.is_narrow_reader(window) {
                    self.smoke_narrow_reflow_cfi = active_book
                        .and_then(|b| b.location.as_ref())
                        .map(|l| l.cfi.clone())
                        .unwrap_or_default();
                    // First open the drawer and let render() hide the WebView,
                    // then send a typography change while hidden so deferred
                    // restore is exercised deterministically.
                    self.act(Action::Typography, window, cx);
                    self.smoke_advance(54, cx);
                } else {
                    self.smoke_advance(13, cx);
                }
            }
            54 if self.smoke_render_count > self.smoke_target_render && self.drawer == "type" => {
                self.smoke_target_location_seq = self.smoke_location_seq;
                self.smoke_expected_mode = self.store.state.mode.clone();
                let size_focus = self.slider_focuses[SliderTarget::ReaderFontSize.index()].clone();
                window.focus(&size_focus, cx);
                window.dispatch_action(Box::new(Next), cx);
                self.smoke_advance(56, cx);
            }
            56 if self.smoke_render_count > self.smoke_target_render
                && self.drawer == "type"
                && self.smoke_step_started.elapsed() >= Duration::from_millis(180) =>
            {
                self.act(Action::Typography, window, cx);
                self.smoke_advance(55, cx);
            }
            55 if self.smoke_render_count > self.smoke_target_render
                && self.drawer.is_empty()
                && self.smoke_location_seq > self.smoke_target_location_seq =>
            {
                self.smoke_request_restore_probe(
                    cx,
                    "narrow_1024",
                    &self.smoke_narrow_reflow_cfi,
                    &self.smoke_expected_mode,
                );
                self.smoke_advance(59, cx);
            }
            59 => {
                if let Some(probe) = self.smoke_take_restore_probe("narrow_1024") {
                    let settling = probe
                        .get("settling")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    if settling && self.smoke_step_started.elapsed() < Duration::from_secs(12) {
                        self.smoke_request_restore_probe(
                            cx,
                            "narrow_1024",
                            &self.smoke_narrow_reflow_cfi,
                            &self.smoke_expected_mode,
                        );
                    } else if probe.get("ok").and_then(|v| v.as_bool()) != Some(true) {
                        let msg = format!("narrow_1024_restore_probe_failed probe={probe}");
                        self.smoke_fail(window, cx, "failure-narrow-1024-restore", &msg);
                        return;
                    } else {
                        let vp = window.viewport_size();
                        println!(
                            "GLOW_SMOKE narrow_1024_restore viewport={:.0}x{:.0} narrow={} loc_seq={} probe={probe}",
                            f32::from(vp.width),
                            f32::from(vp.height),
                            self.is_narrow_reader(window),
                            self.smoke_location_seq,
                        );
                        self.smoke_verified_narrow_reflow = true;
                        self.smoke_advance(13, cx);
                    }
                }
            }
            13 => {
                window.resize(size(px(1280.), px(820.)));
                self.smoke_advance(14, cx);
            }
            14 if self.smoke_render_count > self.smoke_target_render
                && (f32::from(window.viewport_size().width) >= 1200.0
                    || self.smoke_step_started.elapsed() > Duration::from_secs(2))
                && self.smoke_step_started.elapsed() >= Duration::from_millis(300) =>
            {
                if !self.smoke_verified_wide_reflow {
                    let vp = window.viewport_size();
                    self.smoke_narrow_reflow_cfi = active_book
                        .and_then(|b| b.location.as_ref())
                        .map(|l| l.cfi.clone())
                        .unwrap_or_default();
                    self.smoke_wide_used_focus = false;
                    if self.is_narrow_reader(window) {
                        // On headless runners whose display caps the window below
                        // 1080px (e.g. 1024x768), collapsing the 236px sidebar via
                        // Focus mode opens a true wide side-by-side reader + drawer
                        // layout (narrow == false, WebView >= 660px wide) so the
                        // wide visible reflow branch is still genuinely verified.
                        println!(
                            "GLOW_SMOKE wide_via_focus viewport={:.0}x{:.0}",
                            f32::from(vp.width),
                            f32::from(vp.height),
                        );
                        self.smoke_wide_used_focus = true;
                        self.act(Action::Focus, window, cx);
                    }
                    self.smoke_target_location_seq = self.smoke_location_seq;
                    self.act(Action::Mode, window, cx);
                    self.smoke_expected_mode = self.store.state.mode.clone();
                    self.act(Action::Typography, window, cx);
                    self.smoke_advance(160, cx);
                } else {
                    self.smoke_enter_step40(window, cx);
                }
            }
            160 if self.smoke_render_count > self.smoke_target_render && self.drawer == "type" => {
                let size_focus = self.slider_focuses[SliderTarget::ReaderFontSize.index()].clone();
                window.focus(&size_focus, cx);
                window.dispatch_action(Box::new(Next), cx);
                self.smoke_advance(60, cx);
            }
            60 if self.smoke_render_count > self.smoke_target_render
                && self.drawer == "type"
                && !self.is_narrow_reader(window)
                && self.smoke_location_seq > self.smoke_target_location_seq =>
            {
                self.smoke_request_restore_probe(
                    cx,
                    "reflow_wide_secondary",
                    &self.smoke_narrow_reflow_cfi,
                    &self.smoke_expected_mode,
                );
                self.smoke_advance(61, cx);
            }
            61 => {
                if let Some(probe) = self.smoke_take_restore_probe("reflow_wide_secondary") {
                    let settling = probe
                        .get("settling")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let mode_matches = probe.get("mode").and_then(|v| v.as_str())
                        == Some(self.smoke_expected_mode.as_str());
                    let manager_matches = probe.get("manager").and_then(|v| v.as_str())
                        == probe.get("expectedManager").and_then(|v| v.as_str());
                    if (settling || !mode_matches || !manager_matches)
                        && self.smoke_step_started.elapsed() < Duration::from_secs(12)
                    {
                        self.smoke_request_restore_probe(
                            cx,
                            "reflow_wide_secondary",
                            &self.smoke_narrow_reflow_cfi,
                            &self.smoke_expected_mode,
                        );
                    } else if probe.get("ok").and_then(|v| v.as_bool()) != Some(true)
                        || probe.get("hidden").and_then(|v| v.as_bool()) != Some(false)
                    {
                        let msg = format!("wide_secondary_restore_probe_failed probe={probe}");
                        self.smoke_fail(window, cx, "failure-wide-secondary-restore", &msg);
                        return;
                    } else {
                        let vp = window.viewport_size();
                        println!(
                            "GLOW_SMOKE reflow_wide viewport={:.0}x{:.0} narrow={} via_focus={} loc_seq={} probe={probe}",
                            f32::from(vp.width),
                            f32::from(vp.height),
                            self.is_narrow_reader(window),
                            self.smoke_wide_used_focus,
                            self.smoke_location_seq,
                        );
                        self.smoke_verified_wide_reflow = true;
                        if self.smoke_wide_used_focus {
                            self.act(Action::ExitFocus, window, cx);
                            self.smoke_wide_used_focus = false;
                        }
                        self.smoke_enter_step40(window, cx);
                    }
                }
            }
            40 if self.smoke_location_seq > self.smoke_target_location_seq
                && self.session_location_confirmed
                && active_book
                    .and_then(|b| b.location.as_ref())
                    .is_some_and(|l| glow_core::model::valid_cfi(&l.cfi)) =>
            {
                self.smoke_request_restore_probe(
                    cx,
                    "step40_sync",
                    &self.smoke_step40_pre_cfi,
                    &self.smoke_expected_mode,
                );
                self.smoke_advance(62, cx);
            }
            62 => {
                if let Some(probe) = self.smoke_take_restore_probe("step40_sync") {
                    let settling = probe
                        .get("settling")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let mode_matches = probe.get("mode").and_then(|v| v.as_str())
                        == Some(self.smoke_expected_mode.as_str());
                    let manager_matches = probe.get("manager").and_then(|v| v.as_str())
                        == probe.get("expectedManager").and_then(|v| v.as_str());
                    if (settling || !mode_matches || !manager_matches)
                        && self.smoke_step_started.elapsed() < Duration::from_secs(12)
                    {
                        self.smoke_request_restore_probe(
                            cx,
                            "step40_sync",
                            &self.smoke_step40_pre_cfi,
                            &self.smoke_expected_mode,
                        );
                    } else if probe.get("ok").and_then(|v| v.as_bool()) != Some(true)
                        || probe.get("sameChapter").and_then(|v| v.as_bool()) != Some(true)
                        || probe.get("hidden").and_then(|v| v.as_bool()) != Some(false)
                    {
                        let msg = format!(
                            "step40_sync_probe_failed drawer_before={:?} cmd={} req_id={} probe={probe}",
                            self.smoke_step40_drawer_before,
                            self.smoke_step40_cmd_sent,
                            self.smoke_step40_req_id
                        );
                        self.smoke_fail(window, cx, "failure-step40-sync", &msg);
                        return;
                    } else {
                        println!(
                            "GLOW_SMOKE step40_synced drawer_before={:?} session={} cmd={} req_id={} loc_seq={} pre_cfi={:?} probe={probe}",
                            self.smoke_step40_drawer_before,
                            self.session,
                            self.smoke_step40_cmd_sent,
                            self.smoke_step40_req_id,
                            self.smoke_location_seq,
                            self.smoke_step40_pre_cfi,
                        );
                        self.act(Action::Page(Page::Shelf), window, cx);
                        self.smoke_advance(2, cx);
                    }
                }
            }
            2 if self.smoke_render_count > self.smoke_target_render && self.page == Page::Shelf => {
                self.smoke_capture(window, "shelf-resume");
                self.smoke_advance(3, cx);
            }
            3 => {
                self.act(Action::OpenBreathingRoom, window, cx);
                self.smoke_advance(30, cx);
            }
            30 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Journal =>
            {
                self.mood_input.update(cx, |state, cx| {
                    state.set_value("今天读了一会儿书。\n想把这段心情留下。", window, cx);
                });
                self.act(Action::SubmitMood, window, cx);
                self.smoke_advance(32, cx);
            }
            32 if self.mood_rx.is_none() && self.mood_reply.is_some() => {
                self.smoke_advance(33, cx);
            }
            33 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Journal
                && self.mood_reply.is_some() =>
            {
                self.smoke_capture(window, "mood");
                self.journal_breathing_open = false;
                self.close_journal_secondary_layers();
                self.smoke_advance(31, cx);
            }
            31 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Journal =>
            {
                self.smoke_capture(window, "journal");
                self.act(Action::Page(Page::Themes), window, cx);
                self.smoke_advance(4, cx);
            }
            4 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Themes =>
            {
                self.smoke_capture(window, "themes-first-frame");
                self.smoke_advance(63, cx);
            }
            63 if self.page == Page::Themes
                && (self.all_builtin_gallery_images_ready()
                    || self.smoke_step_started.elapsed() > Duration::from_secs(6)) =>
            {
                println!(
                    "GLOW_SMOKE gallery_ready={}",
                    self.all_builtin_gallery_images_ready()
                );
                self.smoke_capture(window, "themes");
                self.act(Action::PickTheme(3), window, cx);
                self.act(Action::Page(Page::Shelf), window, cx);
                self.smoke_advance(41, cx);
            }
            41 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Shelf
                && self.theme().id == "prism" =>
            {
                self.smoke_capture(window, "prism-shelf");
                self.act(Action::OpenBreathingRoom, window, cx);
                self.smoke_advance(42, cx);
            }
            42 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Journal
                && self.theme().id == "prism" =>
            {
                self.smoke_capture(window, "prism-mood");
                self.motion = MotionEngine::new();
                self.act(Action::PickTheme(4), window, cx);
                self.act(Action::Page(Page::Shelf), window, cx);
                self.smoke_advance(43, cx);
            }
            43 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Shelf
                && self.theme().id == "totoro" =>
            {
                self.smoke_capture(window, "totoro-shelf");
                self.act(Action::PickTheme(5), window, cx);
                self.smoke_advance(44, cx);
            }
            44 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Shelf
                && self.theme().id == "spirited" =>
            {
                self.smoke_capture(window, "spirited-shelf");
                self.act(Action::PickTheme(8), window, cx);
                self.smoke_advance(45, cx);
            }
            45 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Shelf
                && self.theme().id == "lantern" =>
            {
                self.smoke_capture(window, "lantern-shelf");
                self.act(Action::PickTheme(6), window, cx);
                self.smoke_advance(46, cx);
            }
            46 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Shelf
                && self.theme().id == "howl" =>
            {
                self.smoke_capture(window, "howl-shelf");
                self.act(Action::PickTheme(7), window, cx);
                self.smoke_advance(47, cx);
            }
            47 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Shelf
                && self.theme().id == "kiki" =>
            {
                self.smoke_capture(window, "kiki-shelf");
                self.act(Action::PickTheme(5), window, cx);
                self.act(Action::ToggleTimerPicker, window, cx);
                self.smoke_advance(48, cx);
            }
            48 if self.smoke_render_count > self.smoke_target_render
                && self.is_timer_picker_open()
                && self.theme().id == "spirited" =>
            {
                self.smoke_capture(window, "focus-timer-modal");
                self.act(Action::CloseTimerPicker, window, cx);
                self.act(Action::Page(Page::Radio), window, cx);
                self.act(
                    Action::RadioTuneStation("glow-night-talk".into()),
                    window,
                    cx,
                );
                self.smoke_advance(49, cx);
            }
            49 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Radio
                && self.radio_status.playing
                && self.radio_status.station_id == "glow-night-talk" =>
            {
                self.smoke_capture(window, "radio");
                self.act(Action::RadioLampColor("starry".into()), window, cx);
                self.act(Action::RadioLampMode("breathe_478".into()), window, cx);
                self.act(Action::RadioTogglePureGlow, window, cx);
                self.smoke_advance(50, cx);
            }
            50 if self.smoke_render_count > self.smoke_target_render
                && self.radio_pure_glow
                && self.store.state.radio.lamp_color == "starry"
                && self.store.state.radio.lamp_mode == "breathe_478" =>
            {
                self.smoke_capture(window, "radio-pure-glow");
                self.act(Action::RadioTogglePureGlow, window, cx);
                self.act(Action::RadioLampColor("amber".into()), window, cx);
                self.act(Action::RadioLampMode("audio".into()), window, cx);
                self.act(Action::RadioToggleDrawer, window, cx);
                self.smoke_advance(51, cx);
            }
            51 if self.smoke_render_count > self.smoke_target_render
                && self.is_radio_drawer_open()
                && !self.radio_pure_glow =>
            {
                self.smoke_capture(window, "radio-drawer");
                self.act(Action::RadioCloseDrawer, window, cx);
                self.act(Action::PickTheme(3), window, cx);
                self.act(Action::Page(Page::Shelf), window, cx);
                self.smoke_advance(52, cx);
            }
            52 if self.smoke_render_count > self.smoke_target_render
                && !self.is_radio_drawer_open()
                && self.page == Page::Shelf
                && self.theme().id == "prism" =>
            {
                self.smoke_capture(window, "radio-bg-shelf");
                if self.radio_status.playing {
                    println!(
                        "GLOW_SMOKE radio_ok station={} mhz={:.1}",
                        self.radio_status.station_id, self.radio_status.frequency_mhz
                    );
                }
                self.stop_radio_if_playing();
                self.act(Action::Page(Page::Reader), window, cx);
                self.smoke_advance(5, cx);
            }
            5 if self.smoke_render_count > self.smoke_target_render
                && self.page == Page::Reader
                && active_progress.is_some() =>
            {
                let location = active_book.and_then(|b| b.location.as_ref());
                let bookmarks = active_book
                    .map(|book| book.bookmarks.len())
                    .unwrap_or_default();
                let highlights = active_book
                    .map(|book| book.highlights.len())
                    .unwrap_or_default();
                if self.error.is_none()
                    && location.is_some()
                    && !self.toc.is_empty()
                    && bookmarks > 0
                    && highlights > 0
                    && self.store.state.reader_font_size.is_some()
                    && !self.search_results.is_empty()
                    && self.smoke_verified_wide_reflow
                    && self.smoke_verified_narrow_reflow
                    && active_progress.is_some_and(|progress| (0.0..=1.0).contains(&progress))
                    && self
                        .mood_reply
                        .as_ref()
                        .is_some_and(|(_, reply)| !reply.demo && !reply.reply.is_empty())
                    && self.store.state.journal.iter().any(|entry| {
                        entry.kind == "mood"
                            && entry.input == "今天读了一会儿书。\n想把这段心情留下。"
                            && !entry.echo.demo
                    })
                {
                    println!(
                        "GLOW_SMOKE branches wide={} narrow={}",
                        self.smoke_verified_wide_reflow, self.smoke_verified_narrow_reflow
                    );
                    println!(
                        "GLOW_SMOKE_OK native_window webview epub toc selection echo search highlight typography progress mood_ai journal bookmark mode theme visibility location"
                    );
                    self.save();
                    cx.quit();
                } else {
                    let vp = window.viewport_size();
                    let msg = format!(
                        "error={:?} has_location={} toc={} bookmarks={} highlights={} progress={:?} wide_ok={} narrow_ok={} viewport={:.0}x{:.0}",
                        self.error,
                        location.is_some(),
                        self.toc.len(),
                        bookmarks,
                        highlights,
                        active_progress,
                        self.smoke_verified_wide_reflow,
                        self.smoke_verified_narrow_reflow,
                        f32::from(vp.width),
                        f32::from(vp.height),
                    );
                    self.smoke_fail(window, cx, "failure-final-assertions", &msg);
                }
            }
            _ => {}
        }
    }
}
