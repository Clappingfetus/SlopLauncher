//! Game resource pages shown inside the main window.
//!
//! External sites run in their own child webview. It gets no app commands: no
//! capability names it, Tauri rejects remote origins, `main` rejects every
//! non-main webview, and it cannot navigate to the app's own local hosts.

use std::sync::atomic::{AtomicU32, Ordering};
use tauri::{
    webview::{NewWindowResponse, WebviewBuilder},
    AppHandle, LogicalPosition, LogicalSize, Manager, Url, Webview, WebviewUrl,
};

const PREFIX: &str = "web-";
static NEXT: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy, serde::Deserialize)]
pub struct Bounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

fn browsable(url: &Url) -> bool {
    if url.as_str() == "about:blank" {
        return true;
    }
    let host = url.host_str().unwrap_or_default().trim_end_matches('.');
    url.scheme() == "https"
        && !host.is_empty()
        && host != "localhost"
        && !host.ends_with(".localhost")
        && host != "127.0.0.1"
        && host != "[::1]"
}

fn pages(app: &AppHandle) -> Vec<Webview> {
    app.webviews()
        .into_iter()
        .filter(|(label, _)| label.starts_with(PREFIX))
        .map(|(_, view)| view)
        .collect()
}

fn close_pages(app: &AppHandle) {
    for view in pages(app) {
        let _ = view.close();
    }
}

// Async: creating a webview from a synchronous command deadlocks on Windows.
#[tauri::command]
pub async fn open_web_page(url: String, bounds: Bounds, app: AppHandle) -> Result<(), String> {
    let url = crate::resource_url(&url)?;
    close_pages(&app);
    let window = app.get_window("main").ok_or("The main window is unavailable")?;
    let label = format!("{PREFIX}{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let popups = app.clone();
    let popup_label = label.clone();
    let builder = WebviewBuilder::new(label, WebviewUrl::External(url))
        .on_navigation(browsable)
        // Links that ask for a new window stay in this page.
        .on_new_window(move |url, _| {
            if browsable(&url) {
                if let Some(view) = popups.get_webview(&popup_label) {
                    let _ = view.navigate(url);
                }
            }
            NewWindowResponse::Deny
        })
        // Downloads belong in the real browser, reachable from the top bar.
        .on_download(|_, _| false);
    window
        .add_child(
            builder,
            LogicalPosition::new(bounds.x, bounds.y),
            LogicalSize::new(bounds.width.max(1.0), bounds.height.max(1.0)),
        )
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn place_web_page(bounds: Bounds, visible: bool, app: AppHandle) -> Result<(), String> {
    for view in pages(&app) {
        if visible {
            view.set_position(LogicalPosition::new(bounds.x, bounds.y))
                .and_then(|_| {
                    view.set_size(LogicalSize::new(bounds.width.max(1.0), bounds.height.max(1.0)))
                })
                .and_then(|_| view.show())
        } else {
            view.hide()
        }
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn web_page_action(action: String, app: AppHandle) -> Result<(), String> {
    if action == "close" {
        close_pages(&app);
        return Ok(());
    }
    for view in pages(&app) {
        match action.as_str() {
            "back" => view.eval("history.back()").map_err(|e| e.to_string())?,
            "forward" => view.eval("history.forward()").map_err(|e| e.to_string())?,
            "reload" => view.reload().map_err(|e| e.to_string())?,
            "external" => {
                let url = view.url().map_err(|e| e.to_string())?;
                if url.scheme() == "https" && browsable(&url) {
                    crate::open_uri(url.as_str())?;
                }
            }
            _ => return Err("Unknown page action".into()),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_browse_https_but_never_local_or_app_origins() {
        for url in ["about:blank", "https://howlongtobeat.com/game/1", "https://login.example.com/"] {
            assert!(browsable(&Url::parse(url).unwrap()), "{url}");
        }
        for url in [
            "http://example.com/",
            "http://tauri.localhost/",
            "https://tauri.localhost/",
            "https://ipc.localhost./",
            "https://127.0.0.1/",
            "tauri://localhost/",
            "steam://run/1",
            "file:///C:/secret",
            "data:text/html,x",
        ] {
            assert!(!browsable(&Url::parse(url).unwrap()), "{url}");
        }
    }
}
