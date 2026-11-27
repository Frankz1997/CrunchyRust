# CrunchyRust

**An unofficial, minimal desktop wrapper for Crunchyroll, built with Rust and Tauri.**

CrunchyRust opens the Crunchyroll website in a frameless desktop window without browser interface elements, for a cleaner, more native-feeling desktop experience. Crunchyroll and its content remain provided by the official website.

> This is an independent, unofficial project. It is not affiliated with, endorsed by, or sponsored by Crunchyroll.

## Screenshots

### Home screen

A clean, frameless view of the Crunchyroll home page.

![CrunchyRust displaying the Crunchyroll home screen](Screenshots/image.png)

### Video player

The player expands to the app window without additional app interface covering the episode.

![CrunchyRust displaying the Crunchyroll video player](Screenshots/image2.png)

CrunchyRust does not include screenshot or recording features. Protected video may not appear in captures made with external tools; any episode imagery shown here is illustrative.

## Window controls

Drag the top area of the window to move it. Double-click the same area to maximize the window or restore its previous size.

![Dragging the window and double-clicking to maximize or restore it](Screenshots/DragWin.gif)

To minimize the window, press <kbd>Win</kbd> + <kbd>↓</kbd>. If the window is maximized, the first press restores it; press the shortcut again to minimize it.

## Navigation

The app adds back and forward navigation buttons and a close button to Crunchyroll. The examples below show the home page first, followed by the episode player.

### Home page

The home page shows the added navigation controls in the Crunchyroll top bar.

![Navigation controls on the Crunchyroll home page](Screenshots/UiGif.gif)

### Player top bar

On the episode page, the top bar appears when the pointer approaches the top edge and hides when the pointer moves away. The navigation and close buttons remain available there as well.

![Top bar hover animation and navigation controls on the player page](Screenshots/PlayerUI.gif)

Any episode imagery visible in this GIF is illustrative; it does not capture Crunchyroll's protected video stream.

## Requirements

- Rust and Cargo.
- Microsoft Edge WebView2 Runtime (usually already installed on Windows).
- An internet connection and a Crunchyroll account for account-restricted content.

## Run locally

From the project root:

```powershell
cargo run
```

## Build a Windows installer

Install the Tauri CLI if it is not already available:

```powershell
cargo install tauri-cli --version "^2"
```

Then build the app:

```powershell
cargo tauri build
```

## Project structure

- `src/main.rs`: native window setup, navigation recovery, and saved language preference.
- `src/frontend.rs`: embeds frontend assets and assembles the injected scripts in dependency order.
- `frontend/scripts/`: JavaScript grouped by feature: header measurements, loading overlay, player, window controls, language, and offline page.
- `frontend/styles/`: CSS for the corresponding features and local pages.
- `frontend/index.html` and `frontend/offline.html`: local startup and recovery pages.

Injected scripts receive their CSS through a scoped `stylesheet` variable supplied by `src/frontend.rs`. The assets are embedded at compile time; no JavaScript framework, Node build step, or external asset files are needed to run the executable. Rebuild after editing an embedded script or stylesheet.

## Development checks

```powershell
cargo check
```

Crunchyroll, its trademarks, and its content belong to their respective owners. This project only provides a desktop window for the Crunchyroll website.
