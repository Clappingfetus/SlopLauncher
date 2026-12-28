# Changelog

## Unreleased

### Steam

- **Send to Steam** in the right-click and game menus adds an installed game to your Steam library as a non-Steam shortcut, with its box art, background and wide capsule. It works for emulated games, manual games, GOG, Epic, itch and Amazon copies.
- Your existing Steam shortcuts are kept, and the shortcut file is backed up before each change. Steam must be closed, because it rewrites that file when it exits.
- Sending the same game again never makes a duplicate, and renaming it in SlopLauncher renames the Steam entry. Art you set inside Steam is not replaced.

### Downloads

- New Downloads page lists installs and updates that are downloading, queued, paused or waiting for an update. A count shows beside it in the sidebar.
- Steam installs and updates show real progress, read from Steam's own records, on the box art, on the Downloads page and in the game's action bar. Updates Steam has found but not started appear as pending, with an Update button.
- Installs you start for Epic, GOG, itch and Amazon games appear as waiting until the store's app finishes and the game is detected. Those stores do not report progress to other apps.

## v0.17.0 · December 19, 2026

### Store

- The Store shows your saved lists at once and updates them quietly in the background. The building bar appears only when nothing is saved yet.
- Picking several genres builds one list with one progress bar and reuses the genres already saved.
- The default Store list is brought up to date after the app starts.
- Store genres fit on one row, with the rest under More genres.

### Library and game pages

- Covers show a colored score pill. Grouping, sorting, smart collections and the game page use the same consensus score.
- Your own rating now goes to 10 stars.
- Home, Library, Recently played, Favorites and collections can show PC games, emulated games or both.
- Covers have a new button layout, show the store logo under the art and use short console names.
- Box art of games that are not installed is dimmed. You can turn this off in Settings.
- Active filters show as chips with Clear all, and a filter can be saved as a smart collection.
- The Select games and Pick for me buttons are gone. Ctrl click or Shift click a cover to select games.
- Search says how many hidden games match and can show them.
- Edit details changes title, description, developer, publisher, release date and genres, and later lookups keep your text.
- A game without background art gets a compact header, and screenshots are a single sideways strip.

### Settings and appearance

- Settings is a gear beside the logo, and Manage sources is inside Settings.
- Ten new color themes, six of them multicolor.
- Text size can be set from 90% to 140%.
- A Storage page shows installed games by drive.
- The Activity log under Emulation shows each metadata lookup as it happens.
- Disconnect asks before erasing a saved key or account.
- A library that will not open shows a plain message with Retry and Restore from backup.

### Play time and achievements

- Emulated games are matched to RetroAchievements automatically, including zipped games and most disc games.
- Stats counts hidden games that have play time and separates played games with no status.

### Interface

- One search field sits in the top bar of every page. Typing anywhere shows the matches in your library, and Ctrl K still opens the quick launcher.
- Secondary text is a step larger and lighter.
- Page titles are no longer repeated above the heading. The path at the top shows only on a game's page.
- A game's page puts Favorite beside Play, groups the external links apart, spells out How long to beat, and drops the single-tab bar.
- Group by and Sort by look like buttons, and Your progress opens a themed list.
- Every source shows a count, Emulated and Manually added have new icons, and the drag hint shows only while a collection is empty.
- Home moved Reset row order into a menu and dropped the Open Library button and game count.

### Emulation and library

- Emulated games get box art from the free libretro-thumbnails archive, with no account needed. An IGDB cover fills in when the archive has none.
- Box art that is not portrait is shown whole instead of being cropped.
- A game without box art shows a blurred screenshot with its title.
- Change Artwork can search every connected art source for any title you type.
- Change Artwork can use a picture from your computer. The app keeps its own copy.
- Emulated games can be removed from the library in their menu. Game files are kept, and a scan adds them again.
- Hovering an emulated game and its details page show its file name.
- An emulated game can be listed under its file name instead of its title.
- The Emulated section has a button for each system, a filter for original releases, fan translations and ROM hacks, and a label on translated and hacked games.
- A RetroArch game's page lists its save states with their pictures. Pick one to carry on from it.
- Choosing a system shows its own header with one emulator setting for all of its games.
- The Emulated section starts with your recently played games, for all systems or the one you chose.
- An emulated game's menu has Continue, which loads its latest save state, and Play with, which tries another core or emulator.
- Your RetroArch screenshots appear on the game's page.
- LaunchBox Games Database is a new source of box art, details and community scores for emulated games. Download it from Settings.
- Removing a game from the library no longer stalls a large library.
- Recently played covers are the same size as the rest of the library, with a line between the two.
- Find game details on an emulated game can search by its title or by its file name.
- Game pages show more review scores: IGDB critics and players, magazine and site scores from Wikipedia, and ScreenScraper's community score. Games from consoles before the Xbox 360 generation show these in place of PC store ratings.
- Choose a screen look (CRT, handheld LCD, sharp pixels) for a system or a single game. Looks use RetroArch's own shaders.
- An emulated game's page lists what its file name says: region, language, translation credits and more.
- For emulated games, Browse Game Files became Show ROM in Folder, Banish became Never Add This File Again, and the PCGamingWiki button and install folder are gone.
- Regions, translations and hacks of an emulated game share one tile, with a version picker on its page. Settings can turn this off.
- Missing BIOS files and emulator problems are shown on the game's page before you play.

## v0.15.0 · December 17, 2026

### Emulation

- Emulation settings are split into Emulators, Get emulators, ROM folders and Scan.
- Get emulators lists every supported emulator with its systems and a button that opens the project's official site. Emulators that already have a profile are marked ready.
- ROM folders: add one folder, or a folder that holds one folder per system. Each folder is matched to a system from its name, whether it is written in full ("Super Nintendo"), with the company ("Sony - PlayStation 2"), in RetroBat or EmulationStation short form ("psx", "mame") or LaunchBox style. Anything unclear is left for you to choose.
- Each folder uses a profile that runs its system, which you can change. Folders without one point you to Get emulators.
- Scan reads one folder or all of them and lists game names only, using just the file types that folder's emulator accepts. Pictures, manuals, data lists, saves, videos and loose disc pieces are left out, and games already in your library are marked.
- Games on several discs ("Game (Disc 1)", "Game (Disc 2)", also Disk or CD) are listed once with their disc count and imported as a single game. SlopLauncher keeps one playlist for the discs in its own folder, so your ROM folders are never changed.
- Fixing a wrong match after import: on an emulated game, Edit details now searches IGDB for that console and lets you pick the right game (or go back to automatic matching). A link there opens the emulator settings to change the title, system or game file. The RetroAchievements link and artwork pickers were already on the page.
- Hovering a scanned game shows its file name, or the file names of all its discs.
- Scan has one Import button. It stays greyed out until you tick games, and "Select all" is the only way to import everything. Nothing is added until you choose.
- New Imported games tab lists your emulated games by system. Tick games and remove them, or remove a whole system at once, with an undo afterwards. Only library entries go: your ROM files are never deleted.
- Drop ROM files or game folders onto the Emulated view of your library. SlopLauncher cleans each title, guesses the system from the file type, and lets you confirm both before adding. If a system has no emulator yet, it sends you to set one up and offers the games again when you return.
- MAME and FinalBurn Neo arcade zips such as sf2.zip import under their real titles, using name lists built into the app. BIOS and device files are left out of arcade and Neo Geo scans.
- RetroArch Setup has its own tab: it scans your installed cores, recommends missing ones and sets up systems in one click.
- RetroAchievements matches games by file hash, and can switch on achievements in RetroArch, DuckStation and PCSX2.

### Performance

- The app stays responsive while it looks up artwork and game details, especially with large libraries.
- Dropping ROMs on the window and importing them no longer freezes it.

[Compare v0.14.1 and v0.15.0](https://github.com/Clappingfetus/SlopLauncher/compare/v0.14.1...v0.15.0).

## v0.14.1 · December 17, 2026

### Settings

- Settings makes use of the full window width. A side panel sits beside each section: a live preview of your theme, cover size and spacing in Appearance; games, installed, favorites and per-store counts plus sync and cover status in Library; your data and what a backup holds in Desktop & data; and which connections are active in Accounts & keys.
- Emulation shows your profiles in a list next to the profile editor, so adding or editing a profile no longer pushes the page down. The editor fits fields into two columns.

[Compare v0.14.0 and v0.14.1](https://github.com/Clappingfetus/SlopLauncher/compare/v0.14.0...v0.14.1).

## v0.14.0 · December 17, 2026

### Settings

- Settings is reorganized into a side menu: Appearance, Library, Desktop & data, Accounts & keys and Emulation. One section shows at a time, with a short description and labeled groups. The title and menu stay in place while a section scrolls.

### Emulation

- The emulator profile Systems dropdown is grouped by maker and gains about 35 systems, including NES, SNES, N64, Game Boy, GBA, DS, 3DS, Wii, Genesis, Saturn, Dreamcast, PSP, Xbox, Xbox 360, Neo Geo, arcade, 3DO and MSX.
- New presets: Mesen, Snes9x, Project64, mGBA, melonDS, Azahar, BlastEm, Flycast, PPSSPP, xemu and Xenia. Dolphin now covers the Wii, and RetroArch works with nearly every new system.
- Artwork and achievement matching cover the new systems.
- Switch presets: Eden, Ryubing / Ryujinx and Citron. PlayStation 4: shadPS4.
- Custom emulators: tick every console an emulator can play, limit it to your own game file types, and set its working folder. When you add a game you pick which of its consoles it belongs to.

[Compare v0.13.4 and v0.14.0](https://github.com/Clappingfetus/SlopLauncher/compare/v0.13.4...v0.14.0).

## v0.13.4 · December 17, 2026

### Store

- The "Building your storefront" bar is slimmer and its space is always kept, so the page no longer moves when it appears or disappears.
- The bar's motion runs on the graphics card for smooth movement, and is bolder.
- Fixed: the bar looked still on PCs with Windows animation effects off. It now follows the app's own Animations setting instead.

[Compare v0.13.3 and v0.13.4](https://github.com/Clappingfetus/SlopLauncher/compare/v0.13.3...v0.13.4).

## v0.13.3 · December 17, 2026

### Store

- Genre filters are in alphabetical order, after All.
- Right-click (or Ctrl-click) genres to pick up to five at once. Results come from all of them, and games that match the most chosen genres are listed first. **Clear selections** goes back to All.
- The price filter adds **Under $5**, **Under $10** and **Under $20**, which list paid games up to that price.
- The "Building your storefront" bar now sits under the store buttons, at their width, with a livelier animation.
- 33 more genres, such as Sandbox, Story Rich, Anime, Pixel Graphics, Turn-Based, RTS, Sci-fi, Fantasy, Cyberpunk, Dungeon Crawler, Deckbuilding, Farming Sim, Zombies and Battle Royale. GOG games are included wherever GOG has a matching category.

[Compare v0.13.2 and v0.13.3](https://github.com/Clappingfetus/SlopLauncher/compare/v0.13.2...v0.13.3).

## v0.13.2 · December 16, 2026

### Store

- Fixed: play and install buttons on store pages, such as Steam's **Yes, Steam is installed**, now open the store's app. Only a store's own pages can do this, and only to show, install or play a game.
- Ten more genres: Hack & Slash, Bullet Heaven, Idler, Action RPG, Dating Sim, Tower Defense, Character Action, Point & Click, Survival Horror and Arcade.
- GOG games are mixed into the Store lists and search, and Epic's current and announced free games appear in Trending and Coming soon. Each card shows a small icon for its store. A game sold in more than one store is listed once, from your preferred store (Settings, Preferred platform). Epic's full catalog is not available without signing in, so only its free games are shown.
- Stores are asked for one list at a time, more slowly, and a "Building your storefront" bar shows the progress, so Steam no longer limits the app while a cache is built. A limit now makes the app wait and try again.
- Player and price filters are applied by Steam, so filtered lists are filled with matching games.
- Lists, searches, recommendations and cover art are cached on this PC. A saved list opens at once and updates when it is more than six hours old.

[Compare v0.13.1 and v0.13.2](https://github.com/Clappingfetus/SlopLauncher/compare/v0.13.1...v0.13.2).

## v0.13.1 · December 16, 2026

### Store

- Games already in your library are now hidden. Tick **Show owned games** to see them; the choice is remembered. Games are matched by Steam ID, or by title for copies from other stores.
- Quick filters show all, single-player, multi-player or MMO games, and any price, free or paid.
- A **Recommended** section at the top suggests games similar to your last 15 recently played games, once you have played at least 15.
- A search box finds any game on the Steam store.

[Compare v0.13.0 and v0.13.1](https://github.com/Clappingfetus/SlopLauncher/compare/v0.13.0...v0.13.1).

## v0.13.0 · December 16, 2026

### Store

- A new Store page above Hidden Games shows Trending, New releases, Top rated and Coming soon games with portrait cover art, across 30 genre filters. Lists and prices come from the public Steam store (US) and are cached for six hours. Games you own on Steam are marked.
- Buttons open Steam, Epic Games, GOG, itch.io and gg.deals inside SlopLauncher. Cookies are kept on this PC, so sign-ins are remembered between visits.

[Compare v0.12.0 and v0.13.0](https://github.com/Clappingfetus/SlopLauncher/compare/v0.12.0...v0.13.0).

## v0.12.0 · December 5, 2026

### Big picture mode, rebuilt

- Home, Library, Search, Stats and Settings, with animated movement between them.
- Choosing a game opens a game page made for the TV: play, favorite, rate, set progress, collections, screenshots, achievements, news, notes and links.
- Clearer controller navigation with on-screen button hints, an options menu, and an on-screen keyboard.
- Its own settings: text and cover size, background artwork, clock, button labels, music and menu sounds, opening animation, Home rows, and starting in big picture.
- The opening animation now plays when Windows animation effects are turned off, and the menu music is louder.

### Stats

- Redesigned, with library progress, most played, where your games are, top genres and your ratings.

### Fixes

- The cover hover shine works when Windows animation effects are off. One setting in big picture turns it and big picture animation off.

[Compare v0.11.0 and v0.12.0](https://github.com/Clappingfetus/SlopLauncher/compare/v0.11.0...v0.12.0).

## v0.11.0 · December 4, 2026

### Big picture mode

- A full-screen, controller-first view with an animated opening and quiet ambient menu music. Open it from the top bar, **Ctrl+K** or **F11**. The normal layout is unchanged.

### Your library

- **Play Next**: line games up in order, with its own Home shelf.
- Rate games with one to five stars, then sort and filter by your rating.
- A **Stats** page shows time played, most played, hours per month, your backlog and the year so far. Monthly figures start with this version.
- Sort by time played.
- **Back up** and **Restore** games, notes, ratings, collections and play history from Settings. Accounts and keys are never included.

### Everyday use

- Favorite and Hide are in the right-click menu for a single game.
- **Ctrl+K** also runs commands, such as Settings, a scan or opening a collection.
- Choose the page the app opens on, and your own accent color.
- Change a manually added game's program and launch arguments.
- Steam copies show recent developer news on their details page.
- The light sweep across a hovered cover now shows up over real box art.

[Compare v0.10.0 and v0.11.0](https://github.com/Clappingfetus/SlopLauncher/compare/v0.10.0...v0.11.0).

## v0.10.0 · December 4, 2026

### Play

- Play shows **Launching…** and then **Running**, and time played is tracked on this PC for games that run from their own folder. Store launchers that start a game elsewhere can't be timed.
- **Ctrl+K** opens a quick launcher from any page. Enter plays and Shift+Enter opens details.
- Play and Install are in the right-click menu. **Pick for me** opens a random unfinished installed game, favoring ones you haven't started.
- Controllers can browse and launch.

### Browse

- Back and forward work on every page, with Alt+arrows or mouse side buttons.
- Filter and group by progress. Home has a **Continue Playing** shelf.
- Arrow keys move around covers, Ctrl+scroll resizes them, and resting on a cover shows a summary card.
- Sort by installed size, with a total for the view.
- Press **?** for every shortcut. **/** searches the library.
- Hiding, unfavoriting and adding to collections offer **Undo**.

### Desktop

- The window reopens where you left it, and opening the app again brings the running one forward.
- Optional: minimize when a game starts, keep in the system tray, and start with Windows.
- A short **What's new** note appears after updating.

[Compare v0.9.71 and v0.10.0](https://github.com/Clappingfetus/SlopLauncher/compare/v0.9.71...v0.10.0).

## v0.9.71 · December 4, 2026

- Resource links on a game's details page (Wiki, HLTB, Discussions, Guides, Store, Mods and Achievements) now open inside SlopLauncher. **Back to Game Details** and back, forward, refresh and open-in-browser buttons appear in the top bar while a page is showing. Escape or any sidebar item also closes the page.
- Hold Ctrl or Shift while clicking a link to use your default browser. Downloads are blocked inside the app, so open the page in your browser to download.
- External pages run in a separate view with no access to SlopLauncher's commands.

[Compare v0.9.70 and v0.9.71](https://github.com/Clappingfetus/SlopLauncher/compare/v0.9.70...v0.9.71).

## v0.9.70 · December 4, 2026

- SlopLauncher checks GitHub for newer releases and shows **Update to vX.Y.Z** in the sidebar. Installing verifies the download, keeps one backup of your library, replaces the app and restarts it. Click the version number to check at any time. Version 0.9.69 and earlier need one manual download to get this.
- The interface has new accent lighting, hover motion, a Slate theme and a shared page layout. Card sizes and grid spacing are unchanged.
- Game details and Settings are reordered, and empty store views link to Sources.
- Home, search and imports repeat less work, and screenshots retry when you reconnect.
- The startup screen now follows real loading instead of a six-second timer. It tracks the library, the covers on screen and the page settling, then opens Home. If a cover stalls, it opens after a few seconds (15 at most) and loading continues on Home.

[Compare v0.9.69 and v0.9.70](https://github.com/Clappingfetus/SlopLauncher/compare/v0.9.69...v0.9.70).

## v0.9.69 · December 3, 2026

- The startup screen now lasts six seconds. The bar and percentage follow the same clock, reach halfway at three seconds, and finish before Home appears. A library that needs more time continues loading on Home.
- Home renders shelves as they approach the screen. Visible covers get priority, and SlopLauncher prepares more thumbnails while it is idle.
- Large libraries open with less work. SlopLauncher sends saved games from SQLite to the interface in one pass and reuses background metadata checks when you switch between games.
- When duplicate copies are grouped, store and installation filters now show a matching copy in the Library and game details. Your saved preferred copy still applies when you clear those filters.

[Compare v0.9.68 and v0.9.69](https://github.com/Clappingfetus/SlopLauncher/compare/v0.9.68...v0.9.69).

## v0.9.68 · November 28, 2026

### Startup and Home

- The desktop app opens with the glowing SlopLauncher S and an outward pulse that traces its outline. With reduced motion enabled, the pulse fades between stationary outlines.
- A thicker, glowing progress bar shows the elapsed percentage of the ten-second startup screen. Home prepares underneath it and shows its loading status if the library needs more time. A failed library load offers a retry.
- Home reads the prepared cover index alongside the library and batches cover preparation updates, helping large libraries show cached covers sooner.

### Installed games and store accounts

- Steam installs started in Steam itself are detected in the background. Overlapping install checks keep newer availability, paths, and sizes for each copy, and background Steam refresh preserves saved artwork.
- **Play now**, **Browse Game Files**, and uninstall use the current copy and handle failed saves or a changed selection more reliably. Source folder scans respect the current saved folder list.
- Expired store sign-ins can restart, and a malformed GOG completion link can be corrected while the session is active. Sync failures stay with the affected store, reconnecting resumes imports, and ownership refresh avoids adding duplicate versions to grouped games.

### Game details and metadata

- Steam metadata matching validates app IDs, accepts keyboard submission, and ignores outdated results after a rename. Rematching preserves locked fields. Provider match editors keep corrections in place and show validation messages beside the relevant fields.
- Nexus Mods links require current catalog verification with published mods. HowLongToBeat gives clearer guidance when estimates are unavailable. Game, review, artwork credit, and provider help links show errors in context.
- The screenshot viewer closes when you leave game details, retains its selected image and keyboard focus when a gallery refreshes or reorders, and provides feedback for images that fail to load.
- Steam and RetroAchievements show achievement definitions when player progress is unavailable. RetroAchievements restores keyboard focus after changing a linked set and skips saves for unchanged links.

### Library, collections, and emulation

- Returning from a library search result restores focus to search. Newly added custom tags and game collections are shown immediately, including additions made from a filtered collection list.
- Collection drafts keep manual membership edits when switching between snapshot and automatic modes. Automatic collections resolve and sort just the matching games in **Selected only**. Collection deletion and rule removal also have improved keyboard focus.
- The Library, Settings, and game details offer targeted retries for failed preference, theme, or collection saves. Notes autosave avoids duplicate writes, and failed Banish and Restore commands provide feedback.
- Manual PC and emulated game forms preserve drafts and ignore stale file or folder picker results. Emulator profile saves and cancel actions keep their feedback with the active form, and Settings counts profile usage more efficiently.

[Compare with the November 21 overnight release](https://github.com/Clappingfetus/SlopLauncher/compare/v0.9.67-overnight.20261121...v0.9.68).
