# GlassDock feature map and roadmap

GlassDock is a Mac-style dock and dynamic notch for Windows, written in native Rust.

## What exists today (v0.3.0)

| Area | Status |
|---|---|
| Native dock | Bottom dock, hover magnification, drag reorder, running dots, launch bounce, icon supersampling |
| Dock app switcher | Hover card for multi-window apps: switch/close windows |
| System tray island | Hidden icons overflow, network/volume/battery, clock, notifications |
| Dynamic notch | Top notch and floating pill, expand on hover, glass dark/light, multi-monitor, DPI scaling |
| Music | Any app in Windows volume flyout, synced lyrics (LRCLIB), scrubbing, seek, romanization |
| Shelf | Drag files/images/text to notch, drag out with native drag-and-drop |
| Weather | Pinned city, Windows location, HTTPS providers |
| Productivity | To-do list, calendar, Pomodoro, stopwatch |
| Quick tools | Screen snip, eyedropper, mic mute, Groq assistant |
| Hardware OSDs | Volume HUD, brightness HUD, battery ring, mic/cam dots |
| Engine | Rust, DirectComposition blur, GPU backdrop, GDI fallback, 60–240 Hz pacing, ~1.1 MB exe |

## Target features and plan

Legend: **done** = already there, **extend** = improve the current feature, **new** = build from scratch.

### A. Dock
- Pinned and running apps, magnification, running dots, launch bounce — **done**
- Dock on bottom, left, or right edge — **done**
- Split command bar: widgets on the left/right of pinned apps — **extend**
- "Only Apps" minimal pill on left/right/bottom — **new**
- Edge auto-hide and reveal in full-screen apps — **extend**
- Hide Windows taskbar while running, restore on exit — **new**
- Dock styles: Black, Liquid Glass, Midnight Glass, Porcelain White, iOS Glass, Ember, Ocean, No Background — **done**
- 5 profiles: Standard, Creator, Gaming HUD, Developer, Zen Minimal — **new**
- Dock right-click menu (style, profile, widgets on/off, taskbar toggle, magnification, auto-hide, collapse, quit) — **new**
- Auto-collapse to apps pill / expand — **new**

### B. Dynamic Notch
- Collapsed pill, hover expand, classic notch vs floating pill — **done**
- Tabs: Music, Sites, Alerts, Clipboard, Widgets, Controls, Apps, Call, Customize — **new** (existing pages: align them)
- Music card: wavy progress bar, album art, lyrics drawer, live synced lyrics — **extend**
- Control center: brightness, volume, Wi-Fi, focus, power modes, night light — **extend**
- Screenshot / snip / screen record, OCR text, color picker — **extend** (snip and eyedropper exist; add OCR and record)
- Clipboard history (text, links, colors, code, images) with 1-click copy — **new**
- File shelf with filters (All/Files/Images/Text), Spacebar preview, drag out — **extend**
- Wi-Fi QR "Send to Phone" — **new**
- Mic and call mute, call timer, camera toggle — **extend** (mic mute exists)
- Focus timer, pixel color picker, notes, calculator, voice memo — **extend**
- Prayer times and sun arc (offline) — **new**
- Today glance: calendar and tasks — **done** (calendar + todo exist)
- Dynamic notifications pills (orders, messages, prayer alerts) — **extend**
- Companion eyes / characters — **new**
- Notch themes: Prism, Obsidian, Aurora, Cyber, plus Clear Glass and Bento Hub — **new**
- Top menu bar: auto-collapse notch, modes, tray, sound, Wi-Fi, battery, Control Center — **new**

### C. Apps Launchpad (Windows key)
- Fullscreen blurred app grid, instant search — **new**
- Category tabs: Pinned, Browsers, Dev & AI, Social, Media, Tools, Library — **new**
- Pinned favorites, quick power menu, Downloads/Settings shortcuts, uninstaller — **new**
- Left/right desktop companion widgets inside Launchpad (clock, calendar, media, system) — **new**

### D. Widgets (60+)
- System: battery, clock, storage, network, net speed, performance, volume, input language, weather, week strip, world time
- Time/progress: day progress, month progress, focus, stopwatch, todo
- Finance/social/AI: analytics, crypto, currency, stocks, shopify, codex usage, social (YouTube, X, GitHub, Instagram, TikTok, Discord)
- Media/apps: music, app group, tray (Spotify, Discord, Telegram, WhatsApp, Steam, VS Code, Cursor, Claude, ChatGPT, Notion, Brave, OBS, Blender, Premiere, Photoshop, etc.)

Plan: build a **widget framework** first (define widget, placement left/right, size, flyout, settings, update timer), then add widgets in waves:
1. System + time widgets (12)
2. Finance + social + AI widgets (8)
3. App shortcuts + media widgets (8)
4. Remaining "studio" widgets and 11 clock faces

- Widgets manager: enable/disable, reorder, left/right/split placement, drag to dock — **new**
- Click widget opens its flyout and edits settings — **new**

### E. Flyouts and panels
- Currency converter (USD, EUR, GBP, MAD, SAR, AED, 30+) — **new**
- 7-day weather flyout — **extend**
- Calendar and agenda flyout — **extend**
- Wi-Fi bento control panel — **new**
- Control center — **extend**
- Notifications — **new**
- Stocks, crypto, Shopify, analytics, Codex CLI, SSD, day progress — **new** (tied to widgets)

### F. Settings, themes, personalization
- 19 Liquid Glass / Sakura styles, dark and light — **extend**
- Glass transparency slider, borders, icon size, magnification size — **extend**
- Dock positions, multi-monitor, auto-hide — **extend**
- 4 offline 4K wallpapers + MP4 live wallpapers gallery — **new**
- Desktop Vault / clean desktop toggle — **new**
- Settings studio: appearance, widgets, controls, behavior, shortcuts — **extend**

### G. Desktop Suite
- Finder (dark/light, icon and list views, color tags, split panes) — **new**
- Quick Look (Spacebar preview for images, video, audio, code, PDF; arrow keys move) — **new**
- Spotlight search (apps and files, keyboard summon) — **new**
- Shelf (stage files mid-flight) — **done** (extend)
- Uninstaller (app removal) — **new**

### H. Other
- Gaming HUD mode: CPU/RAM rings, network speed, input language, clock — **new**
- Show/hide in screenshots and recordings (capture-safe glass) — **extend**
- Auto-update / version info — **new** (simple update check)
- Presets (Creator, Developer, Founder, Gaming, Minimal Zen) — **new**
- Everything local; no accounts, no cloud.

### I. Website (separate)
- Landing page with all sections, live demos (widget catalog, notch tabs, calendar), showcase sliders, video players
- Sub-pages: how-to-use, privacy, terms, and support pages
- Own branding; no copied images, videos, logos or text
- No payment, license key, or affiliate system

## Out of scope
- Any paid license key check, payments, store listing, or affiliate system
- Everything stays local: no accounts, no cloud

## Build path
- App: Rust cross-compile on macOS to `x86_64-pc-windows-gnu` (`app/.cargo/config.toml`)
- Check: `cargo build --release --target x86_64-pc-windows-gnu`, then `cargo test` on the existing tests
- Test builds on Windows 10/11

## Milestones
1. **M1 – First exe**: DONE — GlassDock v0.1.0
2. **M2 – Dock core**: DONE (build passes, needs Windows test) — 8 dock styles, Bottom/Left/Right positions, right-click menu, Only Apps pill, taskbar hide toggle, 5 profiles
3. **M3 – Widgets**: Step 1 DONE (build passes, needs Windows test) — widget framework (left/right strips, 1s refresh, tooltips, click info card, Widgets Left/Right menu) + Wave 1 system and time widgets (Battery, Clock, Storage, Network, Net Speed, Performance, Volume, Input Language, Weather, Week Strip, World Time, Focus Timer). Next: M3 step 2 — full flyout panels (currency, 7-day weather, calendar, control center) and finance/social/app widget waves
4. **M4 – Notch 2.0 tools**: clipboard, OCR, record, QR, calculator, notes, prayer times, notifications
5. **M5 – Launchpad, Finder, Quick Look, Spotlight, 4K gallery**
6. **M6 – Website**
