//! GOG and Epic games for the Store page's lists, beside Steam's.
//!
//! GOG's public catalog supports searching and filtering. Epic's store search
//! sits behind bot protection, so only its published free-game promotions are
//! read. Nothing here needs a key or an account, and a source that fails leaves
//! the Steam lists as they are.
use super::{progress_tick, StoreGame};
use crate::AppState;
use serde_json::Value;
use sha2::{Digest, Sha256};

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// GOG's "2026.12.15" as "Dec 15, 2026", the form the page can date.
fn gog_date(text: &str) -> String {
    let mut parts = text.split('.');
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return String::new();
    };
    match (year.parse::<u32>(), month.parse::<usize>(), day.parse::<u32>()) {
        (Ok(year), Ok(month @ 1..=12), Ok(day)) => format!("{} {day}, {year}", MONTHS[month - 1]),
        _ => String::new(),
    }
}

fn slug(text: &str) -> Option<&str> {
    (!text.is_empty()
        && text.len() < 120
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_'))
    .then_some(text)
}

fn gog_products(body: &Value) -> Vec<StoreGame> {
    body["products"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let app_id = item["id"].as_str()?.parse().ok()?;
            let slug = slug(item["slug"].as_str()?)?;
            let wide = item["coverHorizontal"].as_str()?;
            let tall = item["coverVertical"]
                .as_str()
                .filter(|url| crate::artwork::allowed_url(url));
            if !crate::artwork::allowed_url(wide) {
                return None;
            }
            let price = item["price"]["finalMoney"]["amount"]
                .as_str()
                .and_then(|amount| amount.parse::<f64>().ok())
                .map(|amount| {
                    if amount == 0.0 {
                        "Free".to_owned()
                    } else {
                        item["price"]["final"].as_str().unwrap_or_default().to_owned()
                    }
                })
                .filter(|price| !price.is_empty());
            Some(StoreGame {
                app_id,
                title: item["title"].as_str()?.trim().to_owned(),
                released: gog_date(item["releaseDate"].as_str().unwrap_or_default()),
                price,
                image: wide.to_owned(),
                cover: tall.map(str::to_owned),
                tags: Vec::new(),
                source: "gog".into(),
                url: Some(format!("https://www.gog.com/en/game/{slug}")),
            })
        })
        .collect()
}

/// What GOG can narrow a search by, or `None` when it has no equivalent and
/// the genre or filter is left to the other stores.
pub(super) fn gog_filters(
    genre: &str,
    mode: &str,
    price: &str,
) -> Option<Vec<(&'static str, String)>> {
    let mut query = Vec::new();
    match genre {
        "all" => {}
        "action" | "adventure" | "strategy" | "simulation" | "racing" | "sports" | "shooter" => {
            query.push(("genres", format!("in:{genre}")))
        }
        "rpg" => query.push(("genres", "in:rpg".into())),
        _ => {
            let tag = match genre {
                "horror" => "horror",
                "indie" => "indie",
                "puzzle" => "puzzle",
                "platformer" => "platformer",
                "roguelike" => "roguelike",
                "metroidvania" => "metroidvania",
                "jrpg" => "jrpg",
                "survival" => "survival",
                "openworld" => "open-world",
                "stealth" => "stealth",
                "citybuilder" => "city-builder",
                "management" => "management",
                "cards" => "card-game",
                "visualnovel" => "visual-novel",
                "cozy" => "cozy",
                "casual" => "casual",
                "fps" => "fps",
                "fighting" => "fighting",
                "soulslike" => "souls-like",
                "hackslash" => "hack-and-slash",
                "bulletheaven" => "bullet-hell",
                "datingsim" => "dating-sim",
                "towerdefense" => "tower-defense",
                "pointclick" => "point-and-click",
                "survivalhorror" => "survival-horror",
                "arcade" => "arcade",
                "sandbox" => "sandbox",
                "storyrich" => "story-rich",
                "pixel" => "pixel-graphics",
                "turnbased" => "turn-based",
                "rts" => "rts",
                "rhythm" => "rhythm",
                "scifi" => "sci-fi",
                "fantasy" => "fantasy",
                "space" => "space",
                "walkingsim" => "walking-simulator",
                "crafting" => "crafting",
                "psychhorror" => "psychological-horror",
                "mystery" => "mystery",
                "detective" => "detective",
                "farming" => "farming",
                "zombies" => "zombies",
                "cyberpunk" => "cyberpunk",
                "partygame" => "party-game",
                "dungeoncrawler" => "dungeon-crawler",
                "lootershooter" => "looter-shooter",
                "tacticalrpg" => "tactical-rpg",
                "crpg" => "crpg",
                "deckbuilding" => "deckbuilding",
                "shmup" => "shoot-em-up",
                "beatemup" => "beat-em-up",
                "lifesim" => "lifesim",
                "fishing" => "fishing",
                "cooking" => "cooking",
                "vr" => "vr",
                // Co-op is a feature there, so it cannot also pick a player mode.
                "coop" if mode == "all" => {
                    query.push(("features", "in:coop".into()));
                    ""
                }
                _ => return None,
            };
            if !tag.is_empty() {
                query.push(("tags", format!("in:{tag}")));
            }
        }
    }
    match mode {
        "all" => {}
        "single" => query.push(("features", "in:single".into())),
        "multi" => query.push(("features", "in:multi".into())),
        // GOG has no online-only games to speak of.
        _ => return None,
    }
    match price {
        "all" => {}
        "free" => query.push(("price", "between:0,0".into())),
        "paid" => query.push(("price", "between:0.01,1000".into())),
        "under5" => query.push(("price", "between:0.01,5".into())),
        "under10" => query.push(("price", "between:0.01,10".into())),
        "under20" => query.push(("price", "between:0.01,20".into())),
        _ => return None,
    }
    Some(query)
}

async fn gog_request(
    state: &AppState,
    filters: &[(&'static str, String)],
    extra: &[(&'static str, String)],
) -> Result<Vec<StoreGame>, String> {
    let mut query: Vec<(&str, String)> = vec![
        ("limit", "100".into()),
        ("productType", "in:game".into()),
        ("countryCode", "US".into()),
        ("locale", "en-US".into()),
        ("currencyCode", "USD".into()),
    ];
    query.extend(filters.iter().cloned());
    query.extend(extra.iter().cloned());
    state.providers.pace("gog").await;
    let body = crate::providers::json_response(
        state
            .client
            .get("https://catalog.gog.com/v1/catalog")
            .query(&query),
    )
    .await;
    progress_tick();
    Ok(gog_products(&body?))
}

#[derive(Default)]
pub(super) struct Lists {
    pub trending: Vec<StoreGame>,
    pub released: Vec<StoreGame>,
    pub rated: Vec<StoreGame>,
    pub upcoming: Vec<StoreGame>,
}

fn civil_year(ms: u64) -> u64 {
    // Days since 1970-01-01 to a calendar year.
    let z = (ms / 86_400_000) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let month = (5 * doy + 2) / 153;
    let year = yoe + era * 400 + i64::from(month >= 10);
    year as u64
}

/// GOG's lists for one genre and filter; each one that fails is left empty.
pub(super) async fn gog_lists(state: &AppState, genre: &str, mode: &str, price: &str) -> Lists {
    let mut lists = Lists::default();
    let Some(filters) = gog_filters(genre, mode, price) else {
        return lists;
    };
    let year = civil_year(crate::now());
    let order = |value: &str| ("order", value.to_owned());
    lists.trending = gog_request(state, &filters, &[order("desc:trending")])
        .await
        .unwrap_or_default();
    let range = ("releaseDate", format!("between:{},{year}", year - 1));
    lists.released = gog_request(state, &filters, &[order("desc:trending"), range])
        .await
        .unwrap_or_default();
    let newest = gog_request(
        state,
        &filters,
        &[
            order("desc:releaseDate"),
            ("releaseStatuses", "in:new-arrival".into()),
        ],
    )
    .await
    .unwrap_or_default();
    lists.released = interleave(lists.released, newest, 2);
    lists.rated = gog_request(state, &filters, &[order("desc:score")])
        .await
        .unwrap_or_default();
    lists.upcoming = gog_request(
        state,
        &filters,
        &[("releaseStatuses", "in:upcoming".into())],
    )
    .await
    .unwrap_or_default();
    lists
}

/// GOG matches for a typed name.
pub(super) async fn gog_search(
    state: &AppState,
    term: &str,
    genre: &str,
    mode: &str,
    price: &str,
) -> Vec<StoreGame> {
    let Some(filters) = gog_filters(genre, mode, price) else {
        return Vec::new();
    };
    gog_request(
        state,
        &filters,
        &[
            ("order", "desc:trending".into()),
            ("query", format!("like:{term}")),
        ],
    )
    .await
    .unwrap_or_default()
}

fn epic_art(item: &Value, kind: &str) -> Option<String> {
    item["keyImages"]
        .as_array()?
        .iter()
        .find(|image| image["type"] == kind)
        .and_then(|image| image["url"].as_str())
        .filter(|url| crate::artwork::allowed_url(url))
        .map(str::to_owned)
}

/// "2026-12-17T15:00:00.000Z" as "Dec 17".
fn short_date(text: &str) -> Option<String> {
    let month: usize = text.get(5..7)?.parse().ok()?;
    let day: u32 = text.get(8..10)?.parse().ok()?;
    (1..=12)
        .contains(&month)
        .then(|| format!("{} {day}", MONTHS[month - 1]))
}

/// Epic's current and announced free games, as (free now, free soon).
pub(super) fn epic_games(body: &Value) -> (Vec<StoreGame>, Vec<StoreGame>) {
    let mut now = Vec::new();
    let mut soon = Vec::new();
    let elements = body["data"]["Catalog"]["searchStore"]["elements"]
        .as_array()
        .into_iter()
        .flatten();
    for item in elements {
        // Mystery-game teasers and add-ons are not games to open.
        if item["offerType"] != "BASE_GAME" || item["status"] != "ACTIVE" {
            continue;
        }
        let offers = |key: &str| -> Vec<Value> {
            item["promotions"][key]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|group| group["promotionalOffers"].as_array().into_iter().flatten())
                .filter(|offer| offer["discountSetting"]["discountPercentage"] == 0)
                .cloned()
                .collect()
        };
        let (current, upcoming) = (offers("promotionalOffers"), offers("upcomingPromotionalOffers"));
        let page = item["offerMappings"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(item["catalogNs"]["mappings"].as_array().into_iter().flatten())
            .filter_map(|mapping| mapping["pageSlug"].as_str())
            .chain(item["productSlug"].as_str())
            .chain(item["urlSlug"].as_str())
            .map(|page| page.trim_end_matches("/home"))
            .find_map(slug);
        let (Some(title), Some(id), Some(page), Some(image)) = (
            item["title"].as_str(),
            item["id"].as_str(),
            page,
            epic_art(item, "OfferImageWide").or_else(|| epic_art(item, "OfferImageTall")),
        ) else {
            continue;
        };
        let (list, released) = if let Some(offer) = current.first() {
            (
                &mut now,
                format!(
                    "Free until {}",
                    short_date(offer["endDate"].as_str().unwrap_or_default()).unwrap_or_default()
                ),
            )
        } else if let Some(offer) = upcoming.first() {
            (
                &mut soon,
                format!(
                    "Free from {}",
                    short_date(offer["startDate"].as_str().unwrap_or_default()).unwrap_or_default()
                ),
            )
        } else {
            continue;
        };
        let digest = Sha256::digest(id.as_bytes());
        list.push(StoreGame {
            app_id: u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]),
            title: title.trim().to_owned(),
            released: released.trim_end().to_owned(),
            price: Some("Free".into()),
            image,
            cover: epic_art(item, "OfferImageTall"),
            tags: Vec::new(),
            source: "epic".into(),
            url: Some(format!("https://store.epicgames.com/en-US/p/{page}")),
        });
    }
    (now, soon)
}

pub(super) async fn epic_free(state: &AppState) -> (Vec<StoreGame>, Vec<StoreGame>) {
    state.providers.pace("epic").await;
    let body = crate::providers::json_response(
        state
            .client
            .get("https://store-site-backend-static-ipv4.ak.epicgames.com/freeGamesPromotions")
            .query(&[("locale", "en-US"), ("country", "US"), ("allowCountries", "US")]),
    )
    .await;
    progress_tick();
    body.map(|body| epic_games(&body)).unwrap_or_default()
}

/// One extra game after every `every` of the base list, then any left over, so
/// the other stores show among Steam's most popular instead of after them.
pub(super) fn interleave(
    base: Vec<StoreGame>,
    extra: Vec<StoreGame>,
    every: usize,
) -> Vec<StoreGame> {
    let mut seen = std::collections::HashSet::new();
    let mut extra = extra
        .into_iter()
        .filter(|game| seen.insert((game.source.clone(), game.app_id)))
        .collect::<std::collections::VecDeque<_>>();
    let mut merged = Vec::with_capacity(base.len() + extra.len());
    for (index, game) in base.into_iter().enumerate() {
        merged.push(game);
        if (index + 1) % every == 0 {
            merged.extend(extra.pop_front());
        }
    }
    merged.extend(extra);
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn game(source: &str, id: u32) -> StoreGame {
        StoreGame {
            app_id: id,
            title: format!("{source}{id}"),
            released: String::new(),
            price: None,
            image: String::new(),
            cover: None,
            tags: Vec::new(),
            source: source.into(),
            url: None,
        }
    }

    #[test]
    fn reads_gog_products_with_dates_prices_and_art() {
        let body = json!({"products":[
            {"id":"1904413710","slug":"sanitarium_enhanced","title":"Sanitarium Enhanced",
             "releaseDate":"2026.12.15",
             "coverHorizontal":"https://images.gog-statics.com/w.png",
             "coverVertical":"https://images.gog-statics.com/t.jpg",
             "price":{"final":"$11.99","finalMoney":{"amount":"11.99"}}},
            {"id":"2","slug":"free_one","title":"Free One","releaseDate":"2020.01.02",
             "coverHorizontal":"https://images.gog-statics.com/w.png",
             "price":{"final":"$0.00","finalMoney":{"amount":"0.00"}}},
            {"id":"3","slug":"soon","title":"Soon","releaseDate":"2027.03.25",
             "coverHorizontal":"https://images.gog-statics.com/w.png","price":null},
            {"id":"4","slug":"../x","title":"Bad","coverHorizontal":"https://images.gog-statics.com/w.png"},
            {"id":"5","slug":"elsewhere","title":"Bad","coverHorizontal":"https://elsewhere.example/w.png"}
        ]});
        let games = gog_products(&body);
        assert_eq!(games.len(), 3);
        assert_eq!(games[0].source, "gog");
        assert_eq!(games[0].released, "Dec 15, 2026");
        assert_eq!(games[0].price.as_deref(), Some("$11.99"));
        assert_eq!(
            games[0].url.as_deref(),
            Some("https://www.gog.com/en/game/sanitarium_enhanced")
        );
        assert!(games[0].cover.is_some() && games[1].cover.is_none());
        assert_eq!(games[1].price.as_deref(), Some("Free"));
        assert_eq!(games[2].price, None);
    }

    #[test]
    fn maps_genres_and_filters_to_gog_or_leaves_it_out() {
        assert_eq!(gog_filters("all", "all", "all"), Some(vec![]));
        assert_eq!(
            gog_filters("rpg", "single", "free"),
            Some(vec![
                ("genres", "in:rpg".into()),
                ("features", "in:single".into()),
                ("price", "between:0,0".into())
            ])
        );
        assert_eq!(
            gog_filters("horror", "all", "all"),
            Some(vec![("tags", "in:horror".into())])
        );
        assert_eq!(
            gog_filters("all", "all", "under20"),
            Some(vec![("price", "between:0.01,20".into())])
        );
        assert_eq!(gog_filters("idler", "all", "all"), None);
        assert_eq!(gog_filters("all", "mmo", "all"), None);
        assert_eq!(gog_filters("coop", "single", "all"), None);
        assert_eq!(gog_filters("../x", "all", "all"), None);
    }

    #[test]
    fn reads_epics_free_games_and_skips_teasers() {
        let item = |title: &str, kind: &str, current: bool| {
            let window = json!([{"promotionalOffers":[{
                "startDate":"2026-12-10T16:00:00.000Z","endDate":"2026-12-17T16:00:00.000Z",
                "discountSetting":{"discountPercentage":0}}]}]);
            json!({"title":title,"id":format!("id-{title}"),"offerType":kind,"status":"ACTIVE",
                "productSlug":"some-game/home",
                "keyImages":[
                    {"type":"OfferImageTall","url":"https://cdn1.epicgames.com/t"},
                    {"type":"OfferImageWide","url":"https://cdn1.epicgames.com/w"}],
                "promotions":{
                    "promotionalOffers": if current {window.clone()} else {json!([])},
                    "upcomingPromotionalOffers": if current {json!([])} else {window}}})
        };
        let body = json!({"data":{"Catalog":{"searchStore":{"elements":[
            item("Now", "BASE_GAME", true),
            item("Soon", "BASE_GAME", false),
            item("Mystery Game", "OTHERS", true)
        ]}}}});
        let (now, soon) = epic_games(&body);
        assert_eq!((now.len(), soon.len()), (1, 1));
        assert_eq!(now[0].released, "Free until Dec 17");
        assert_eq!(soon[0].released, "Free from Dec 10");
        assert_eq!(now[0].url.as_deref(), Some("https://store.epicgames.com/en-US/p/some-game"));
        assert_eq!(now[0].cover.as_deref(), Some("https://cdn1.epicgames.com/t"));
    }

    #[test]
    fn other_stores_are_spread_through_the_steam_list() {
        let steam: Vec<_> = (1..=6).map(|id| game("steam", id)).collect();
        let gog = vec![game("gog", 1), game("gog", 1), game("gog", 2), game("gog", 3)];
        let merged = interleave(steam, gog, 3);
        let order: Vec<_> = merged.iter().map(|g| g.title.as_str()).collect();
        assert_eq!(
            order,
            ["steam1", "steam2", "steam3", "gog1", "steam4", "steam5", "steam6", "gog2", "gog3"]
        );
    }

    #[test]
    fn the_year_comes_from_the_clock() {
        assert_eq!(civil_year(0), 1970);
        assert_eq!(civil_year(1_797_467_706_000), 2026);
        assert_eq!(civil_year(1_798_761_600_000), 2027);
    }
}
