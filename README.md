<p align="center">
  <img src="docs/media/banner.svg" alt="SlopLauncher — Your games. Your launcher. Open source." width="100%">
</p>

<p align="center">
  <img alt="Created with Codex" src="https://img.shields.io/badge/Created_with-Codex-bed9c5?style=flat-square&amp;labelColor=202a24">
  <img alt="100% vibe coded" src="https://img.shields.io/badge/vibe_coded-100%25-bed9c5?style=flat-square&amp;labelColor=202a24">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-bed9c5?style=flat-square&amp;labelColor=202a24"></a>
  <img alt="Platform: Windows" src="https://img.shields.io/badge/Windows-desktop-202a24?style=flat-square&amp;labelColor=101613">
  <img alt="Built with Tauri, Rust and Svelte" src="https://img.shields.io/badge/Tauri_2-Rust_%2B_Svelte_5-bed9c5?style=flat-square&amp;labelColor=202a24">
</p>
<p align="center">
  <a href="#getting-started">Get started</a> · <a href="#a-library-that-fits-you">Features</a> · <a href="docs/GETTING-STARTED.md">Setup guide</a> · <a href="https://github.com/Clappingfetus/SlopLauncher/issues">Report an issue</a>
</p>

SlopLauncher brings your owned games, installed games, and manually added titles into a compact Windows desktop library. Browse covers, open rich game details, organize a backlog, and launch the version you want.

Built around responsive navigation, local persistence, and a quiet interface. **Early development:** expect rough edges and changing third-party integrations. There is no signed installer yet.

![SlopLauncher Home with eight fictional games, including Trash Tycoon and Grandma Fighter](docs/media/home.png)

*Home showing Recent Activity and custom Collections, with original cover art for eight fictional games.*

## Yes, it is entirely vibe coded

**100% vibe coded with Codex.** The development process involves describing an unreasonable number of launcher features, saying “make it faster,” and discovering that there is, in fact, another edge case.

The name is SlopLauncher. We felt disclosure was already fairly prominent.

We vibe coded a better launcher than Epic. lol

Underneath the vibes are actual tests, a Rust backend, and an ongoing campaign against duplicate games. Bugs are welcome in the issue tracker; they have already made themselves welcome in development.

*Built to organize the games we will definitely play right after we finish organizing them.*

## A library that fits you

| Browse & play | Organize & discover |
| --- | --- |
| Full owned libraries from five PC stores | Manual Collections and rule-based live Collections |
| Multiple installation folders per source | Smart Collections combining tags, size, dates, playtime, and ratings |
| Store versions together, with a saved preferred copy | Favorites and hidden status shared across matching duplicates |
| Manual games and experimental emulator profiles | HowLongToBeat **Main + Extras** sorting |
| Game details, artwork controls, and contextual actions | Consensus ratings, score ranges, and automatic rating groups |
| Compact covers, themes, keyboard and controller navigation | A dedicated Hidden Games view with duplicate grouping |
| Big picture mode for the couch, with ambient menu music | Play Next queue, star ratings and a Stats page |
| Store page: trending, new, top rated and upcoming | Steam, Epic, GOG, itch.io and gg.deals inside the app |

### Your sources, together

**Steam · Epic Games · GOG · Amazon Games · itch.io**

Connect accounts for owned libraries, scan supported local installations, or add games manually. SlopLauncher can also detect installs started directly in Steam. Supported install and launch actions hand off to the appropriate store client. Unofficial store protocols can change.

**Emulation is an experimental alpha feature.** Emulated games use configurable profiles for RetroArch and other emulators, including PlayStation, Switch, GameCube, and Wii U systems. Supply your own emulator and game files, and check that the emulator supports your game.

### Details worth opening

- **Store.** Browse trending, new, top rated and upcoming games by genre, or open the Steam, Epic, GOG, itch.io and gg.deals storefronts in the app. Sign-in cookies stay on your PC.
- **Metadata and artwork.** Connect IGDB, SteamGridDB, or ScreenScraper if you want additional information and artwork. Native store covers take priority for PC games, and SteamGridDB can fill gaps. ScreenScraper can supply console metadata and box art for emulated games. Choose alternate covers or backgrounds per game.
- **Useful links.** Open PCGamingWiki, HowLongToBeat, relevant store and community pages, and verified Nexus Mods entries from game details.
- **Ratings.** See Steam, GOG, Metacritic, and itch.io user ratings alongside OpenCritic critic scores, when available. The consensus weights user ratings **60%** and critic scores **40%**. When only one category is available, it supplies the score. Sorting uses the precise score and stars display in half-star increments.
- **Achievements.** See Steam achievement progress and link individual emulated games to RetroAchievements sets. The catalog remains visible when player progress is unavailable.
- **Screenshots.** Browse a game's gallery from its details page. The viewer keeps its place when the gallery refreshes and supports keyboard navigation.

Home opens by default with horizontally scrolling shelves for activity, recent games, release dates, HLTB Main + Extras times, and each collection. Drag shelf titles to save a custom order. On a fresh desktop launch, Home prepares cached artwork behind the animated SlopLauncher mark, with a progress display that follows real loading.

The search field in the top bar works from every page, and Ctrl K opens the quick launcher. Library filters include sources and tags. Select multiple games with the selection controls, Ctrl-click, or Shift-click to update favorites, hidden status, collections, or banish them together. Banished games stay blocked from imports and scans. Restore them from **Settings → Banished games** to fetch fresh metadata and artwork. Installed game files and personal notes are kept.

External data is cached and refreshed through a bounded background queue. New games and identity changes are handled dynamically, and failed providers leave the library usable. Data coverage and matching quality vary by service.

## Screenshots

[Home and Collections](docs/media/home.png)

![Desktop startup with the glowing S outline and percentage above the progress bar](docs/media/startup.png)

*Desktop startup with the animated S outline and loading progress.*

![SlopLauncher Library with fictional games and sample cover illustrations](docs/media/library.png)

*Library view with fictional games and sample artwork.*

![Game details for a fictional entry with artwork and game actions](docs/media/game-details.png)

*Game details for a fictional title, with sample artwork and library actions.*

## Getting started

Download the Windows x64 executable from the [v0.15.0 release](https://github.com/Clappingfetus/SlopLauncher/releases/tag/v0.13.4). The executable is unsigned and requires Microsoft Edge WebView2 Runtime. The release includes the notes and SHA-256 checksum.

Prefer to build from source? You will need:

- Windows with Microsoft Edge WebView2 Runtime
- Node.js **22.12+** and npm
- Rust stable with the MSVC toolchain
- Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK

```powershell
git clone https://github.com/Clappingfetus/SlopLauncher.git
cd SlopLauncher
npm ci
npm run desktop
```

Create an optimized executable:

```powershell
npm run desktop:build
```

The executable is written to `src-tauri/target/release/sloplauncher.exe`. On first launch, open **Manage sources** or the optional **Setup wizard**, connect only the services you want, then configure metadata providers in **Settings**. [Read the setup guide →](docs/GETTING-STARTED.md)

<details>
<summary><strong>Development commands</strong></summary>

```powershell
npm run dev           # Browser UI preview with fictional sample data
npm run check         # Svelte and TypeScript checks
npm test              # Frontend regression tests
cargo test --manifest-path src-tauri/Cargo.toml
npm run desktop       # Native development app
npm run desktop:build # Optimized Windows executable
```

The desktop wrapper also supports an optional project-local Rust toolchain under `.tools/`. A browser preview cannot access native account credentials, scan disks, or launch desktop games.

</details>

## Local data & privacy

Your library lives locally in `%APPDATA%/com.sloplauncher.desktop`. Credentials are stored through the native Windows DPAPI-protected boundary, not browser local storage. Optional online integrations contact their respective services.

**This repository contains no personal API keys, access tokens, account databases, scraped metadata, or downloaded box art.** Each user supplies their own connections. Shared public Epic/GOG OAuth client constants are part of the protocol adapters; they do not grant access to an account.

See [security and publication boundaries](SECURITY.md). Do not attach database files, tokens, or unredacted logs to issues.

## Recent changes

- A new Store page with trending, new, top rated and upcoming games by genre.
- Steam, Epic, GOG, itch.io and gg.deals open inside the app, and sign-ins are remembered.
- The Store hides games you already own unless you ask for them.
- Store filters for single-player, multi-player, MMO, free and paid games.
- Store recommendations based on your recently played games, and a Steam store search box.

Read the [v0.15.0 changelog](CHANGELOG.md) for the complete release notes.

## Contributors

- [Clappingfetus](https://github.com/Clappingfetus), creator and maintainer
- Claude (Anthropic)
- Codex (OpenAI)
- Gemini (Google)

---

Built with **Tauri 2 · Rust · Svelte 5 · TypeScript · SQLite**. Independent project; not affiliated with the stores or metadata services listed above. Third-party names belong to their respective owners.

Licensed under the [MIT License](LICENSE).
