<p align="center">
  <img src="docs/logo.png" width="128" height="128" alt="Tocanix">
</p>

<h1 align="center">Tocanix</h1>

<p align="center">A browser profile manager for macOS, built with Rust and <a href="https://gpui.rs/">GPUI</a>.</p>

<p align="center"><strong>English</strong> &nbsp;·&nbsp; <a href="README.pt-BR.md">Português (Brasil)</a></p>

<p align="center">
  <a href="https://github.com/jpmgoes/tocanix/releases/latest">Download</a> &nbsp;·&nbsp;
  <a href="docs/README.md">User guide</a> &nbsp;·&nbsp;
  <a href="#agent-cli">Agent CLI</a> &nbsp;·&nbsp;
  <a href="#providers">Providers</a> &nbsp;·&nbsp;
  <a href="#architecture">Architecture</a>
</p>

Run several browser profiles side by side on macOS. Keep work in a native Chrome window, use Camoufox inside Tocanix and run a Firefox test in the background. Each profile has its own storage, start page, launch mode and proxy settings. You can also pick up a session started in Terminal.

![Tocanix showing three independent profiles in the library](docs/library.png)

Some screenshots show the Portuguese interface or the previous name, Camoufox App. To switch the app to English, select **🇺🇸 English (US)** in the sidebar. Existing profile names stay in their original language.

## Installation

### Install on an Apple Silicon Mac

1. Download the `.dmg` from the [latest release](https://github.com/jpmgoes/tocanix/releases/latest). The accompanying `.sha256` file lets you verify the download.
2. Open the disk image, drag **Tocanix** to **Applications**, then eject the volume.
3. Launch Tocanix from **Applications**. Open **Providers** to install the integrations you need. For the **Lab** profile, install Firefox through Playwright.

![Drag Tocanix to Applications in Finder](docs/Instalador.png)

The package includes the client, local server, Node.js, npm and browser bridge libraries. Install browsers and optional tools such as `uv` separately. Version **0.12.0** has an ad hoc signature. macOS may block the first launch because Apple has not notarized the app.

### Development requirements

Install Xcode with its command line tools, Rust with Cargo (2024 edition), Node.js 22.12 or later and npm. The development environment uses Rust 1.95.0, Node.js 26.15.1 and npm 12.2.3.

### Run from source

From the project root, install the Playwright bridge, download Firefox and start Tocanix.

```sh
npm ci
npm run firefox
cargo build --locked --bins
./target/debug/tocanix
```

You can now use the **Lab** profile. Install other providers as needed.

- **Camoufox** — choose **Providers → Camoufox CLI → Download**. See below for Terminal access.
- **Google Chrome** — install Chrome at `/Applications/Google Chrome.app` for Playwright, Browser Use or Skyvern.
- **Browser Use, Crawl4AI and Skyvern** — install [uv](https://github.com/astral-sh/uv). Tocanix creates a separate Python 3.12 environment for each package.
- **CloakBrowser** — activation requires a vendor license.

### Use Camoufox from Terminal

For Tocanix to detect a global installation, run these commands and reopen the app.

```sh
npm install -g camoufox-cli@0.8.0
camoufox-cli install
```

Installing from **Providers** creates a private copy for Tocanix. The `camoufox-cli` command remains unavailable in your shell unless you install it separately.

### Build the Finder app

After `npm ci`, run this script from the project root.

```sh
./bundle.sh
```

The script creates `Tocanix.app` in the project directory, bundles Playwright Core and the SOCKS5 adapter, generates the icon and verifies the ad hoc signature. This development build uses Node.js and browsers installed on your Mac.

### Build the installer

Use Swift from Xcode, [uv](https://github.com/astral-sh/uv) and the official Node.js distribution with its license and npm under the same prefix. Build natively on Apple Silicon for an arm64 package.

```sh
npm ci
./installer.sh
(cd dist && shasum -a 256 -c Tocanix-*.dmg.sha256)
```

The script stages an optimized build under `target`, renders the background at two resolutions and writes the disk image to `dist`. It checks the mounted volume, app signature, Applications shortcut and CLI version before making the image available.

## First session

1. In **All profiles**, open **Lab** (called **Laboratório** in libraries created in Portuguese). Firefox starts in headless mode.
2. Click **View**, press **⌘L** and enter a URL. The panel connects to the running session.
3. Return to the library. Click **New profile**, choose **Firefox · Playwright** and **Window**, then click **Save and open**.
4. Switch between sessions with **⌘1** and **⌘2**. Press **⌘J** to see **CLI logs**.
5. Click **Stop** on each profile when finished. Quitting Tocanix can leave browsers running.

| Mode | When to use it |
| --- | --- |
| **Window** | Use a native browser window for video, system dialogs and drag and drop. |
| **Embedded** | Work inside Tocanix with tabs, a visible cursor, clicks, typing and scrolling. The preview can lag. |
| **Headless** | Run in the background and click **View** when you need to interact. |

In the embedded browser, click **+** or press **⌘T**. Enter a URL and press **Enter**. Use **⌃Tab** to switch tabs, **⌘W** to close one and **⌘⇧T** to reopen the last closed address. See [embedded browser controls and limitations](docs/README.md#embedded-browsing).

Tabs show each site's favicon when available. Use **⌘C** and **⌘V** for plain text. In Camoufox, click **Add shortcut** on the new tab page to save a link for that profile. In local Camoufox, Firefox and Chrome profiles, the puzzle button opens the [extension panel](docs/README.md#extensions).

![Two tabs showing a local demo page in the embedded browser](docs/Navegador.png)

The flag menu in the sidebar switches between **🇺🇸 English (US)** and **🇧🇷 Português (BR)**. Tocanix remembers your selection across launches. This setting leaves profile names, entered text and browser locale unchanged.

The sidebar also lets you switch between **Soft Dark**, **Soft Light** and **Paper** and mute interface sounds independently of web page audio.

## Profile monitor

Open **Monitor** from the sidebar or press **⇧⌘M**. Each active profile has a card showing either the selected tab or all tabs in a grid. Click a thumbnail to interact with the page and press **Esc** to return.

![Two profiles with Google, YouTube, GPUI and Wikipedia open](docs/Monitor.png)

Use the icons next to **+** or press **⌘G** in the embedded browser to switch between a tab strip and a grid. Tocanix saves the layout immediately. Opening a thumbnail leaves that preference unchanged. Refresh speed depends on the page count and the time each provider needs to capture a frame. See [how the monitor and tab grid work](docs/README.md#monitor-and-tab-grid).

### Watch agents

An agent can control a tab through the project CLI and choose its own name and color. The monitor displays cursor movements, a pulse on click and a colored border around the page. To watch three agents in a profile, choose the grid and give each agent a different tab ID.

![Six agent cursors, three in Camoufox and three in Firefox](docs/Agentes.png)

In the pictured test, six agents inspected their tabs, clicked the search field and each chose two topics. A script ran the sequences in parallel. The resulting page titles confirmed all 12 Wikipedia searches.

### Virtualized lists and grids

The library, quick access list, provider catalog and grids use GPUI’s `uniform_list`. The client builds visible rows plus one row for measurement. The tab strip uses `h_virtual_list` and logs use `ListState` for variable row heights. Tocanix generates custom icons on demand. A fade at each edge indicates more content in that direction and disappears when you reach the end.

The monitor checks which thumbnails are visible, including those inside nested grids. When a thumbnail scrolls out of view, the client releases its image and stops scheduling captures. The tab stays open. Periodic checks still detect external sessions, but the server resends saved profiles only when the file changes. The client keeps the full library in memory for searches.

When upgrading to 0.12.0, update the VPS server too. The protocol versions on both machines must match.

## Agent CLI

Create persistent profiles without launching a browser. Run these commands from the project root as the same macOS user who runs the app. If you installed the DMG, replace `./tocanix` with `/Applications/Tocanix.app/Contents/MacOS/tocanix`.

```sh
./tocanix profile create --name "AI Research" --engine camoufox \
  --mode inside --layout grid --color '#7254FF' --tags "Research,QA"
./tocanix profile list
./tocanix --help
```

The new profile appears in **All profiles** on the next refresh, usually within two seconds. An active filter can hide it. The JSON output includes a stable ID. On error, the command exits with status 1 and writes JSON to stderr. Duplicate names are rejected, so list profiles before retrying.

Use `--proxy socks5://127.0.0.1:1080` for a SOCKS5 server listening there. Use `--proxy pending` to block launch until you configure a connection. Omitting the flag allows a direct connection. See the [CLI reference](docs/README.md#profiles-from-terminal).

In the profile editor, pick one of six colors or use the palette button next to the swatches to customize the fox with a HEX value.

![Custom profile color in a demo library](docs/Cor.png)

Open the new profile and copy its `id` from `profile list`. Replace the example values below with that ID and the `tab` value from `tabs`. A tab ID can differ from its position in the strip.

```sh
profile='cf-0123456789abcdef'
./tocanix agent "$profile" tabs
tab='1'
./tocanix agent "$profile" "$tab" Luna '#BC70FF' inspect
./tocanix agent "$profile" "$tab" Luna '#BC70FF' move 120 80
```

See [how to open tabs, click, type and release the cursor](docs/README.md#per-tab-control). The [Tags](docs/README.md#tags) field in **New profile** and **Edit profile** accepts comma-separated tags. Open **Tags** next to search or in **Monitor** and select any number of tags. Profiles matching at least one selection appear. Select **Untagged** to include profiles without tags.

## Local server or VPS

**Local** is the default. Under **Server → VPS · SSH**, enter a trusted SSH destination and the path to a matching version of `tocanix-server`. Click **Test**, then **Connect**. Each machine keeps its own library and runs its own browsers. Query the selected VPS with `./tocanix --remote profile list`. [Set up a VPS or switch back to local mode](docs/README.md#local-server-or-vps).

## Providers

A provider starts and controls the browser. Camoufox uses a modified version of Firefox. Choose Playwright to switch between Chrome on your Mac and Playwright’s Firefox. The seven providers give you eight choices in the editor.

| Provider | Browser | Native window | HTTP, HTTPS and SOCKS5 | Key feature |
| --- | --- | :---: | :---: | --- |
| [Camoufox CLI](https://github.com/Bin-Huang/camoufox-cli) | Modified Firefox | Yes | Yes | Discovers sessions started by the external CLI |
| [Playwright](https://github.com/microsoft/playwright) | Chrome or Firefox | Yes | Yes | One package controls both browsers |
| [Browser Use](https://github.com/browser-use/browser-use) | Chrome | Yes | No | Uses the Python package’s local launcher |
| [Crawl4AI](https://github.com/unclecode/crawl4ai) | Chromium | Yes | Yes | Keeps a persistent context per profile |
| [Obscura](https://github.com/h4ckf0r0day/obscura) | Own engine | No | Yes | Experimental embedded preview |
| [CloakBrowser](https://github.com/CloakHQ/CloakBrowser) | Chromium | Yes | Yes | Downloads the browser on first authorized launch |
| [Skyvern](https://github.com/Skyvern-AI/skyvern) | Chrome | Yes | No | Supports subprofile selection |

The table describes the adapters in Tocanix. Browsers run on your selected server. An agent is an external process that calls the CLI. Tocanix does not bundle an AI model.

Hover over **ⓘ** in the editor or catalog for guidance on choosing a provider. [Provider icons](assets/providers/README.md) work offline.

![Provider catalog showing installed and available versions and launch options](docs/providers.png)

In **Providers**, check versions, download, update or remove integrations. Stop all sessions using a provider before changing its installation. The version shown refers to the package or integration binary and may differ from the browser version.

Click a **+** flag to add it, edit the value in the field and click the selected flag to remove it. For example, save `--locale en-US --color-scheme dark` under Playwright’s **Launch defaults**. A profile with `--color-scheme light` under **Profile flags** uses the light theme and keeps the language. See [supported flags by provider](docs/README.md#providers).

## Terminal sessions

With the global CLI installed, choose an unused session name.

```sh
camoufox-cli --session example open about:blank
```

Open **From Terminal → View**. The panel and the CLI control the same session. Tocanix detects `camoufox-cli` sessions owned by the current macOS user. To end the example, run the following in Terminal.

```sh
camoufox-cli --session example close
```

## Data and privacy

**Upgrading from Camoufox App** — Tocanix uses the previous directory for profiles, preferences and providers if the new one does not exist. Existing automations can still use `./camoufox-app` in the project root. Update absolute paths that reference the former project directory. See [compatibility and data locations](docs/README.md#compatibility).

- **Profiles** — preferences live in `~/Library/Application Support/Tocanix/profiles.json`. Each `data/<id>/<browser>/` directory keeps cookies and storage separate. Switching browsers preserves previous data. Profiles do not provide the same isolation as separate macOS accounts.
- **Proxy** — choose **Direct**, **SOCKS5**, **HTTP** or **HTTPS**. When a server is required, the address field and **Test** button appear. Browser Use and Skyvern hide these controls. For supported proxies without credentials, Tocanix checks `https://example.com/` before launch and blocks startup if the check fails. The check does not continuously monitor traffic.
- **Logs** — the panel holds up to 300 operations in memory and hides keystrokes, navigation URLs, proxy addresses and local paths. Review profile names and screenshots before sharing a bug report.
- **Packages** — the catalog queries npm, PyPI and GitHub Releases. Keep the managed installations under `providers/` and your profile data private.

The [user guide](docs/README.md) covers shortcuts, restoring original installations, proxy behavior and session discovery limits.

## Architecture

The package has two executables. The **client** opens the GPUI window and starts the **Rust server** locally or over SSH. The server alone writes the library, manages providers, tests proxies and communicates with browsers. The client also forwards Terminal commands to the server executable.

```mermaid
flowchart LR
    A[GPUI client] <-->|Local process or SSH| B[Rust server]
    C[Profile and agent CLI] --> B
    B --> D[Server library]
    B --> E[Installers]
    B <-->|Unix sockets| F[Camoufox CLI and adapters]
    F --> G[Browsers]
```

Each request carries an ID so responses can arrive alongside installation progress, agent movements and logs. Image data follows a JSON header, with RGBA locally and JPEG over SSH. The server exits when the channel closes. Browsers may stay active and reappear when the app reopens.

To build each part separately, run these commands in the project root. In local mode, the client looks for the server in the same directory.

```sh
cargo build --locked --no-default-features --features server --bin tocanix-server
./target/debug/tocanix-server profile list
cargo build --locked --no-default-features --features desktop --bin tocanix
./target/debug/tocanix
```

| Start here | Responsibility |
| --- | --- |
| [Client](src/client/main.rs) and [views](src/client/views.rs) | GPUI window, library, editor, navigation and shortcuts |
| [Library filter](src/client/profile_rows.rs) | Profile indices reused across UI frames |
| [Monitor](src/client/monitor.rs) and [grids](src/client/monitor_view.rs) | Refresh scheduling, image cache and thumbnail layout |
| [Agents](src/server/agents.rs) and [cursors](src/client/cursors.rs) | Tab routing and overlays on previews |
| [Server selection](src/client/server.rs) | SSH destination, external authentication and library switching |
| [IPC client](src/client/ipc.rs) and [server](src/server/main.rs) | Connections, commands, responses and concurrency limits |
| [Shared types](src/shared/mod.rs) and [protocol](src/shared/protocol.rs) | Profiles, tabs, options and messages |
| [CLI](src/server/cli.rs) and [sessions](src/server/session.rs) | Library, discovery, proxy checks and page capture |
| [Providers](src/server/provider.rs) and [installer](src/server/install.cjs) | Versions and managed installations |
| [Node](src/server/bridge.cjs) and [Python](src/server/bridge.py) | Browser API adapters |
| [Relay](src/server/relay.rs) and [SOCKS5](src/server/socks.mjs) | Local per-session proxy adapter |
| [Activity](src/shared/activity.rs) and [console](src/client/console.rs) | Logging, filtering and display |

## Translations

Update [en.json](locales/en.json) and [pt-BR.json](locales/pt-BR.json) together. The [build script](build.rs) verifies matching keys and `{}` placeholder counts. The executable embeds both languages. Run `cargo test --locked --test locales` to check language switching and older libraries.

## Tests

Prepare Playwright’s Firefox, Chrome on your Mac and the global Camoufox CLI for the default suite. The proxy failure test covers all three.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

The full suite also needs `uv` and internet access. It downloads packages, opens browsers, tests concurrent sessions and plays a short sound. Use a short temporary path to isolate test data and stay within macOS socket path limits.

```sh
TOCANIX_HOME="$(mktemp -d /tmp/cf-test.XXXXXX)" \
  cargo test --locked -- --include-ignored --test-threads=1
```

[tests/service.rs](tests/service.rs) starts the actual server, checks grid persistence and captures two distinct local pages without changing selection. It also checks cursor identity, color and position and rejects actions outside the page or on missing tabs.

To test SSH on your Mac, run `cargo build --locked --bins` followed by `uv run --python 3.12 --with asyncssh python tests/ssh_loopback.py`. The [SSH test](tests/ssh_loopback.py) creates temporary keys, starts a loopback-only service, opens a test Chrome tab and checks the agent cursor and JPEG thumbnail.

[tests/browser.rs](tests/browser.rs) covers flags and the tab lifecycle. A local test page exercises clicks, cursors and history while switching tabs in Camoufox, Chrome and Firefox.

The launch test runs available integrations and skips CloakBrowser without a license. A fresh temporary library has its own private provider installations.

If GitHub rate limits the Obscura lookup in `registry_versions`, append `--skip registry_versions` to the full suite command and rerun the complete suite once the quota resets.

## Contributing

Include your macOS version, provider and version, launch mode and steps to reproduce the issue. When changing an integration, update the capability table and cover supported and rejected combinations in [tests/providers.rs](tests/providers.rs). See [tests/sessions.rs](tests/sessions.rs) for persistence, external session and proxy tests.
