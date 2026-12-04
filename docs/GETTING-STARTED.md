# Set up SlopLauncher

1. Open the Windows x64 executable from the [v0.9.70 release](https://github.com/Clappingfetus/SlopLauncher/releases/tag/v0.9.70), or follow the [build instructions](../README.md#getting-started). The desktop app requires Microsoft Edge WebView2 Runtime.
2. Open **Sources**, or launch the skippable **Setup wizard** from Sources or Settings.
3. Connect the stores you use in the desktop app. Follow each source's in-app instructions. Steam requires your own API key and SteamID64, and itch.io accepts your personal API key. Other sources have their own account authorization flows.
4. Add installation folders as needed. Each source supports more than one folder. In Sources, **Scan installed games** finds local installations and **Sync library** imports owned games for a connected store.
5. In **Settings**, optionally connect IGDB, SteamGridDB, or RetroAchievements using your own provider credentials. For ScreenScraper, open **Setup wizard** from Settings or Sources.
6. Add manual or emulated games with **Add game**. For emulated games, use **Settings → Emulators → Add profile** first and provide your own emulator executable, game files, and RetroArch core where required.

A fresh desktop launch shows the SlopLauncher mark and a progress bar that reaches 50% at three seconds and 100% at six seconds while the library and cached covers load. If the library takes longer, Home shows the loading status. If it cannot open the saved library, select **Retry opening library**.

## Make the library yours

Open **Smart Collections** in the Library to combine rules. When saving a group as a collection, turn on **Keep matching automatically** if you want the membership to update as the library changes. Rating rules support decimal thresholds such as 8.5 and exclude unrated games from numerical matches.

Enable **Hide duplicate games** and select a preferred platform in Settings. The version selector beside Play/Install overrides the default for a game. Favorites and hidden flags apply across matching copies. Hidden Games respects duplicate grouping.

Use the eye on a cover to hide a game, then restore it in **Hidden Games**. Settings also offers **Show hidden games**. Right-click a cover to change artwork, browse files, or request an uninstall through the supported platform flow.

## Metadata and artwork

Your per-game artwork choices take priority. For PC games, SlopLauncher prefers native store covers and can use SteamGridDB to fill gaps. To get metadata and box art for supported emulated games, select **ScreenScraper** in the **Setup wizard**. Enter your ScreenScraper developer ID and password, select **Save provider settings**, and then select **Test ScreenScraper connection**. A personal ScreenScraper login is optional and developer access is required.

You can disable automatic online lookups in Settings. When a game's metadata match needs correction, open **Edit details → Provider matches** and enter the correct ID. For an ambiguous ScreenScraper match, use its game ID and, if needed, the system ID override. Service coverage varies, and your game stays in the library if a match is missing or a provider fails.

## Background updates

**Settings → Automatic library sync** checks connected stores every six hours by default. Choose hourly, every twelve hours, daily, or manual only. Successful sync times and one-hour failure cooldowns survive restarts. In Sources, use **Sync library** on a store card or **Sync connected sources** to refresh the stores ready to sync.

**Automatically fill missing artwork & metadata** has its own schedule. Provider retry times remain saved, and newly added or rematched games are evaluated automatically. The bottom bar shows library syncs, metadata and resource checks, and active artwork downloads. SlopLauncher also checks for Steam installations in the background. To scan installed games manually, use **Refresh installed games** in the toolbar or **Scan installed games** in Sources.

## Large-library artwork

The launcher builds a persistent thumbnail store for library covers in the background. **Cover cache** shows its progress in the bottom bar. Prepared covers are indexed as local paths, so scrolling can reuse them without another provider request. Game details can still load full-resolution artwork.

Initial preparation requires time and disk space, especially when artwork must be downloaded. Visible image requests take priority. Small library thumbnails are kept separately from the original-image cache and survive restarts. The app keeps a limited set of decoded images in memory.

## Accounts and backups

Connections persist across restarts on the same Windows account. Back up `%APPDATA%/com.sloplauncher.desktop` while the app is closed. If you move the library to another PC or Windows account, reconnect your services there. Keep the application data directory private when filing bug reports.

Store clients may need to be installed and signed in for launch/install actions. Games, ROMs, BIOS files, store accounts, and service credentials are not included.
