# Credits

GlassDock uses the help of these open-source projects and data services. Thank you to everyone who made them.

## Open-source code

| Project | What it is | Author | License |
|---|---|---|---|
| [NotDynamicIsland](https://github.com/Sarashinaa/NotDynamicIsland) | The base code that GlassDock started from | Ananta Galih Mahardika | MIT (see [`app/LICENSE`](app/LICENSE)) |
| [Rust](https://github.com/rust-lang/rust) | The programming language GlassDock is written in | The Rust team | MIT / Apache-2.0 |
| [windows-rs](https://github.com/microsoft/windows-rs) | Windows API bindings (`windows`, `windows-core`) | Microsoft | MIT / Apache-2.0 |
| [fontdue](https://github.com/mooman219/fontdue) | Font rasterization | mooman219 | MIT |
| [winres](https://github.com/mxre/winres) | Windows resource compiler for the build script | mxre and contributors | MIT |

## Online data and services

These are used only by the features that need them. See the [Privacy page](https://rohansugate.github.io/glassdock/privacy.html) for what each one receives.

- [Open-Meteo](https://open-meteo.com) — weather forecast and city lookup
- [LRCLIB](https://lrclib.net) — synced lyrics
- [TVMaze](https://www.tvmaze.com) and [Wikipedia](https://www.wikipedia.org) — show artwork
- [ip-api.com](https://ip-api.com), [ipwho.is](https://ipwho.is), and [BigDataCloud](https://www.bigdatacloud.com) — rough location when Windows location is off
- [Groq](https://groq.com) — optional AI assistant (needs your own API key)
- [GitHub](https://github.com) — release downloads and update check

## Tools

- [Python Pillow](https://python-pillow.org) — used by `tools/make_icon.py` to make the app icon
