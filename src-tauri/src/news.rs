//! Recent developer announcements for a Steam copy, from Steam's public feed.
use crate::{providers, AppState, Game};
use serde_json::{json, Value};

fn app_id(game: &Game) -> Option<u32> {
    game.copies
        .iter()
        .find(|c| c.source == "steam")
        .and_then(|c| c.source_id.parse().ok())
        .filter(|id| *id > 0)
}

/// Feed bodies mix BBCode, HTML and image placeholders.
fn summary(raw: &str) -> String {
    let mut text = String::new();
    let mut skip = None;
    for c in raw.chars() {
        match skip {
            Some(end) => {
                if c == end {
                    skip = None;
                    text.push(' ');
                }
            }
            None if c == '[' => skip = Some(']'),
            None if c == '<' => skip = Some('>'),
            None => text.push(c),
        }
    }
    let words = text
        .split_whitespace()
        .filter(|w| !w.starts_with('{') && !w.starts_with("http"))
        .collect::<Vec<_>>()
        .join(" ");
    match words.char_indices().nth(220) {
        Some((end, _)) => format!("{}…", words[..end].trim_end()),
        None => words,
    }
}

fn items(body: &Value, app: u32) -> Vec<Value> {
    body["appnews"]["newsitems"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let id = item["gid"].as_str().filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()))?;
            let title = item["title"].as_str().filter(|t| !t.trim().is_empty())?;
            Some(json!({
                "id": id,
                "title": title,
                "date": item["date"].as_u64().unwrap_or(0) * 1000,
                "url": format!("https://store.steampowered.com/news/app/{app}/view/{id}"),
                "summary": summary(item["contents"].as_str().unwrap_or_default()),
            }))
        })
        .take(5)
        .collect()
}

pub async fn lookup(game: &Game, state: &AppState) -> Result<providers::ResultData, String> {
    let Some(app) = app_id(game) else {
        return Ok(providers::result("not-found", None, Some("News is available for Steam copies.")));
    };
    state.providers.pace("news").await;
    let body: Value = state
        .client
        .get("https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/")
        .query(&[
            ("appid", app.to_string().as_str()),
            ("count", "5"),
            ("maxlength", "600"),
            ("feeds", "steam_community_announcements"),
        ])
        .send()
        .await
        .map_err(|_| "Steam news could not be reached.")?
        .error_for_status()
        .map_err(|_| "Steam news is temporarily unavailable.")?
        .json()
        .await
        .map_err(|_| "Steam news returned an unreadable response.")?;
    let found = items(&body, app);
    let mut result = providers::result(
        if found.is_empty() { "not-found" } else { "ready" },
        (!found.is_empty()).then(|| json!({ "news": found })),
        None,
    );
    // Patch notes go stale far sooner than catalog facts.
    result.next_check_at = result.checked_at + 12 * 60 * 60_000;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_feed_items_as_plain_text() {
        let body = json!({"appnews":{"newsitems":[
            {"gid":"123","title":"Patch 1.1","date":10,"contents":"[h1]Fixes[/h1] <b>Faster</b> {STEAM_CLAN_IMAGE}/a.png loading"},
            {"gid":"../x","title":"Bad id"}
        ]}});
        let found = items(&body, 620);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0]["summary"], "Fixes Faster loading");
        assert_eq!(found[0]["date"], 10_000);
        assert_eq!(found[0]["url"], "https://store.steampowered.com/news/app/620/view/123");
    }
}
