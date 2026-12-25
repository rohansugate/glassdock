# GlassDock

A Mac-style dock and dynamic notch for Windows 10 and 11, written in pure native Rust.

Website: [rohansugate.github.io/glassdock](https://rohansugate.github.io/glassdock/)

GlassDock adds a polished dock (bottom, left, or right edge), a dynamic notch and system tray
island, music controls with synced lyrics, widgets, a file shelf, and quick tools to the Windows
desktop. It runs locally, needs no account, and has no telemetry.

## Features (v0.3.0)

- **Dock styles:** Black, Liquid Glass, Midnight Glass, Porcelain White, iOS Glass, Ember, Ocean, No Background
- **Dock positions:** Bottom, Left, or Right edge with hover magnification, drag-to-reorder apps, running dots
- **Profiles:** Standard, Creator, Gaming HUD, Developer & Focus, Minimal Zen (one-click dock setups)
- **Only Apps pill:** collapse the dock into a single floating Apps button (click it to open Start)
- **Taskbar control:** hide the Windows taskbar while the dock is shown, or turn it off in the menu
- **Dock right-click menu:** style, position, profile, widgets, taskbar, magnification, auto-hide, screenshots, tray, Only Apps, re-import pins, hide dock, quit
- **Dock widgets (Wave 1):** Clock, Battery, Storage, Network, Net Speed, Performance, Volume, Input Language, Weather, Week Strip, World Time, Focus Timer. Turn them on for the left or right strip in the menu. Each widget shows a tooltip on hover, and a click opens a small info card.
- **Dynamic notch:** top notch or floating pill, expand on hover, dark and light glass, per-monitor DPI
- **System tray island:** hidden icons, network, volume, battery, clock, notifications
- **Music:** any app shown in the Windows volume flyout, synced lyrics (LRCLIB), seeking, romanization
- **Shelf:** drag files, images and text onto the notch, drag them out again
- **Weather:** pinned city, Windows location, HTTPS weather providers
- **Productivity:** to-do list, calendar, Pomodoro timer, stopwatch
- **Quick tools:** screen snip, color picker, mic mute, AI assistant (optional Groq key)
- **Hardware overlays:** volume HUD, brightness HUD, battery ring, mic and camera indicators

## How to download and use GlassDock (Windows, no coding needed)

You do not need a terminal, Git, or any coding tools. Just download one file and double-click it.

### 1. Download the app

1. Open the [Releases page](https://github.com/rohansugate/glassdock/releases).
2. Find the newest release at the top (for now: **GlassDock v0.3.0**).
3. Under **Assets**, click `GlassDock-v0.3.0.exe`.
4. If your browser asks, click **Save**. The file goes to your **Downloads** folder.

### 2. Start the app

1. Open **File Explorer** and go to **Downloads**.
2. Double-click `GlassDock-v0.3.0.exe`.
3. Windows may show a blue box that says **"Windows protected your PC"**. This happens with new apps from small developers. Click **More info**, then click **Run anyway**.

That is all. There is no installer. The dock appears at the bottom of your screen, and the notch appears at the top.

### 3. Basic use

- **Open an app:** click its icon in the dock. On first run, GlassDock copies the apps pinned to your Windows taskbar.
- **Add an app:** drag a shortcut from the desktop, Start menu, or taskbar onto the dock.
- **Move an icon:** drag it to a new spot in the dock.
- **Remove an icon:** right-click it and click **Unpin from Dock**.
- **Change the dock:** right-click an empty spot on the dock. The menu has **Dock Style**, **Dock Position** (Bottom, Left, Right), **Profile**, **Widgets Left**, **Widgets Right**, **Hide Windows Taskbar**, **Hover Magnification**, **Smart Auto-Hide**, **Only Apps Pill**, and **Re-import Taskbar Pins**.
- **Use a widget:** hover over it to see a tooltip. Click it to open a small info card. Click it again to close the card.
- **Notch menu:** right-click the black notch at the top of your screen. Here you can turn on **Run on Startup** and find **Exit GlassDock**.
- **Music, shelf, weather, calendar, timer, screen snip:** click or hover the notch at the top of the screen.

### 4. Close or remove the app

- **To quit:** right-click the notch at the top of the screen, then click **Exit GlassDock**.
- **To remove:** delete `GlassDock-v0.3.0.exe`. Nothing else is installed.
- **To delete your saved settings:** press **Windows key + R**, type `%appdata%`, press **Enter**, and delete the `GlassDock` folder. Do the same with `%localappdata%`. Your saved screenshots are in `Pictures\GlassDock`.

### If something looks wrong

- **My taskbar icons are missing from the dock:** right-click the dock and click **Re-import Taskbar Pins**.
- **My Windows taskbar is gone:** right-click the dock and turn off **Hide Windows Taskbar**, or click **Exit GlassDock**.
- **The dock is in the wrong place:** right-click the dock and use **Dock Position** to pick Bottom, Left, or Right.
- **The dock is hidden:** right-click the notch at the top of the screen and open **Dock**, then turn on **Show Dock**.

> GlassDock is new and not code-signed yet, so Windows may warn you the first time. Only download the file from this repository's Releases page.

## Build from source

See [`app/README.md`](app/README.md) for Windows and macOS cross-compile steps.

```powershell
cd app
cargo build --release
```

The exe is at `app\target\release\glassdock.exe`.

## Project layout

- `app/` — Rust source, icons, build script, and crate README
- `site/` — the GlassDock website (features, how to use, privacy)
- `tools/` — helper scripts (icon generator)
- `docs/feature-map.md` — current features and roadmap

## Roadmap

More features (widget flyouts, more widget waves, Launchpad, Finder, and so on) are planned.
See [`docs/feature-map.md`](docs/feature-map.md).

## Data folders

Settings, caches and logs use the `GlassDock` name:

- `%APPDATA%\GlassDock`
- `%LOCALAPPDATA%\GlassDock`
- `%USERPROFILE%\Pictures\GlassDock`

## Credits

GlassDock uses the help of open-source projects and public data services.
See [`CREDITS.md`](CREDITS.md) for the full list.

## License

MIT License. See [`app/LICENSE`](app/LICENSE).
