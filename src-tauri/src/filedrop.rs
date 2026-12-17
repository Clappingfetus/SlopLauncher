//! Dropped files with real paths.
//!
//! Native drag-and-drop is switched off so game cards can be dragged onto
//! collections with the page's own drag events. A browser never reveals the
//! path of a dropped file, so the page hands WebView2 the dropped `File`
//! objects and this module reads their paths and sends them back as an event.

use tauri::{Emitter, WebviewWindow};

/// Only this exact message from the app's own page triggers a path lookup.
const MARKER: &str = "sloplauncher:file-drop";

#[cfg(windows)]
pub fn install(window: &WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2File, ICoreWebView2WebMessageReceivedEventArgs2,
    };
    use webview2_com::{take_pwstr, WebMessageReceivedEventHandler};
    use windows_core::{Interface, PWSTR};

    let target = window.clone();
    let _ = window.with_webview(move |webview| unsafe {
        let Ok(core) = webview.controller().CoreWebView2() else { return };
        let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut text = PWSTR::null();
            if args.TryGetWebMessageAsString(&mut text).is_err() || take_pwstr(text) != MARKER {
                return Ok(());
            }
            let Ok(args2) = args.cast::<ICoreWebView2WebMessageReceivedEventArgs2>() else {
                return Ok(());
            };
            let Ok(items) = args2.AdditionalObjects() else { return Ok(()) };
            let mut count = 0u32;
            let _ = items.Count(&mut count);
            let mut paths = Vec::new();
            for index in 0..count.min(500) {
                let Ok(item) = items.GetValueAtIndex(index) else { continue };
                let Ok(file) = item.cast::<ICoreWebView2File>() else { continue };
                let mut path = PWSTR::null();
                if file.Path(&mut path).is_ok() {
                    let path = take_pwstr(path);
                    if !path.is_empty() {
                        paths.push(path);
                    }
                }
            }
            if !paths.is_empty() {
                let _ = target.emit("files-dropped", paths);
            }
            Ok(())
        }));
        let mut token = 0i64;
        let _ = core.add_WebMessageReceived(&handler, &mut token);
    });
}

#[cfg(not(windows))]
pub fn install(_window: &WebviewWindow) {}
