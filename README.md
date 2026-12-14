# fastPass

**Know what to change, why it matters, and how to undo it.**

fastPass is a native Rust desktop field guide for Windows and Mac users. Browse nine offline walkthroughs for malware checks, memory pressure, storage cleanup, and FPS tuning in Overwatch, League of Legends, and VALORANT. Each guide pairs plain-language steps with a playable, original menu-route illustration.

## Run from source

Install [stable Rust](https://rustup.rs/). From this repository:

```sh
cargo run --locked --release
```

Windows builds produce `target/release/fastpass.exe`. macOS builds produce `target/release/fastpass`; an `.exe` is not a macOS application. This preview is not a signed installer. Linux/X11 is useful for development and interface QA, but the guides are for Windows and macOS.

## What it does (and doesn't do)

- Filter by platform or topic, search by keywords, and play each step's illustrated route.
- Understand the reason behind each step and keep track of completed guides during a session.
- Learn how to use built-in tools. fastPass does not scan your computer, alter settings, uninstall apps, edit game files, or guarantee FPS gains. It collects no telemetry.
- Game menus may move between patches. Routes are original diagrams, not captures of your device or game. The publisher links are reference material, not a claim of live client validation.

See [ROADMAP.md](ROADMAP.md) for the build and release plan, and [LICENSE](LICENSE) for the license. fastPass is not affiliated with Apple, Microsoft, Blizzard, or Riot Games.
