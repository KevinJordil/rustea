<div align="center">

<img src="crates/app/assets/icon/teams-fast-256.png" alt="Rustea logo" width="112">

# Rustea

**A native Microsoft Teams client in Rust that looks and behaves even more like Teams, with phone calls. A fork of [Rusty Teams](https://github.com/danieldaeschle/rusty-teams).**

[![Rust](https://img.shields.io/badge/Rust-2024-dea584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![GPUI](https://img.shields.io/badge/UI-GPUI-c4642d)](https://www.gpui.rs/)
[![Platform](https://img.shields.io/badge/packages-Debian%20%7C%20Ubuntu%20%7C%20Arch-3b3b3b)](#install)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea043)](LICENSE)
[![Latest release](https://img.shields.io/github/v/release/KevinJordil/rustea?include_prereleases&label=release)](https://github.com/KevinJordil/rustea/releases)
[![Fork of Rusty Teams](https://img.shields.io/badge/fork%20of-danieldaeschle%2Frusty--teams-555)](https://github.com/danieldaeschle/rusty-teams)

[What this fork adds](#what-this-fork-adds) · [Install](#install) · [Features](#features) · [How it works](#how-it-works) · [Releases](https://github.com/KevinJordil/rustea/releases) · [Original project](https://github.com/danieldaeschle/rusty-teams)

</div>

> [!NOTE]
> Unofficial, not affiliated with Microsoft. It uses the same web APIs as the Teams web app, which can change at any time.

## What this fork adds

Rustea is [KevinJordil](https://github.com/KevinJordil)'s fork of [Rusty Teams](https://github.com/danieldaeschle/rusty-teams), the native Teams client created by Daniel Däschle and its contributors. It builds on their work, follows the original `main`, and adds changes on top:

| Area | What changes |
|---|---|
| Look | The Teams font and spacing, Fluent icons, the Teams message box and hover bar, sharp emoji, message and chat list widths as in Teams |
| Messages | Reactions under the bubble and read receipts as Teams shows them, also in group chats |
| Phone calls | Calls to your Teams number ring and can be answered; the Calls page has a dial pad to call phone numbers |
| Chats | Guests and people from other organisations are counted in the member list and show their addresses |
| Packages | A `.deb` and an Arch package with every release |

Releases are tagged `v<version>+kj.<n>`, for example `v0.10.1+kj.2`: the version of Rusty Teams they build on, then the fork's own number.

## Install

Download the packages from [the Releases page of this fork](https://github.com/KevinJordil/rustea/releases).

```sh
# Debian and Ubuntu
sudo apt install ./rusty-teams-0.10.1+kj.2-linux-x86_64.deb

# Arch Linux
sudo pacman -U rusty-teams-0.10.1.kj2-linux-x86_64.pkg.tar.zst
```

Then sign in with your work account: nothing to register, so it works in company tenants too. The packages are still named `rusty-teams` and install the same app as the original, so they replace it and keep its settings.

This fork publishes Linux packages only. For Windows, macOS, the install script and Homebrew, use [the original Rusty Teams](https://github.com/danieldaeschle/rusty-teams#install).

## Features

<details>
<summary><b>Chats and channels</b></summary>

- Pin order, chat folders, hidden teams, Muted and Meeting chats sections
- Channel posts as in Teams: one card per post, latest replies, inline reply, posts with a subject
- Channel tabs, Shared tab, per-channel notifications
- Read receipts, typing indicator, presence, own status and status message
- Activity feed for messages, @mentions and reactions
- Offline full-text search, `Ctrl+K` switcher

</details>

<details>
<summary><b>Messages and composer</b></summary>

- Send, edit, delete, react, quote-reply, forward, save, pin, @mentions
- Images, files, link previews, GIFs, stickers, Adaptive Cards
- Rich text with Markdown shortcuts, emoji picker, `:thumbsup:`-style shortcodes
- Scheduled send (`Ctrl+Shift+Enter`), drafts survive a restart
- Teams keyboard shortcuts, `Ctrl+.` lists them all

</details>

<details>
<summary><b>Calls and meetings</b> <i>(still unstable)</i></summary>

Expect dropped audio or video, failed joins and crashes. For an important call, keep Teams web or the official app at hand.

- 1:1 and group calls, incoming call toast, missed calls in Activity
- Join meetings from their chat: lobby, roster, speaking indicator
- Video, screen sharing, background blur, live captions
- Organizer controls: admit, mute, pin, spotlight, remove
- Mini window while you read other chats

</details>

<details>
<summary><b>Calendar</b></summary>

- Outlook calendar, optionally merged with Google Calendar accounts

</details>

<details>
<summary><b>Agents (MCP)</b></summary>

- Local MCP server, off by default (Settings > MCP)
- Choose which chats and channels agents can read. With write access, they can also send messages, edit or delete your messages, and add or remove your reactions.
- You review each change by default. You can [skip review temporarily in one chat](docs/agent-actions.md#message-permissions).
- One-click setup for Claude Code, Codex CLI, Copilot CLI, VS Code and Cursor
- Hand a message to a coding-agent CLI from the message toolbar

</details>

<details>
<summary><b>App</b></summary>

- Automatic updates on Windows, opt-in on Linux
- Guest orgs: switch between your home and guest tenants, with unread counts
- Single instance, tray icon

</details>

After each call, a pseudonymized call report is saved to the app data folder `call-reports` (newest 30). Settings > Devices turns it off.

## Platforms

| | Windows | Linux | macOS |
|---|---|---|---|
| Supported | x64 and ARM64 | x86_64 on Wayland | macOS 14+ on Apple Silicon only (no Intel builds) |
| Download | `.exe` | `.tar.gz`, AppImage, deb, rpm, Arch package, Flatpak | `.app` |
| Sign-in | Embedded WebView2 | Your browser, headless | Your browser, headless |
| Tray | Yes | StatusNotifierItem | Menu bar |
| Updates | Download in the background, restart when idle | Asks, when installed under `~/.local`. Flatpak does not check | Opens the release page |

<details>
<summary><b>Sign-in on Linux and macOS</b></summary>

- Uses your default browser if it is Chromium- or Firefox-based, else the first one installed: Chrome, Chromium, Edge, Brave, Helium, Vivaldi, Firefox, Zen, LibreWolf, Floorp.
- Settings > General > Teams session browser picks another one.
- The browser runs headless with its own profile and only shows a window when Teams asks you to sign in.
- `--endpoint` connects to a Chrome you started yourself.
- On macOS, if clicking Chrome in the Dock opens no window after Rusty Teams starts, quit both apps and run `open --env TEAMS_CHROME_FIRST=1 -a "Rusty Teams"`. For that run, Rusty Teams starts Google Chrome hidden before its own headless Chrome if Chrome is closed. This can restore personal tabs. The two profiles stay separate.
- On macOS, Rusty Teams starts Firefox, Zen, LibreWolf or Floorp in the background first when that app is closed, so the Dock icon still opens your own browser. This can restore personal tabs. The two profiles stay separate.

</details>

<details>
<summary><b>Linux details</b></summary>

- **X11:** best-effort fallback only, not a supported Linux session. Before working on an X11-only fix, check the [X11 contribution policy](CONTRIBUTING.md#linux-x11).
- **Install:** on first start the app offers to install itself to `~/.local/share/rusty-teams/teams` and add a menu entry. Settings > General can install, replace or remove it. A deb, rpm, Flatpak, Nix or AppImage install brings its own menu entry, so the app neither offers nor shows the install there; a copy installed before can still be removed.
- **Tray:** any StatusNotifierItem host, also from the Flatpak: KDE Plasma natively, GNOME with the AppIndicator extension, a Quickshell bar on Hyprland.
- **Window id:** `rusty-teams`, for window manager rules.
- **Screen sharing on Wayland:** uses the desktop ScreenCast portal (KDE, GNOME, Hyprland).
- **Runtime:** calls need glib.

</details>

<details>
<summary><b>Google Calendar</b></summary>

1. Settings > Calendar accounts > Connect Google.
2. Finish sign-in in the browser. If Google says the app is not verified, choose Advanced, then continue.
3. Pick the home calendar and optional extra calendars to write new meetings to.

Release builds include an OAuth client. To use your own, paste its client ID and secret on the same page. Local builds without a built-in client read `TEAMS_GOOGLE_CLIENT_ID` and `TEAMS_GOOGLE_CLIENT_SECRET`.

</details>

## How it works

Rusty Teams signs you in through a hidden Teams web page and borrows that page's tokens for its API calls.

It never sees your password: the Microsoft session stays in the sign-in browser profile, and Google Calendar refresh tokens go to the OS keyring. The app starts from a local cache, then syncs live over the Teams realtime socket.

```text
┌─ Rusty Teams (Rust) ─────────────────────────────────────────────┐
│                                                                  │
│  app        window: sidebar, conversation, composer, calls       │
│  app-state  session that the window reads and writes             │
│  core       sync engine and the draft model                      │
│  store      SQLite cache and search                              │
│  calling    signaling and libwebrtc                              │
│  graph      Microsoft Graph                                      │
│  chatsvc    realtime, pins, folders, receipts                    │
│  session    requests inside the Teams page                       │
│  mcp        local MCP server                                     │
│                                                                  │
└─────────────────────────────────┬────────────────────────────────┘
                                  │
                                  │  DevTools protocol (CDP)
                                  ▼
┌─ Hidden browser page on teams.cloud.microsoft, own profile ──────┐
│                                                                  │
│  Windows        embedded WebView2 (crate webview)                │
│  Linux, macOS   your browser, headless, over a pipe (browser)    │
│                                                                  │
└─────────────────────────────────┬────────────────────────────────┘
                                  │
                                  │  HTTPS, sent from Rust with the page's MSAL tokens
                                  ▼
┌───────┐  ┌────────────────────┐  ┌──────────┐  ┌────────────────┐
│ Graph │  │ Chat service (ic3) │  │ Presence │  │ Trouter socket │
└───────┘  └────────────────────┘  └──────────┘  └────────────────┘
```

<details>
<summary><b>Sign-in and tokens</b></summary>

1. A hidden browser page loads Teams web with its own profile. On Windows this is WebView2, so single sign-on with the Windows account usually just works. On Linux, an identity broker on the session bus (Intune broker or Himmelblau) provides SSO, so device-based conditional access passes.
2. If Teams asks for a login, the login window shows itself. Afterwards the page stays parked in the background.
3. A small script (`crates/session/assets/fetch.js`) picks the matching token from the page's MSAL cache and refreshes it when needed.
4. Rust sends the requests itself and keeps access tokens in memory only, never logged. The Microsoft session persists in the sign-in browser profile: its MSAL cache is on disk and its cache-key cookie is kept for 90 days (`crates/session/src/msal_key.rs`). `TEAMS_PAGE_FETCH=1` sends everything through the page instead.
5. The Trouter socket is opened from Rust too, so the page can stay parked during a call.

Google Calendar refresh tokens use the OS keyring, keyed by account id; access tokens stay in memory. Existing plaintext Google tokens are removed from calendar metadata only after their keyring write succeeds. If the keyring is unavailable, the existing tokens remain in the private database and migration retries after restart. Inactive organizations keep their legacy plaintext tokens until that organization's calendar accounts are loaded. Connecting a Google account requires an available keyring.

</details>

<details>
<summary><b>Data flow</b></summary>

| Step | What happens |
|---|---|
| Start | The UI renders from the SQLite cache right away |
| Sync | `core` fetches chats and channels from Graph with delta queries, pins and folders from the chat service |
| Live | `chatsvc` keeps the Trouter socket open. An event only says "something changed", the content is then fetched fresh |
| Write | Sends, edits and reactions go out through Graph or the chat service, then the cache updates |
| Search | Local FTS5 index over cached messages |

</details>

<details>
<summary><b>Crates</b></summary>

| Crate | Job |
|---|---|
| `app` | Binary `teams`: main window, sign-in, loaded orgs, quitting |
| `app-state` | Session the window reads and writes: chats, rows, call actions |
| `app-call-model` | Call window state: tiles, roster, stage, captions |
| `app-conversation` | The open chat or channel: messages, posts, reactions, proposals |
| `app-composer` | Message composer, toolbars, attachments |
| `app-call` | Call and meeting windows, pre-join, calls page |
| `app-calendar` | Calendar views, event dialog, meeting proposals |
| `app-sidebar` | Rail, chat and channel list, activity panel, status menu |
| `app-notify` | Notification center, toasts and call cards |
| `app-settings` | Settings dialog |
| `app-agents` | Agents panel, start dialog and settings |
| `app-people` | Profile card, switcher, new chat, chat and channel menus |
| `app-viewers` | Image, video and text viewer, Mermaid diagrams |
| `app-cards` | Adaptive cards and task dialogs |
| `app-widgets` | Shared views that read the app state: avatar, title bar, shortcuts |
| `app-ui-kit` | Shared widgets: message text, layout, settings controls |
| `app-base` | Theme, formatting, diagnostics, images, updater |
| `agents` | Local coding-agent CLIs: profiles, actions, running a prompt |
| `core` | Sync engine, draft model, people ranking, cards |
| `store` | SQLite cache, migrations, search, image file cache |
| `calling` | Native calls: Teams signaling, SDP translation, libwebrtc audio and video |
| `mcp` | Local MCP server |
| `graph` | Typed Microsoft Graph client with batching and paging |
| `chatsvc` | Teams chat service: Trouter realtime, pins, folders, receipts |
| `session` | `Transport` trait, CDP session, in-page fetch |
| `webview` | Hidden WebView2 host (Windows only) |
| `browser` | Chrome lifecycle and watchdog for the CDP transport |
| `cli` | `teams-probe`, a read-only end-to-end check |

</details>

## Build from source

```bash
cargo run --release -p app
```

`cargo run -p app -- --demo` starts with demo data and no account.

<details>
<summary><b>Build dependencies and scripts</b></summary>

Linux needs clang 21+ (from [apt.llvm.org](https://apt.llvm.org) if your distro ships an older one), mold and these libraries:

```bash
sudo apt install clang mold sccache pkg-config libclang-dev libglib2.0-dev libfontconfig-dev \
  libasound2-dev libpulse-dev libva-dev libxkbcommon-dev libxkbcommon-x11-dev libx11-dev \
  libxcb1-dev libxext-dev libxfixes-dev libxdamage-dev libxrandr-dev libxcomposite-dev \
  libwayland-dev libpipewire-0.3-dev
```

Building a macOS `.app` requires the Xcode Command Line Tools and [rustup](https://rustup.rs/). The build script uses `rustup` to add the Rust target for the selected Mac architecture.

| Task | Command |
|---|---|
| Tests | `cargo test` |
| Windows `.exe` from WSL or Linux | `scripts/build-windows.sh crates/app teams` |
| macOS `.app` for Apple Silicon | `scripts/build-macos.sh crates/app teams` |
| macOS `.app` for Intel Macs (unsupported source build) | `MACOS_TARGET=x86_64-apple-darwin scripts/build-macos.sh crates/app teams` |
| Linux packages in `dist/release` (deb and rpm need [nfpm](https://nfpm.goreleaser.com)) | `packaging/linux/package.sh` |
| Against Chrome on a debug port | `cargo run -p app -- --endpoint http://127.0.0.1:9222` |
| Sign-in Chrome with its debug port, for `scripts/*.mjs` (any program on the computer can then drive the session) | `TEAMS_DEBUG_PORT=1 cargo run -p app` |

</details>

## Contributors

Rustea exists thanks to the original project. Issues and changes for this fork go to [its issues](https://github.com/KevinJordil/rustea/issues); everything else belongs upstream, starting with [CONTRIBUTING.md](CONTRIBUTING.md). [AGENTS.md](AGENTS.md) maps each area to its files.

### Maintainers of the original Rusty Teams

<a href="https://github.com/danieldaeschle">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/assets/img/maintainers-danieldaeschle-dark.svg">
    <img src="site/assets/img/maintainers-danieldaeschle-light.svg" width="200" alt="Daniel Däschle, creator and maintainer">
  </picture>
</a><a href="https://github.com/d0dg3r">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/assets/img/maintainers-d0dg3r-dark.svg">
    <img src="site/assets/img/maintainers-d0dg3r-light.svg" width="200" alt="Joe Mild, maintainer">
  </picture>
</a>

### Everyone who contributed to Rusty Teams

<a href="https://github.com/danieldaeschle/rusty-teams/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=danieldaeschle/rusty-teams" alt="Contributors to Rusty Teams">
</a>

## License

[MIT](LICENSE)

## Star History of Rusty Teams

<a href="https://www.star-history.com/?repos=danieldaeschle%2Frusty-teams&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=danieldaeschle/rusty-teams&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=danieldaeschle/rusty-teams&type=date&legend=bottom-right" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=danieldaeschle/rusty-teams&type=date&legend=bottom-right" />
 </picture>
</a>
