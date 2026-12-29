<div align="center">

<img src="./assets/docs/limusic-github-image.png" alt="Limusic Banner" width="100%">

# Limusic

**A native desktop YouTube Music client. Rust and GPUI, ad-free, no Electron.**

<p align="center">
  <a href="https://github.com/mYagoSec/limusic/releases"><img alt="Fork releases" src="https://img.shields.io/github/downloads/mYagoSec/limusic/total?style=for-the-badge&label=FORK%20DOWNLOADS&color=a4c400"></a>
  <a href="https://github.com/mYagoSec/limusic/releases"><img alt="Fork release" src="https://img.shields.io/github/v/release/mYagoSec/limusic?display_name=release&style=for-the-badge&color=a10935"></a>
  <img alt="License" src="https://img.shields.io/github/license/mYagoSec/limusic?style=for-the-badge&color=1881cc">
  <a href="https://github.com/mYagoSec/limusic/discussions"><img alt="GitHub Discussions" src="https://img.shields.io/badge/DISCUSSIONS-GitHub-181717?style=for-the-badge&logo=github&logoColor=white"></a>
  <a href="https://github.com/mYagoSec/limusic/issues"><img alt="Issues" src="https://img.shields.io/github/issues/mYagoSec/limusic?style=for-the-badge&label=ISSUES"></a>
  <br>
  <img alt="Linux" src="https://img.shields.io/badge/Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black">
  <img alt="Windows" src="https://img.shields.io/badge/Windows-0078D6?style=for-the-badge&logoColor=white">
  <img alt="macOS" src="https://img.shields.io/badge/macOS-000000?style=for-the-badge&logo=apple&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white">
</p>

> **Independent fork:** this repository is a community fork of
> [SimoHypers/LiMusic](https://github.com/SimoHypers/limusic). It keeps the upstream project's
> Rust/GPUI/libmpv foundation, but its code, releases, issue tracker, install identity and user
> profile are maintained separately here. It is not an official upstream release or endorsement.
> The fork is experimental and has not published a validated installer yet.

**Limusic** talks directly to YouTube's internal API and plays audio through libmpv: no bundled
browser runtime, no ads in the audio. It started as a desktop rebuild of the playback engine behind
[Metrolist](https://github.com/mostafaalagamy/Metrolist), an Android YouTube Music client, and grew
from there.

</div>

---

## Community

This fork uses its own [GitHub Discussions](https://github.com/mYagoSec/limusic/discussions) for
ideas and questions, and [GitHub Issues](https://github.com/mYagoSec/limusic/issues) for bug reports.
The upstream project's Discord and donation channels are not channels for this fork.

---

## Features

<table>
<tr>
<td width="50%" valign="top">

**Listening**

- Ad-free, straight from YouTube's API
- Gapless, with loudness normalization
- Radio and automix keep the queue going
- Music videos, live radio and podcasts
- Tempo, pitch and reverb, with presets
- An equalizer, with corrections for 6,000 headphones
- Your own local files too

</td>
<td width="50%" valign="top">

**Lyrics**

- Synced, word by word where the source has it
- Duets, background vocals and translations
- Nine sources, in the order you choose
- [Limusic Lyrics](https://limusic.app/lyrics/): sync a song yourself in the editor
- Karaoke takes the vocals out, on your computer

</td>
</tr>
<tr>
<td valign="top">

**Your library**

- Sign in, with several accounts at once
- Playlists, likes, saved albums and artists, uploads
- Create, edit and reorder playlists
- History in YouTube Music's own day buckets
- Listening stats, counted on your device
- Search that previews as you type

</td>
<td valign="top">

**Together**

- Listen Together rooms with friends
- Link the upstream [Limusic for Android](https://github.com/SimoHypers/limusic-android) companion and move music between devices
- Last.fm and ListenBrainz scrobbling
- Optional Discord Rich Presence (requires a Discord application ID registered for this fork; disabled until configured)

</td>
</tr>
<tr>
<td valign="top">

**On your desktop**

- Mini player and fullscreen theater mode
- Tray icon, optional start on login
- Media keys and now playing on every OS
- `Ctrl+K` to search, `Ctrl+H` for every shortcut
- Separate fork installers; automatic updates remain disabled until the fork has its own signed release channel

</td>
<td valign="top">

**Make it yours**

- Accent palettes, custom colors and fonts
- Adaptive colors from the playing cover
- Material You, from your accent or the playing cover
- Twenty-seven languages, more on [Weblate](https://hosted.weblate.org/projects/limusic/)

</td>
</tr>
</table>

---

## Screenshots

<table>
  <tr>
    <td><img src="website/src/assets/screen-home.webp" alt="The Limusic home page"></td>
    <td><img src="website/src/assets/screen-lyrics.webp" alt="Word-by-word synced lyrics"></td>
  </tr>
  <tr>
    <td><img src="website/src/assets/screen-artist.webp" alt="An artist page with top songs and the latest release"></td>
    <td><img src="website/src/assets/screen-folders.webp" alt="A folder of playlists and artists"></td>
  </tr>
</table>

---

<h2 align="center">Download & Install</h2>

<p align="center">
  <a href="https://github.com/mYagoSec/limusic/releases">
    <img src="https://img.shields.io/badge/GitHub_Releases-100000?style=for-the-badge&logo=github&logoColor=white" height="40">
  </a>
</p>

No fork release has been published yet. The release link above will contain this fork's installers
after the Windows, Linux and macOS packaging has passed CI and has been tested. Automatic updates
are intentionally disabled until the fork has its own signed release channel. **Do not install
upstream binaries as a substitute:** this fork uses a separate app identity, profile and installer.

When builds are available, the intended targets are Windows 10/11 x64, Linux x86_64 (AppImage,
.deb and .rpm) and macOS 15+ Apple Silicon. See [native/README.md](native/README.md) for build
dependencies and test instructions.

**The following packages are for the original upstream LiMusic only, not this fork.** They are
maintained by third parties and must not be used to install or update this fork.

| Platform | Source | Notes |
|---|---|---|
| Linux (Arch) | [AUR](https://aur.archlinux.org/packages/limusic-bin) | `yay -S limusic-bin`, or `yay -S limusic-bin-prerelease` for release candidates. Maintained by [@xiryuudev](https://github.com/xiryuudev), updates through pacman |
| Linux (Fedora COPR) | [COPR](https://copr.fedorainfracloud.org/coprs/oguzkarayemis/limusic/) | `sudo dnf copr enable oguzkarayemis/limusic` then `sudo dnf install limusic`. Maintained by [@oguzkarayemis](https://github.com/oguzkarayemis), updates through dnf |
| Linux (openSUSE Tumbleweed) | [OBS](https://build.opensuse.org/package/show/home:itachi_re/limusic) | `sudo zypper ar -p 100 https://download.opensuse.org/repositories/home:/itachi_re/openSUSE_Tumbleweed/home:itachi_re.repo` then `sudo zypper install limusic`. Maintained by [@itachi-re](https://github.com/itachi-re), updates through zypper. The repo carries the maintainer's other packages too, so `-p 100` keeps it below the distro repos |

---

## Scrobbling & Discord

Last.fm lives in the title bar, next to the window controls, and ListenBrainz connects from
Settings ▸ Scrobbling. Both get the same cleaned-up track (the tab's preview shows what each
play counts as).

- **Last.fm**: click the Last.fm mark, approve Limusic in the browser tab that
  opens, and you're connected for good. Tracks scrobble at the halfway point (or
  four minutes, whichever comes first), which is Last.fm's own rule. Click again
  to see the account or disconnect.
- **ListenBrainz**: open the Scrobbling settings, paste the user token from
  [listenbrainz.org/settings](https://listenbrainz.org/settings/) and connect.
  Plays submit as `playing_now` on start and one `single` listen at the same
  halfway-or-four-minutes point. A new MetaBrainz account has to verify its email first, or
  ListenBrainz turns every listen away (the Scrobbling tab says so).
- **Discord Rich Presence**: upstream builds use their own Discord application. This fork
  deliberately does not reuse that application ID; Rich Presence stays disabled until a
  fork-owned Discord application is registered and `LIMUSIC_FORK_DISCORD_APP_ID` is supplied at build time.

Last.fm needs your own API credentials, and they are not in the repo. Get a key at
[last.fm/api/account/create](https://www.last.fm/api/account/create). Limusic looks for the
pair in three places and takes the first that has both:

1. `LIMUSIC_LASTFM_API_KEY` and `LIMUSIC_LASTFM_API_SECRET` in the environment.
2. A `lastfm.keys` file in the app's config directory, holding the same two names, one per
   line. That is `~/.config/com.myagosec.limusic/lastfm.keys` on Linux,
   `~/Library/Application Support/com.myagosec.limusic/lastfm.keys` on macOS, and
   `%APPDATA%\com.myagosec.limusic\lastfm.keys` on Windows.
3. `crates/core/lastfm.keys` at build time, which is how official release builds carry them.

Building from source? Either write the file in `crates/core/` before building, and the values
are compiled in, or skip the rebuild by putting the same file in the config directory
afterwards. Without any of them everything else still builds and runs, and the Last.fm
button says where it looked for the file. The values are read at startup, so a file added while
the app is open is picked up on the next launch. Distribution packages should ship the
generic binary and let each user supply the file or the variables.

---

## Lyrics

Open the panel with the microphone button in the player bar, next to the queue
button. It takes the same side of the window as the queue, so opening one closes
the other.

Nine sources are asked in order: [Limusic Lyrics](https://limusic.app/lyrics/), Unison,
LyricsPlus, [Lrc.Red](https://lrc.red), [LRCLIB](https://lrclib.net), YouTube Music's own lyrics,
then Netease, QQ Music and Kugou. Synced lyrics from any of them beat plain
text from one higher up, and plain text is the fallback when nobody has a
synced version. Matching is keyed on the track's exact length, because popular
songs exist as several cuts and the wrong one drifts a few seconds out. Results
are cached locally, so replaying a track is instant.

The first four have per-word timings, which is what lets a line highlight word
by word as it's sung. Reorder the sources or switch any of them off in
**Settings ▸ Playback ▸ Lyrics sources**, and turn on **Prefer word-by-word
lyrics** there to have word timings win over line timings from a source above.
To pick another source for one song, click the source name under the lyrics.
Netease additionally supplies translations, shown under each line where it has
them.

Note that YouTube Music's lyrics are licensed per region and are missing
entirely in some countries. Where that's the case, the other sources do all the
work.

### Limusic Lyrics and the lyric editor

[Limusic Lyrics](https://limusic.app/lyrics/) is currently the upstream project's lyrics service, filed by video, so a lyric
is timed to the exact upload you're playing. It is filled by the people who use
the app.

To add a song, click the source name under its lyrics and pick **Sync these
lyrics**, or use **Settings ▸ Contributing ▸ Open the lyric editor**. Start from
the lyrics another source already found, paste the text (pasted LRC or TTML
keeps its timings), or open a TTML or LRC file. Then the song plays one line at
a time, on a loop and slowed down if you like, and you tap a key as each word
starts. Duets get a singer per line, each singer can be given a name that shows
above their part, and background vocals can be marked word by word. A preview
shows the result at full speed before you send it.

No account is needed: your first lyric makes an anonymous one. Link Discord or
GitHub in **Settings ▸ Contributing** to put your name on your lyrics. Depending
on the account, a lyric goes live at once or after a reviewer approves it.
Everyone can vote on a lyric or report it from the source picker, and the
lyrics credit their authors under the last line. Contributors earn points on
the [leaderboard](https://limusic.app/lyrics/).

---

## Karaoke

Karaoke takes the vocals out of a song right on your computer, using AI models
from [Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui).
Nothing is uploaded. It is still marked experimental while it's being tuned.

Turn it on with the switch under the lyrics. The first time, Limusic asks
before downloading a model (Light, Balanced or Best, swappable later in
**Settings ▸ Playback ▸ Karaoke**) and the runtime that runs it. After that the
playing song and the next two are prepared in the background, and the vocals
drop out the moment a song is ready, right where you are in it. Prepared songs
are kept on disk up to a size you choose, so they play straight away next time.

Light and Balanced keep up with playback on a processor; Best is meant for a
graphics card. The **Processor** setting picks one: on Windows Auto uses the
graphics card through DirectML, on Linux it's an opt-in through Vulkan (Intel,
AMD and NVIDIA), and on Apple Silicon an opt-in through CoreML. Songs over 15
minutes keep their vocals, and karaoke is off while a proxy is set.

---

## Listen Together

Synced listening with friends. Everyone streams their own audio from YouTube;
the room only relays play/pause, seeks, track changes and the queue. Rooms have
join codes and the host approves every join and every track suggestion.

Rooms run on the project's server by default. To host your own relay:

```bash
cargo run -p sync-server        # plain WebSocket on 0.0.0.0:8080
```

Front it with something that terminates TLS (Tailscale Funnel, Cloudflare
Tunnel), then paste the `wss://` URL into the Listen Together panel in the app.

---

## Translations

Limusic is translated on [Weblate](https://hosted.weblate.org/engage/limusic/),
who host it free for libre projects.

<a href="https://hosted.weblate.org/engage/limusic/">
  <img src="https://hosted.weblate.org/widget/limusic/ui/multi-auto.svg" alt="Translation status">
</a>

Twenty-seven languages ship in the app today, and the badge above shows everything
else in flight.

**Translate on Weblate, not in a pull request.** Weblate keeps its own copy of
the catalogs, so a hand-edited `fr.json` merged here puts the two out of sync
and the next batch of real translations arrives as a merge conflict. Weblate
also shows you the English original beside each string, flags translations that
went stale when the English changed, checks that placeholders like `{count}`
survived, and opens the pull request for you. Anything untranslated falls back
to English in the app, so partial work is safe to submit.

`en.json` is the exception: it changes by hand, in whichever pull request
changes the UI. Switching a finished language on in the picker takes a small
code change too, see [CONTRIBUTING.md](CONTRIBUTING.md#translations).

---

## Building from Source

```bash
cargo build -p limusic-login    # the sign-in window
cd native && cargo run          # the app
```

What to install first on Linux, Windows and macOS is in
[native/README.md](native/README.md#build-it-yourself).

---

## How It Works, Briefly

- A pure Rust crate speaks YouTube's InnerTube API, impersonating several
  official client identities and falling back between them when one fails.
- YouTube's stream URLs are protected by obfuscated JavaScript (the signature
  cipher and the `n` parameter) and by BotGuard attestation. Limusic runs that
  JavaScript in V8, with no page and no browser around it.
- Audio goes through libmpv: gapless transitions, an on-disk cache, and
  loudness normalization from YouTube's own metadata.
- The window is drawn on the graphics card with
  [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the UI framework of the Zed
  editor. It only ever talks to the Rust core and never contacts YouTube itself.
- Google's sign-in page is the one web page left. It opens in a small program of its own that
  quits when you're signed in.

---

## Project history

This fork begins from the upstream LiMusic codebase. Its implementation history and future changes
are tracked in [this repository](https://github.com/mYagoSec/limusic).

---

## Support

This community fork currently has no separate donation channel. To help, report reproducible bugs
through [Issues](https://github.com/mYagoSec/limusic/issues) or discuss ideas in
[Discussions](https://github.com/mYagoSec/limusic/discussions).

---

## Disclaimer

This project is not affiliated with, funded, authorized, endorsed by, or in
any way associated with YouTube, Google LLC, or any of their affiliates and
subsidiaries.

All trademarks, service marks, and intellectual property rights referenced in
this project belong to their respective owners.

---

## License

[GPL-3.0](LICENSE)

Karaoke uses the UVR-MDX-NET-Inst_HQ_3, UVR-MDX-NET-Inst_Main and UVR_MDXNET_3_9662 models from
[Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui) by Anjok07 and aufr33 (MIT) and, on
Windows, ONNX Runtime and DirectML from Microsoft. The equalizer's headphone corrections come from
[AutoEq](https://github.com/jaakkopasanen/AutoEq) by Jaakko Pasanen (MIT). See
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
