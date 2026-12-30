# LiMusic fork, native app

This fork keeps the native LiMusic application and its Rust/GPUI engine. It is maintained in
[mYagoSec/limusic](https://github.com/mYagoSec/limusic), separately from the upstream repository.
The visible product name is still provisionally “Limusic”; its profile, configuration, install
identity and URL scheme are being separated so it can run beside the upstream app.

It replaced the Tauri app in 2.0. That one's code is in the history, up to the last `v1.6.0` tag,
and the documents here still say where a screen came from ("the Tauri app", "the web UI").

Windows 10/11 x64 is the only supported target for this fork.

- [Try it](#try-it)
- [What to test](#what-to-test)
- [Build it yourself](#build-it-yourself)
- [Contributing](#contributing)
- [Files in this folder](#files-in-this-folder)

## Try it

### Releases

The fork targets **Windows 10/11 x64 only**. Its only distributable is the NSIS installer
`limusic-native-setup.exe`. No macOS/Linux installers or portable ZIP packages are part of this
project's release scope. Automatic updates stay disabled until the fork has its own signed
manifest, public key and release channel.

No validated Windows Setup release has been published yet.

### Test builds

Every update to this pull request builds and tests the Windows x64 native application, then
creates the NSIS Setup executable. The workflow is
[Windows app (Setup)](https://github.com/mYagoSec/limusic/actions/workflows/native.yml). Treat the
Setup as a test build until the Windows install, startup, playback and uninstall checks have passed.
The GitHub Actions artifact is only transport; the installer itself is the standalone
`limusic-native-setup.exe`.

### Before you run it

- **The fork has its own profile and configuration.** The upstream LiMusic app can remain installed
  and open; the two applications do not share accounts, library, history or settings.
- **The upstream profile is never imported automatically.** The inherited Windows build does not
  support reading the old Tauri WebView2 profile, so the fork starts with its own clean profile.
  No upstream accounts, credentials or SQLite database are copied.
- Only one instance of this fork is intended to run at a time. A separate upstream LiMusic process
  uses a different single-instance identity.

## What to test

Reports from Windows 10/11 x64 are the only platform reports needed for this fork. Even "it doesn't open" helps.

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

The log can contain your account name and what you played, so read it before posting it.


### Test the new LoopPlayer (hardware validation)

The Windows Setup also installs an internal diagnostic pair: limusic-loop-test.exe and
Test-LoopPlayer.ps1. These are test tools, not another playback screen or a product feature.
They exercise the new silent MPV instance and shared frame renderer with a local video, entirely
off-screen.

After installing the Setup, run this in PowerShell:

    Set-ExecutionPolicy -Scope Process Bypass -Force
    & "$env:LOCALAPPDATA\Programs\Limusic mYagoSec\Test-LoopPlayer.ps1"

Choose a local MP4/MKV/MOV/WEBM file in the picker. The script runs the four combinations of
OpenGL/software rendering and automatic/software decoding for 60 seconds each. It reports
delivered FPS, the largest interval between frames, CPU and RAM, and saves a report on the Desktop.
It does not open a video window and does not change the app's library, settings or music playback.
For GPU utilization and dedicated GPU memory, open Task Manager > Performance > GPU while the
tests run. The regular Limusic app can remain open; playing music there lets you observe total
system smoothness, although the diagnostic itself runs in a separate process.

If OpenGL is unsupported or one mode fails, the other modes still run; the report records each
result separately. Send the resulting Limusic-LoopPlayer-*.txt file back for analysis. Do not
run the one-hour mode yet: the first gate is the four 60-second comparisons.

## Build it yourself

The supported target is Windows 10/11 x64. You need Rust (stable, MSVC) and Visual Studio Build
Tools with **Desktop development with C++**.

From the repository root in PowerShell, fetch libmpv and set its import-library path:

```powershell
powershell -ExecutionPolicy Bypass -File native\libmpv-windows.ps1
$env:RUSTFLAGS = "-L native=$PWD\.libmpv"
```

Build and run:

```powershell
cargo build -p limusic-login
Copy-Item .libmpv\libmpv-2.dll target\debug\
cd native
cargo run
```

Set `RUSTFLAGS` again in every new terminal: without it the link fails, and a different value
rebuilds everything.

### Useful switches

| Variable | What it does |
|---|---|
| `LIMUSIC_MULTI=1` | Lets it start while another Limusic is running; the fork still uses its own profile |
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
  the Windows x64 Setup build.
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
| `assets/` | Fonts (OFL, licences beside them), HugeIcons exported to SVG (MIT, `LICENSE-HugeIcons.md`), and the translation services' logos (`logos/` and `icons/*Logo.svg`, from Simple Icons, CC0, and Wikimedia Commons, public domain; the marks belong to their makers) |
| `fonts.py`, `icons.mjs` | Regenerate the fonts and icons from their npm packages (`package.json`, needs Node and pnpm) |
| `libmpv-windows.ps1` | Fetches libmpv for a Windows build |
| `packaging/` | The installers (D87): the Windows NSIS Setup installer, built by `native.yml` |
| `build.rs` | Puts the icon into the Windows exe |
