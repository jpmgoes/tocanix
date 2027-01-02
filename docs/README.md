<p align="center">
  <img src="logo.png" width="84" height="84" alt="Tocanix">
</p>

<h1 align="center">Tocanix user guide</h1>

<p align="center"><strong>English</strong> &nbsp;·&nbsp; <a href="guia.md">Português (Brasil)</a></p>

[README](../README.md) · [Monitor](#monitor-and-tab-grid) · [Providers](#providers) · [CLI logs](#cli-logs) · [Terminal sessions](#terminal-sessions) · [Proxy](#proxy) · [Troubleshooting](#troubleshooting)

Some screenshots show the Portuguese interface or the former name, Camoufox App. Use `tocanix` for the application and `camoufox-cli` for the provider. To follow the English button labels, choose **🇺🇸 English (US)** from the flag menu in the sidebar.

## Getting started

Double-click **Tocanix.app**. On first launch, the app creates three editable profiles. Each starts with fresh browser data.

1. Click **New profile** and choose a name, color and browser.
2. Choose a launch mode. Optionally set the start page and proxy.
3. Click **Save and open**. Return to **All profiles** to open another one. The first stays active.
4. Click a session in the sidebar or use **⌘1** through **⌘9** to switch.
5. Click **Stop** to end a profile’s session. The settings button next to **Open** lets you change its browser and mode while stopped.

| Shortcut | Action |
| --- | --- |
| ⌘N | Create a profile |
| ⌘F | Focus the library search field |
| ⌘T and ⌘W | Open a tab and close the current tab |
| ⌘⇧T | Reopen the last closed web address |
| ⌃Tab and ⌃⇧Tab | Switch to the next or previous tab |
| ⌘[ and ⌘] | Go back or forward |
| ⌘R | Reload the page |
| ⌘L | Edit the address in the browser panel |
| ⌘1 through ⌘9 | Select one of the first nine active sessions |
| ⌘J | Show or hide logs |
| ⌘G | Switch between the tab strip and grid and save the choice |
| ⇧⌘M | Open the profile monitor |
| Esc | Close logs or return from a thumbnail to its grid |
| ⌘Q | Quit Tocanix |

Use **App sounds** above **Appearance** in the sidebar to mute interface sounds across restarts. Rust generates seven sounds for clicks, button presses, panel changes, session starts and stops, confirmations and alerts. macOS plays them locally. Page audio has its own controls.

Each profile and browser pair has a separate directory. Switch back to a previous browser to resume using its data. Separate profiles do not provide the isolation of separate macOS accounts.

| Mode | Behavior |
| --- | --- |
| Embedded | Starts without an external window. An interactive preview supports clicks, typing, scrolling, navigation and tab switching. |
| Window | Opens the native browser window. Best for video, drag and drop, extensions, system dialogs and extended typing. |
| Headless | Runs in the background. Click **View** to connect the interactive panel without restarting the browser. |

## Tags

In **New profile** or **Edit profile**, type a tag and press **Enter** or click **Add**. Separate multiple tags with commas. Click **×** to remove one, then click **Save**. Library search includes tags. A profile accepts up to 12 tags of 48 characters each. Tocanix treats `SPK` and `spk` as the same tag and keeps the first spelling.

### Filter profiles by tag

Click **Tags** next to library search or in the **Monitor** header. Each selection updates the list immediately. Selecting **Crash** and **SPK** shows profiles with either tag or both, once per profile. Choose **Untagged** to include profiles with no tags.

- Type to find a tag. Use ↑ and ↓ to move and **Enter** to toggle a selection. **Esc** or **Done** closes the menu and keeps your choices. Selected tags appear first when you reopen it.
- Counts reflect the library when the menu opened. The library counts all profiles and the monitor counts active ones. Search and the current library section further narrow the results.
- Selections follow you between the library and monitor. **Clear filter** clears only the tag selection. Saving a profile, switching servers or restarting Tocanix also resets it.

![Profile tags including Crash, SPK and Pesquisa](Tags.png)

Legacy groups appear as tags. For imported profiles with group Crash and note spk, the editor also shows SPK as a tag. Other notes remain separate. Reading these profiles leaves the original files intact until you save an edit.

## Profiles from Terminal

`tocanix profile create` adds a library entry even when the window is closed. `camoufox-cli open` starts a provider session that appears under **From Terminal** while active.

From the project root, `./tocanix` runs the executable in the local `Tocanix.app` bundle if present. Rebuild it with `./bundle.sh` after code changes. Without that bundle, the script uses Cargo. For an installed DMG, use `/Applications/Tocanix.app/Contents/MacOS/tocanix` in place of `./tocanix`. Run the app and agent under the same user and data directory. Set `TOCANIX_HOME` to select a separate library.

| `profile create` flag | Usage |
| --- | --- |
| `--name` | Required. A unique name containing 1 to 48 characters. |
| `--engine` | Defaults to `camoufox`. Also accepts `chrome`, `firefox`, `browser-use`, `crawl4ai`, `obscura`, `cloakbrowser` and `skyvern`. |
| `--mode` | `inside` by default, or `window` or `headless`. |
| `--layout` | `tabs` by default. Choose `grid` to start with thumbnails. |
| `--color` | Six hexadecimal digits, for example `'#7254FF'`. Omit to use the palette. |
| `--tags` | Comma-separated tags such as `"QA,Research"`. Output includes the `tags` field. |
| `--group` and `--note` | Searchable group and note, limited to 48 and 240 characters respectively. |
| `--url` | An HTTP or HTTPS start page. Defaults to a blank page. |
| `--proxy` | HTTP, HTTPS, SOCKS5 or `pending` to block launch until configured. Omit for a direct connection. |
| `--flags` | One string of supported provider options, for example `'--locale en-US'`. |

`profile list` returns `profiles` and `profile create` returns `profile`. Read `id` for the stable identifier, `running` for session status, `layout` for the view and `connection` for the protocol. Responses omit the proxy address, notes, flags and start page. Keep secrets out of arguments and profile names. Creation validates the configuration. The connection check runs at launch.

The app locks writes and atomically replaces the file. An open editor keeps its draft during refresh. If another window changed the same profile, reopen the editor before saving.

## Per-tab control

Start a saved profile in **Embedded** or **Headless** mode and press **⌘G** for the grid. Restart sessions that predate the 0.10 adapter. Run `./tocanix profile list` and find the profile’s `id` with `running` set to `true`.

1. Set `profile` to that ID. Run `./tocanix agent "$profile" tabs` for `tab`, `index` and `active`. Use `./tocanix agent "$profile" new` to create a tab and get its `tab` ID.
2. Give each agent a separate tab with a nonempty ID, a name of up to 24 characters and a HEX color. IDs apply to the current session. List tabs again after closing a tab or restarting the browser.
3. Use `./tocanix agent PROFILE TAB NAME COLOR ACTION [arguments]`. Check the page title before acting. Replace the sample IDs and use the center of the search field reported by `inspect`.

```sh
profile='cf-0123456789abcdef'
tab='1'
luna() {
  ./tocanix agent "$profile" "$tab" Luna '#BC70FF' "$@"
}
luna open https://www.wikipedia.org/
luna inspect
# Only use these coordinates if search returned [611,491].
luna move 611 491
luna click 611 491
luna type Nebula
luna press Enter
luna inspect
luna scroll 240
luna release
```

| Action | Result |
| --- | --- |
| `inspect` | Returns the title, width, height and `search`, which contains the center of a recognized search field or `null`. |
| `open URL` | Navigates the selected tab after checking the proxy. |
| `move X Y` and `click X Y` | Use whole page pixels from the top left. Use the size reported by `inspect` regardless of thumbnail size. |
| `type TEXT` and `press KEY` | Type up to 256 characters per call or send a key. Special character support varies by provider. |
| `scroll N` | Scroll by a value from −4000 to 4000. Negative values scroll up. |
| `release` | Remove the agent marker and keep the session open. |

The marker follows the last agent to act on a tab and disappears after 30 seconds of inactivity. It identifies an agent visually without locking the tab. Direct calls to third-party CLIs do not send names or colors to Tocanix. The cursor channel carries position, action and identity and excludes typed text. Keep credentials out of commands because shell history may retain arguments. Press **⌘J** to follow operations.

## Local server or VPS

![Server selection and SSH connection test](Servidor.png)

**Local** runs the bundled server. For a VPS, create a dedicated account with SSH key access, verify the host identity on the Mac and use the same code version as the client. Install Rust, Node.js and browser system dependencies on the server. Run these commands in the project directory to prepare Firefox.

```sh
npm ci
npm run firefox
cargo build --locked --no-default-features --features server --bin tocanix-server
./target/debug/tocanix-server --version
```

Keep the project directory and `node_modules` on the server. Ensure Node is on the user’s PATH in a noninteractive SSH session. Under **Server → VPS · SSH**, enter `user@host` or a `~/.ssh/config` alias. Configure custom ports and keys in the alias. Enter `tocanix-server` if it is on the PATH, or an absolute path without spaces such as `/opt/tocanix/target/debug/tocanix-server`.

**Test** checks the server version and library access. First access may initialize the library. **Connect** saves the selection to `desktop-server.json` on the Mac. Choose **Local → Connect** to return. Existing sessions stay on the machine where they started. Profiles, proxies, installations and browser data stay on each machine. The default Linux directory is `~/.local/share/tocanix`.

Tocanix starts the service over SSH with host key verification and no password prompts. No separate application port is required. Use a trusted host because it has access to remote session data. On a VPS without a desktop, choose **Embedded** or **Headless**. Provider availability depends on the platform and installed dependencies. Tests covered local SSH on macOS. Deployment on an external Linux VPS remains unverified.

Terminal commands use the local library by default, even when the UI is connected to a VPS. Place `--remote` before the command to use the selected VPS, as in `./tocanix --remote profile list` or `./tocanix --remote agent "$profile" tabs`. Both fail if no VPS is selected.

## Colors

Click the palette button in **New profile** or **Edit profile**. Choose a hue on the strip and drag in the square for saturation and brightness, or enter six HEX digits. Click **Apply** or press Enter to update the draft. Esc cancels the preview. Click **Save** to commit the profile. Choose any preset swatch to return to the default palette.

## Embedded browsing

**View** connects to the current session. Click **+** for a new tab with the address field focused. The expand icon next to **Go** hides or shows the library. Click a tab title to switch or **×** to close it. Closing the last tab leaves a blank page in the active profile. Click **Stop** in the library to end the session.

**⌘⇧T** reopens only the HTTP or HTTPS address. Form contents and browsing history are not restored. The panel keeps up to 12 closed addresses until you leave it.

The pointer changes shape over links and text fields. Playwright adapters forward mouse movement, press and release. For Camoufox CLI, the panel queries the element under the pointer and sends a movement event to the page. Some hover effects and dragging gestures require the native window.

Chrome and CloakBrowser try streaming frames over CDP and can fall back to screenshots. Other adapters take successive screenshots. Previews may lag. After updating Tocanix, restart active profiles to load the new adapter.

The tab strip shows site icons as they become available. A globe appears while an icon loads or if the browser cannot provide one. In a managed, embedded Camoufox profile, choose **Add shortcut** on a new tab, enter a name and a web address, then save. Each profile keeps its own shortcuts.

Click inside the page to use **⌘A**, **⌘C**, **⌘X** and **⌘V**. Paste accepts up to 1 MiB of plain text. Copy and cut skip password fields.

### Extensions

For local Camoufox, Firefox and Chrome profiles, **Manage extensions in the embedded browser** is on by default. You can change it in the profile editor. Click the puzzle button to open an installed extension or choose **Manage** to enable or disable extensions. If installation requires a browser prompt, use **Window** mode to install from the store, then return to **Embedded**.

Bitwarden is optional. Install it separately in each profile where you need it. Enable form suggestions in Bitwarden's autofill settings. When Tocanix displays a Bitwarden passkey prompt, check the site and account before confirming. Press **Esc** to return to the tab.

## Monitor and tab grid

Click the four-square icon next to **+**. Each thumbnail shows one tab with its domain and title above the page. Expand to hide the sidebar or click **×** to close a tab. Click a thumbnail to interact and press **Esc** to return. The two-rectangle icon restores the tab strip. The server saves the choice even while the profile runs. Unsaved external sessions keep the choice only until Tocanix quits.

![Google, YouTube, GPUI and Wikipedia in four tabs of a temporary profile](Abas.png)

**Monitor** tracks running profiles and detected Terminal sessions. Click a profile name to open its default layout or a thumbnail to enter that tab. **Esc** returns to the monitor. In tab strip mode, the card shows the page selected in Tocanix. It can differ from the native window’s foreground tab.

- Scroll over a profile’s tabs to see more rows. At the end of the nested grid, continue scrolling to move between profiles. You can also scroll over card headers.
- The monitor requests new images only for visible previews, including nested grids. An outstanding capture may finish after scrolling. Returning to a preview requests a fresh image. Hidden sessions stay active.
- The grid schedules up to four captures in parallel, prioritizing the longest wait. With four or fewer visible pages, frames can reach 1024 × 640 pixels. Otherwise, the limit is 560 × 350. A failed capture marks the last received image as stale. Leaving the grid releases images without recording them to disk.
- Tocanix polls for opened and closed tabs. Embedded and headless Camoufox sessions automatically assign IDs to tabs opened by links. In native windows and external CLI sessions, click an unidentified tab once to connect it. This avoids unexpected focus changes. Restart profiles still using adapters older than 0.8 to enable per-tab capture.
- Disconnected sessions leave the grid. In a local macOS test, headless Chrome 159 received SIGTERM after about 30 seconds, including in a standalone Playwright run. The source of the signal remains unknown. Camoufox and Firefox kept their previews active during the longer test.

## Appearance

Panel and theme transitions combine motion and opacity with blur on the illustration and incoming preview. All three themes use the system font with kerning. Paper also uses Iowan Old Style for headings. Tocanix generates its pixel art in Rust.

## Language

![Language selector in the profile editor with two Playwright flags selected](Controles.png)

Choose **🇺🇸 English (US)** or **🇧🇷 Português (BR)** in the sidebar. Fields, buttons, tooltips and new messages update immediately. Existing log lines retain their original language. The browser’s `--locale` setting is independent of the interface language.

## Providers

![Provider versions, capabilities and options](providers.png)

Hover over the information icon on a provider to see when to use it. The same tip appears under **New profile**.

Open **Providers** in the sidebar. The first visit checks npm, PyPI and GitHub Releases. Click **Check versions** to refresh. Versions refer to integration packages or, for Obscura, the binary. Chrome on your Mac and browsers downloaded by vendors have their own versions.

- **Download** prepares a private copy. **Update** installs the latest stable version, even if that means reinstalling the same version. The previous package remains active until the new copy passes validation. Follow progress in **CLI logs** and keep the app open until installation finishes.
- **Remove** asks for confirmation and preserves data and flags. It deletes a managed copy. For an original Terminal or bundled installation, it disables the integration. **Use original** enables it again. Global packages, shared vendor caches, licenses and system Chrome stay intact.
- Stop the provider’s sessions before changing its package. Each provider uses a different data directory. Save reusable options in the provider defaults. Switching providers in the editor clears profile-specific flags.
- Under **Launch defaults**, click **Example**, edit the options and click **Save**. Use **Clear** then **Save** to restore vendor defaults. Set **Profile flags** in the editor to override individual options. **Manage** opens the catalog and the back arrow returns to your draft.
- Click a **+** flag to insert its example value. Edit it in the field above. **✓** marks active options. Click again to remove that option. Hover to see accepted values.
- Use the listed names and values with `--name value` or `--name=value`. Tocanix converts them to arguments or SDK parameters without running shell commands. IDs, directories, proxies and window modes have dedicated controls.

| Package | Local engine and limits | Supported flags |
| --- | --- | --- |
| [Camoufox CLI](https://github.com/Bin-Huang/camoufox-cli) | Modified Firefox. Detects external sessions via sockets. The installer can clone a matching local engine. | `--timeout` in seconds, `--locale` |
| [Playwright Core](https://github.com/microsoft/playwright) | One package controls installed Chrome and Playwright Firefox. | `--locale`, `--slow-mo`, `--color-scheme` |
| [Browser Use](https://github.com/browser-use/browser-use) | Local Chrome through LocalBrowser. No proxy support in this adapter. | `--viewport`, `--slow-mo` |
| [Crawl4AI](https://github.com/unclecode/crawl4ai) | Dedicated Chromium through BrowserManager with a persistent context. | `--viewport`, `--accept-downloads` |
| [Obscura](https://github.com/h4ckf0r0day/obscura) | Local CDP server. Headless or experimental embedded preview. No native window. Tocanix checks the release file’s SHA-256. | `--max-connections`, `--quiet` |
| [CloakBrowser](https://github.com/CloakHQ/CloakBrowser) | Node SDK. Click **Copy login** and run the command in Terminal for vendor activation. Chromium downloads on first authorized launch. | `--locale`, `--slow-mo` |
| [Skyvern](https://github.com/Skyvern-AI/skyvern) | Local Chrome through the Python launcher. No proxy support in this adapter. | `--profile-directory`, `--slow-mo` |

Integrations use sessions on the selected machine. Tocanix does not run AI tasks or purchase cloud sessions. A configured proxy blocks launch with Browser Use or Skyvern. Obscura may render pages differently from conventional browsers. CloakBrowser must accept the license even when Tocanix detects it.

On a new Mac installation, managed packages and defaults live in `~/Library/Application Support/Tocanix/providers/<package>/`. Python packages use separate uv environments. Each download creates a new folder. The `current.json` file selects the active installation. Existing profiles retain their original directories.

Buttons respond to hovering and pressing. Animated indicators show progress in the profile list, connection screen, browser panel, proxy tests and logs.

## CLI logs

Press **⌘J** or choose **CLI logs** to follow activity without leaving the current view.

- Newest operations appear first. Each entry shows time, source, profile, action, result and duration. **IPC** marks requests to a running local process.
- **CLI only** filters for Camoufox operations. **Pause** freezes the display. **Resume** refreshes it. **Copy** sends the filtered list to the clipboard.
- The panel holds up to 300 operations in memory until the app quits. It hides keystrokes, navigation URLs, proxy values and directories. For repeated captures it records preview startup and failures.
- The panel shows operations Tocanix performs. It detects external sessions starting and ending without reading shell history or intercepting commands from other programs.

## Terminal sessions

Every 1.25 seconds the local monitor checks Camoufox CLI sockets and PID files for the same Mac user. Try an unused session name in Terminal.

```sh
camoufox-cli --session my-research open about:blank
```

In **From Terminal**, click **View**. Changes in Terminal appear in the panel, and interactions in the panel affect the same session. Close this example from the original Terminal.

```sh
camoufox-cli --session my-research close
```

The Camoufox profile editor displays its CLI identifier for use while the session is running. External sessions with a matching ID appear under that profile. Discovery depends on the local protocol of npm CLI 0.8.0 and indicates that the session service is active. If you closed the window and the service is still running without a page, end the session before reopening it.

Quitting Tocanix leaves independent processes running. Use **Stop** before quitting to end them. By default the CLI started by the app has a 24-hour idle timeout. A connected panel periodically sends commands.

## Proxy

Compatible providers accept HTTP, HTTPS and SOCKS5 without credentials. Examples include `http://127.0.0.1:8080`, `https://proxy.example.org:443` and `socks5://127.0.0.1:1080`. Choose a protocol and enter `host:port` in the editor. Pasting a full URL selects the protocol automatically. Choose **Direct** for no proxy. The CLI takes the full address.

![Proxy protocol selector in a demo profile](Proxy.png)

Browser Use and Skyvern hide the selector, address field and test button. When switching a profile with a proxy or pending connection to either provider, click **Use direct connection** to confirm. To keep the proxy, choose a compatible provider before saving. Cancel to leave the original profile intact.

**Test** checks `https://example.com/` with TLS validation and an eight-second timeout. For SOCKS5, the proxy resolves the destination. For CLI compatibility, Tocanix starts a local HTTP adapter on a temporary port bound to `127.0.0.1` and tests the entire route before launch. The adapter follows the session socket and may remain active after the UI closes. Other local processes can reach the port during that time. A failed check blocks launch without falling back to a direct connection.

For SSH, use an already established dynamic [OpenSSH](https://man.openbsd.org/ssh.1#D) tunnel as a local SOCKS5 proxy. For example, if the tunnel listens at `127.0.0.1:1080`, enter `socks5://127.0.0.1:1080`. Tocanix does not manage SSH keys or accept `ssh://` directly.

The check also runs when the panel sends an address to a proxy-enabled profile. It does not continuously monitor requests. External sessions retain their original Terminal configuration. Tocanix cannot determine their proxy.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Tocanix cannot find Node.js | The DMG includes Node.js. For source builds, check `node --version` in Terminal. Tocanix searches `PATH`, asdf installations, `/opt/homebrew/bin` and `/usr/local/bin`. Restart the app after installing. |
| Playwright is available but Firefox will not open | For a source build, run `npm ci` and `npm run firefox` in the project root. For a managed installation, click **Update** in **Providers**. |
| Available versions are missing | Check access to npm, PyPI and GitHub. If GitHub rate limits requests, wait for the quota to reset before checking Obscura again. |
| An update is blocked | Stop all profiles using the integration. Playwright shares one package between Chrome and Firefox. |
| The proxy responds but launch is blocked | Check whether the proxy supports CONNECT to `example.com:443` without authentication. Review **CLI logs**. |
| A Terminal session remains active after closing the window | Close it from the CLI using its original session name. The process may still be running without a page. |

## File locations

A fresh Mac installation uses `~/Library/Application Support/Tocanix/`.

| Relative path | Contents |
| --- | --- |
| `profiles.json` | Profiles, language, theme and sound preference, saved by atomic replacement |
| `data/<id>/<browser>/` | Persistent data for each profile and browser pair |
| `providers/<package>/current.json` | Selected managed installation |
| `providers/<package>/options.txt` | Provider defaults |
| `providers/<package>/slot-<uuid>/` | Private installation files |

### Compatibility

Camoufox App is now Tocanix. The Camoufox CLI provider keeps its name and commands. The client is `tocanix` and the server is `tocanix-server`. SSH settings also accept the previous `camoufox-server` executable of the same version.

The client and server locate the library in this order.

1. The path in `TOCANIX_HOME` or, if unset, `CAMOUFOX_APP_HOME`.
2. The Tocanix folder on Mac or `~/.local/share/tocanix` on Linux, if it exists.
3. An existing legacy library at `~/Library/Application Support/Camoufox App/` or `~/.local/share/camoufox-app`. Data stays in place to preserve browser and Python environment paths.

On first launch without a library, Tocanix creates the new directory. If both directories exist, it uses the new one without merging data.

To test another library, set `TOCANIX_HOME` when starting the app from Terminal. Choose a short, dedicated directory. Tocanix restricts its permissions to the current user. External Camoufox discovery still uses sockets in `/tmp`.

## References

- [Camoufox usage](https://camoufox.com/python/usage/) and [camoufox-cli commands](https://github.com/Bin-Huang/camoufox-cli)
- [GPUI](https://gpui.rs/) and [GPUI Component](https://github.com/longbridge/gpui-component)
- [Linear’s interface design](https://linear.app/now/how-we-redesigned-the-linear-ui) for panel alignment and [Arc](https://arc.net/) for sidebar navigation.
