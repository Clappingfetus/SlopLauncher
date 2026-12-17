//! Game resource pages shown inside the main window.
//!
//! External sites run in their own child webview. It gets no app commands: no
//! capability names it, Tauri rejects remote origins, `main` rejects every
//! non-main webview, and it cannot navigate to the app's own local hosts.

use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};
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

/// The launcher link a store page may hand to Windows. Only a store's own
/// pages can ask its launcher, and only to show, install or play a game:
/// these protocols can also uninstall or pass launch arguments.
fn launcher_link(link: &Url, page: &Url) -> bool {
    let host = page.host_str().unwrap_or_default();
    let on = |domain: &str| {
        page.scheme() == "https" && (host == domain || host.ends_with(&format!(".{domain}")))
    };
    let action = link.host_str().unwrap_or_default();
    let path = link.path().trim_matches('/');
    let number = !path.is_empty() && path.bytes().all(|b| b.is_ascii_digit());
    match link.scheme() {
        "steam" if on("steampowered.com") || on("steamcommunity.com") => match action {
            "run" | "rungameid" | "install" | "store" => number && link.query().is_none(),
            // "Open in Desktop App" shows the same page in Steam.
            "openurl" => ["https://store.steampowered.com/", "https://steamcommunity.com/"]
                .iter()
                .any(|site| path.starts_with(site)),
            _ => false,
        },
        "com.epicgames.launcher" => on("epicgames.com") && matches!(action, "store" | "apps"),
        "goggalaxy" => on("gog.com") && action.eq_ignore_ascii_case("openGameView"),
        "itch" => on("itch.io") && matches!(action, "games" | "install"),
        _ => false,
    }
}

/// Watches one web page: remembers where it is and passes its launcher links on.
#[derive(Clone)]
struct Visit {
    page: Arc<Mutex<Url>>,
    handed: Arc<Mutex<Option<Instant>>>,
}

impl Visit {
    /// Whether the web view itself should follow the link.
    fn follow(&self, url: &Url) -> bool {
        let Ok(mut page) = self.page.lock() else {
            return false;
        };
        if browsable(url) {
            if url.scheme() == "https" {
                *page = url.clone();
            }
            return true;
        }
        if launcher_link(url, &page) {
            if let Ok(mut handed) = self.handed.lock() {
                // A script must not be able to flood Windows with requests.
                if handed.is_none_or(|at| at.elapsed() > Duration::from_secs(2)) {
                    *handed = Some(Instant::now());
                    let link = url.to_string();
                    std::thread::spawn(move || crate::open_uri(&link));
                }
            }
        }
        false
    }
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
    let visit = Visit {
        page: Arc::new(Mutex::new(url.clone())),
        handed: Arc::default(),
    };
    let popup_visit = visit.clone();
    let builder = WebviewBuilder::new(label, WebviewUrl::External(url))
        .on_navigation(move |url| visit.follow(url))
        // Links that ask for a new window stay in this page.
        .on_new_window(move |url, _| {
            if popup_visit.follow(&url) {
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
    fn only_a_stores_own_pages_can_ask_its_launcher_and_only_safely() {
        let allowed = |link: &str, page: &str| {
            launcher_link(&Url::parse(link).unwrap(), &Url::parse(page).unwrap())
        };
        let steam = "https://store.steampowered.com/app/1/";
        for link in [
            "steam://run/4575010",
            "steam://install/620/",
            "steam://openurl/https://store.steampowered.com/app/620/",
        ] {
            assert!(allowed(link, steam), "{link}");
            assert!(!allowed(link, "https://example.com/"), "{link}");
            assert!(!allowed(link, "https://notsteampowered.com/"), "{link}");
        }
        for link in [
            "steam://uninstall/620",
            "steam://run/620//-novid",
            "steam://run/620?x=1",
            "steam://openurl/https://example.com/",
            "steam://exit",
            "file:///C:/secret",
        ] {
            assert!(!allowed(link, steam), "{link}");
        }
        assert!(allowed(
            "com.epicgames.launcher://store/product/x",
            "https://store.epicgames.com/p/x"
        ));
        assert!(allowed("goggalaxy://openGameView/12", "https://www.gog.com/game/x"));
        assert!(allowed("itch://games/12", "https://maker.itch.io/game"));
        assert!(!allowed("itch://games/12", steam));
    }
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
