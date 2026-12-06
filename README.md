# Corex Suite

**A lightweight native Windows launcher that finds, installs, launches and manages the Corex Institut apps in one place.**

Written in pure Rust on the Win32 API (`windows-sys` crate): a single `.exe`, no DLL, no runtime, no browser engine.
The catalog comes from [corexinstitut.netlify.app](https://corexinstitut.netlify.app).

## Features

- Borderless window with rounded corners, a custom title bar and a built-in search box
- Apps grouped into sections: Pinned, Tools, Games, AI. The description sits next to each card
- Each card shows the version, a GitHub link, the icon, the name, the platform, and Install / Launch, Pin and "..." buttons
- **Built-in installation** (no browser needed):
  - installer `.exe`: downloaded to `%TEMP%\CorexSuite` and launched, the user finishes the setup
  - `.zip` / portable `.exe`: downloaded, extracted to `%LOCALAPPDATA%\Programs\<App>` and added to the Start menu (searchable from Windows)
  - browser extensions (Ultra Booster): opens the download page, the user installs it themselves
- Custom popups in the app's own style (the "..." menu and every dialog): confirmation before every installation or uninstall, app info, and a **LICENSE** button at the bottom of the page that opens the license text
- **Detects apps that are already installed**, on any PC: Windows' installed apps list, Start menu, Desktop, Program Files, AppData, Downloads. The button then shows **LAUNCH**. If an app is not found, use "Set location..." in its "..." menu
- Search, pin (saved), uninstall, copy download link, zoom (Ctrl + mouse wheel or Ctrl +/-/0)
- Shortcuts in the search box: Ctrl+Backspace or Ctrl+Delete clears it, Ctrl+A selects all, Ctrl+F focuses it

## Requirements

Windows 10 or 11 (64-bit) and an internet connection to download apps. PowerShell (included in Windows) is used to unzip archives and create Start menu shortcuts.

Nothing is tied to a specific PC or user: all paths come from the current user's environment and registry.
Settings are stored in `%APPDATA%\CorexSuite` (pins, zoom, manual app locations).

## App icons

The card icons are embedded in the exe from `assets/icons/*.bgra` (128x128 premultiplied BGRA images made from the apps' `.ico` files). **Commit the whole `assets` folder**, the build needs it. An app without an icon file gets a colored tile with its initial.

## Build

```powershell
cargo build --release
```

The exe is in `target\release\corex-suite.exe`. The icon (`assets/icon.ico`, or `icon.ico` at the root) is embedded by `build.rs`.

## GitHub Actions

`.github/workflows/build.yml` builds on every push and uploads the exe as an artifact.
To publish a release with the exe attached:

```bash
git tag v1.0.0
git push origin v1.0.0
```

## Add an app

Add an `app(...)` line to the `APPS` array in `src/main.rs`, with its kind (`Kind::Setup`, `Zip`, `Exe`, `Store`, `Web`) and its category (0 Tools, 1 Games, 2 AI), then increase the array size.

## License

MIT
