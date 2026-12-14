<p align="center">
  <img src="assets/logo.svg" alt="MamboCord" width="88" height="88" />
</p>

<h1 align="center">MamboCord</h1>

<p align="center">
  <strong>Mod loader and plugin pack for Discord Phoenix, Discord's new native client (Rust, GPUI).</strong><br />
  Vencord-style plugins, themes and settings pages inside the client.
</p>

<p align="center">
  <a href="https://github.com/ItsFLoweS/mambocord/releases/latest"><img src="https://img.shields.io/github/v/release/ItsFLoweS/mambocord?style=flat-square&color=ff8a1f&label=release" alt="Latest release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3da639?style=flat-square" alt="GPL-3.0" /></a>
</p>

<p align="center">
  <a href="https://github.com/ItsFLoweS/mambocord/releases/latest"><b>⬇ Releases</b></a> ·
  <a href="INSTALL.md">Install guide</a> ·
  <a href="docs/README.md">Docs</a> ·
  <a href="docs/PLUGINS.md">Plugins</a>
</p>

---

## Highlights

- **120+ plugins** with Vencord's names: MessageLogger (deleted messages stay under a red tint with the edit history), FakeNitro, PermissionsViewer, ImageZoom, PinDMs, SpotifyControls, QuestMaster and more.
- **Import from Vencord**: plugin settings carry over 1:1 (`mambocord import-vencord`), Vencord themes convert with `mambocord theme import`.
- **Themes** that cover the whole Phoenix window, plus its own settings pages inside the client.
- **Network plugins through a local proxy** on Windows, Linux and macOS: they keep working after client updates.
- **Structural locators**: hooks are found from the client's own code, not from fixed addresses, so an update breaks at most the on-screen layer, never the client.
- **WASM plugins** (Rust or TypeScript) load without a restart; install third-party plugins without rebuilding anything.
- **Private**: a certificate made on your machine, limited to Discord's domains. No telemetry.

## How it works

Phoenix is a compiled Rust binary: there is no JavaScript to patch and no stable ABI between builds. So MamboCord works in two layers, and an update can break at most the smaller one.

| | |
|:---|:---|
| 🌐 **Network** | A local proxy rewrites Discord's REST and Gateway traffic. Most plugins live here |
| 🎨 **UI** | A small in-process loader for themes, a settings tab and on-screen extras. If it misses after an update, only the UI turns off |

## Install

See [`INSTALL.md`](INSTALL.md): build the setup from GitHub Actions, run it, pick the Discord you use, start the client from the new **Discord Phoenix (MamboCord)** shortcut.

## Plugins

Every Vencord plugin is mapped one by one in [`docs/PLUGINS.md`](docs/PLUGINS.md). Languages: English and Russian.

<details>
<summary>Plugins that ship today (grouped)</summary>

- **Messages:** MessageLogger, ClearURLs, TextReplace, SilentTyping, SilentMessageToggle, NoReplyMention, ReplyTimestamp, MessageClickActions, QuickReply, QuickMention, AddAttachments, CtrlEnterSend, ComposerSelect, TypingTweaks, NoTypingAnimation, ViewRaw, Translate, ShikiCodeblocks
- **Media and nitro:** FakeNitro, ImageZoom, ViewIcons, AlwaysAnimate, NoMosaic, BetterGifAltText, GifPaste, VoiceMessages, VoiceDownload, VolumeBooster, PictureInPicture
- **Servers, DMs and users:** PinDMs, PermissionsViewer, ShowConnections, MemberCount, PlatformIndicators, RelationshipNotifier, ForceOwnerCrown, RoleColorEverywhere, BetterRoleDot, RadialStatus, ColorSighted, UserVoiceShow, WhoReacted, ServerListIndicators, ReadAllNotificationsButton
- **Voice and music:** CallTimer, VoiceChatDoubleClick, SpotifyControls, SpotifyShareCommands, MusicRichPresence, DisableCallIdle
- **Privacy and cleanup:** NoTrack (on by default), AnonymiseFileNames, NoBlockedMessages, NoPendingCount, NoF1, AlwaysTrust, StreamerModeOnStream
- **Client:** BetterSettings, BetterSessions, Experiments, ClientTheme, USRBG, Decor, QuestMaster, CharacterCounter (Windows)
- **Themes:** Default, High Contrast and Light, which update themselves with MamboCord (a theme you edited is kept)

Everything except NoTrack is off until you turn it on.

</details>

## Build

```bash
git clone https://github.com/ItsFLoweS/mambocord && cd mambocord
cargo run                       # Rust 1.88+
bash scripts/check.sh           # all checks (Windows: powershell -File scripts/check.ps1)
```

Where every file lives: [`docs/CODE_MAP.md`](docs/CODE_MAP.md). Porting a plugin: [`docs/PORTING_PLUGINS.md`](docs/PORTING_PLUGINS.md). Writing a WASM plugin (Rust or TypeScript): [`docs/plugins/`](docs/plugins/README.md).

---

<p align="center">
  <sub>© 2026 Cheterin Group · <a href="LICENSE">GPL-3.0</a> · not affiliated with Discord Inc.</sub>
</p>
