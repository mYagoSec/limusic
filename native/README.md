# LiMusic fork, native app

This fork keeps the native LiMusic application and its Rust/GPUI engine. It is maintained in
[mYagoSec/limusic](https://github.com/mYagoSec/limusic), separately from the upstream repository.
The visible product name is still provisionally “Limusic”; its profile, configuration, install
identity and URL scheme are being separated so it can run beside the upstream app.

It replaced the Tauri app in 2.0. That one's code is in the history, up to the last `v1.6.0` tag,
and the documents here still say where a screen came from ("the Tauri app", "the web UI").

[PARITY.md](PARITY.md) lists everything that is built and what is still missing. Reports from
Windows and macOS help most: nobody on the project develops there.

- [Try it](#try-it)
- [What to test](#what-to-test)
- [Build it yourself](#build-it-yourself)
- [Contributing](#contributing)
- [Files in this folder](#files-in-this-folder)

## Try it

### Releases

No release has been published yet for this fork. When its first tested build is ready, it will
appear on the [mYagoSec/limusic releases page](https://github.com/mYagoSec/limusic/releases).
Do not install upstream release binaries into this fork. The inherited network updater is
intentionally disabled until this fork has its own signed manifest, public key and release channel;
for now, new versions must be downloaded and installed manually.

| System | What to do |
|---|---|
| Windows 10 or 11 (x64) | The fork will use its own per-user setup and Start menu entry. Install manually from a fork release when one is published; the upstream app is left installed and untouched. |
| macOS 15 or later (Apple Silicon) | The fork bundle is `Limusic-mYagoSec.app`. Install manually from a fork release when one is published. It is not signed with an Apple certificate, so the first start needs `xattr -dr com.apple.quarantine "/Applications/Limusic-mYagoSec.app"`. |
| Linux (x86_64, glibc 2.39 or newer) | The AppImage needs libmpv 2 and WebKitGTK 4.1 (for the sign-in window); without libmpv it explains which package to install. The fork's `.deb` and `.rpm` use a separate package name and can be installed beside the upstream app. Updates are manual for now. |

### Test builds

Every push to `dev` builds the same installers for Linux, Windows and macOS. Open
[Actions, "Native app"](https://github.com/mYagoSec/limusic/actions/workflows/native.yml), or
["Native app (macOS)"](https://github.com/mYagoSec/limusic/actions/workflows/native-macos.yml) for
a Mac, pick the newest green run, and download your system's file under Artifacts (you need to be
signed in to GitHub): `limusic-native-windows-setup`, `limusic-native-macos` (the .dmg),
`limusic-native-linux` (the AppImage), `limusic-native-linux-deb` or `limusic-native-linux-rpm`. Pull
requests get their own builds the same way.

These are test builds of changes before a release. An Actions artifact comes as a zip around the
file: unzip it first, then install it (the AppImage needs `chmod +x` again because the zip drops
it). Automatic updates are disabled in the fork, so install newer artifacts manually. GitHub
Actions has not yet produced a validated fork build; do not treat an artifact as ready until its
checks have passed.

### Before you run it

- **The fork has its own profile and configuration.** The upstream LiMusic app can remain installed
  and open; the two applications do not share accounts, library, history or settings.
- Importing supported old Tauri preferences and personal UI data (saved items, pins, shortcuts and
  recent searches) is disabled by default. To opt in for the first launch only, set
  `LIMUSIC_FORK_IMPORT_UPSTREAM_SETTINGS=1`. The old profile is read-only; credentials and accounts
  are not copied. Windows WebView2 profile import is not supported by the inherited reader.
- Only one instance of this fork is intended to run at a time. A separate upstream LiMusic process
  uses a different single-instance identity.
- The fork does **not** import the upstream profile automatically. Its one-time, non-destructive
  import of supported settings, saved library items, pins, shortcuts and recent searches is opt-in:
  set `LIMUSIC_FORK_IMPORT_UPSTREAM_SETTINGS=1` for the first launch only. This reads the old
  Tauri WebView preferences on Linux/macOS; it does not copy accounts, credentials or the database.
- **For a throwaway Linux test profile**, set a separate data root:
  `XDG_DATA_HOME=$HOME/limusic-myagosec-test LIMUSIC_MULTI=1 ./limusic-native`. This is useful
  for testing without touching the fork's normal profile.

## What to test

The most useful reports right now are from Windows and macOS. Even "it doesn't open" helps.

1. Does it start? How long until the window shows?
2. Sign in with Google from the account menu at the top right. Does the window open, and do you
   end up signed in?
3. Play a song from Home and from Search. Skip, seek, change the volume.
4. Play a music video (the Song/Video switch on the player view).
5. Media keys and your system's now-playing controls.
6. The window: drag, resize, maximize, minimize, close; on a high-DPI screen, is the text sharp?
7. Anything that looks broken. [PARITY.md](PARITY.md) says what is
   not built yet, so check there before reporting something as missing.

**Where to report:** [the fork's GitHub Issues](https://github.com/mYagoSec/limusic/issues). Say your system, the
version from Settings, About (a test build ends in its commit, such as `+22c54427`), your graphics
card, what you did and what happened. Attach the log if something failed:
`limusic-native.log` in

- Windows: `%APPDATA%\com.myagosec.limusic\`
- macOS: `~/Library/Application Support/com.myagosec.limusic/`
- Linux: `~/.local/share/com.myagosec.limusic/`

The log can contain your account name and what you played, so read it before posting it.

## Build it yourself

You need Rust (stable, through [rustup](https://rustup.rs)) and git. The first build takes a while
(about 30 minutes and 7 GB): V8 and GPUI are big.

```bash
git clone https://github.com/mYagoSec/limusic.git
cd limusic
git switch dev
```

Build the sign-in helper from the repo root, then run the app from `native/`. Both land in the same
`target/` folder, which is where the app looks for the helper:

```bash
cargo build -p limusic-login
cd native && cargo run
```

`cargo run` builds the app's own code with light optimisation and every dependency fully optimised
(GPUI unoptimised is too slow to judge). For timings and resource numbers, use
`cargo build --release -p limusic-login` and `cargo run --release` instead.

### Linux

Arch and derivatives:

```bash
sudo pacman -S --needed rustup base-devel mpv webkit2gtk-4.1 libxkbcommon wayland fontconfig freetype2 openssl
```

Ubuntu 24.04, Debian 13 and derivatives:

```bash
sudo apt install build-essential libmpv-dev libwebkit2gtk-4.1-dev libgtk-3-dev libxkbcommon-dev \
  libxkbcommon-x11-dev libwayland-dev libfontconfig-dev libfreetype-dev libssl-dev libdbus-1-dev
```

Fedora (`mpv-devel` comes from RPM Fusion):

```bash
sudo dnf install gcc mpv-devel webkit2gtk4.1-devel libxkbcommon-devel libxkbcommon-x11-devel \
  wayland-devel fontconfig-devel freetype-devel openssl-devel dbus-devel
```

The Vulkan driver for your GPU must be installed (Mesa's on Intel and AMD).

### Windows

1. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
   with "Desktop development with C++", and Rust with the MSVC toolchain (rustup's default there).
2. From the repo root in PowerShell, fetch libmpv and make its import library (it downloads the
   pinned build the releases use and checks its hash):

   ```powershell
   powershell -ExecutionPolicy Bypass -File native\libmpv-windows.ps1
   $env:RUSTFLAGS = "-L native=$PWD\.libmpv"
   ```

3. Build, put `libmpv-2.dll` next to the app, run:

   ```powershell
   cargo build -p limusic-login
   Copy-Item .libmpv\libmpv-2.dll target\debug\
   cd native
   cargo run
   ```

Set `RUSTFLAGS` again in every new terminal: without it the link fails, and a different value
rebuilds everything.

### macOS (Apple Silicon)

1. Install Xcode (the full app, for the Metal shader compiler) and [Homebrew](https://brew.sh).
2. `brew install mpv`
3. Build and run:

   ```bash
   export LIBRARY_PATH="$(brew --prefix)/lib"
   cargo build -p limusic-login
   cd native && cargo run
   ```

### Useful switches

| Variable | What it does |
|---|---|
| `LIMUSIC_MULTI=1` | Lets it start while another Limusic is running (pair it with its own `XDG_DATA_HOME` on Linux) |
| `LIMUSIC_FRAME_PROBE=1` | Logs what each frame costs to build, lay out and paint (D6) |
| `LIMUSIC_PROXY=socks5://host:port` | Sends every request through a proxy for one run |
| `RUST_LOG=...` | The log filter (the default is `info,limusic_native=debug,limusic_core=debug`) |

## Contributing

1. **Pick one unchecked item** in [PARITY.md](PARITY.md) and open an issue or draft pull request
   in this fork before taking it, so work is coordinated. A bug needs its issue
   first (see [CONTRIBUTING.md](../CONTRIBUTING.md)).
2. **Branch from `dev`** and open your pull request against it, not `master`. One item per pull
   request. If yours builds on another open pull request, say "depends on #N" in the description.
3. **Read [SCREENS.md](SCREENS.md) before drawing anything.** It lists the helpers that already
   draw things, and the rules every screen follows. Most of the time a new screen costs is spent
   rediscovering what that file says.
4. **In the pull request:** which item it is, what you checked and on which system, a cropped
   screenshot for anything visual, and tick the item in PARITY.md.

Rules that hold for every change:

- Engine logic lives in `crates/core`, never in the window (D1, D2).
- No hardcoded colours, strings or icons (D7). Colours come from the theme, text goes through
  `t("key")` with the English string added to `locales/en.json` (only that file; the
  other languages come from Weblate), icons are HugeIcons exported with `native/icons.mjs`.
- GPUI and GPUI Kit are pinned exactly (D4); both are vendored with a few patches marked
  `LIMUSIC` (D37, D103). Don't bump either one as part of another change. Their online docs describe
  newer versions, so check every API in the pinned source first.
- Go easy on YouTube while testing: a handful of plays, no scripts looping over many videos. If
  YouTube answers "Sign in to confirm you're not a bot", stop; that flag sits on your IP.
- `cargo fmt` and `cargo test`, run inside `native/`, pass before you push. CI runs both, plus
  the three builds.
- Pull requests that bundle several unrelated changes, or that were generated and never run, are
  closed. Using an AI tool is fine; [AGENTS.md](AGENTS.md) is written for it.

New feature ideas go to [this fork's Discussions](https://github.com/mYagoSec/limusic/discussions).

## Files in this folder

| File | What it is |
|---|---|
| [PARITY.md](PARITY.md) | What is built and what is left, area by area |
| [SCREENS.md](SCREENS.md) | How to build a screen: the helpers, the rules, lessons learned |
| [DECISIONS.md](DECISIONS.md) | Every design and architecture decision, numbered (the "D" references everywhere) |
| [AGENTS.md](AGENTS.md) | The same rules, written for AI coding tools (Claude Code reads it through `CLAUDE.md`) |
| `src/` | The app. `ui/` holds the screens, `theme.rs` reads the themes from `theme.css` |
| `vendor/gpui-component` | GPUI Kit 0.9.1 with the tab patches (D37) |
| `vendor/gpui-fast` | GPUI 0.1.15 with the zoom (D103) and glyphs the GPU moves (D151) |
| `vendor/cosmic-text` | GPUI's text library on Linux with the font list kept on disk (D149) |
| `assets/` | Fonts (OFL, licences beside them), HugeIcons exported to SVG (MIT, `LICENSE-HugeIcons.md`), and the translation services' logos (`logos/` and `icons/*Logo.svg`, from Simple Icons, CC0, and Wikimedia Commons, public domain; the marks belong to their makers) |
| `fonts.py`, `icons.mjs` | Regenerate the fonts and icons from their npm packages (`package.json`, needs Node and pnpm) |
| `libmpv-windows.ps1` | Fetches libmpv for a Windows build |
| `packaging/` | The installers (D87): the AppImage and .deb/.rpm scripts (D129), the Windows setup (NSIS) and the macOS bundle scripts, run by `native.yml` and `native-macos.yml` |
| `build.rs` | Puts the icon into the Windows exe |
