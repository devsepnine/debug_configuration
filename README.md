# Run/Debug Configuration Manager

**English** · [한국어](README_KR.md) · [日本語](README_JA.md)

A Run/Debug configuration management tool.
Built with Rust and the iced GUI framework, this cross-platform desktop application allows you to save and manage multiple program execution configurations.

![Preview](static/preview.gif)

## Download

Grab the latest pre-built binary for your platform from the [Releases page](https://github.com/devsepnine/debug_configuration/releases/latest), or use the direct links below:

| Platform | File |
|---|---|
| Windows x64 | [`run_config_manager-windows-x64.msi`](https://github.com/devsepnine/debug_configuration/releases/latest/download/run_config_manager-windows-x64.msi) |
| macOS (Apple Silicon) | [`run_config_manager-macos-arm64.dmg`](https://github.com/devsepnine/debug_configuration/releases/latest/download/run_config_manager-macos-arm64.dmg) |
| macOS (Intel) | [`run_config_manager-macos-x64.dmg`](https://github.com/devsepnine/debug_configuration/releases/latest/download/run_config_manager-macos-x64.dmg) |
| Linux x64 | [`run_config_manager-linux-x64.tar.gz`](https://github.com/devsepnine/debug_configuration/releases/latest/download/run_config_manager-linux-x64.tar.gz) |
| SHA-256 checksums | [`checksums.txt`](https://github.com/devsepnine/debug_configuration/releases/latest/download/checksums.txt) |

> macOS users: the .app bundle is ad-hoc signed (no paid Apple Developer ID). On first launch, see the [macOS — First Launch](#macos--first-launch) section for how to allow it.

## Key Features

### Configuration Management
- Create, edit, clone, and delete run configurations
- Select configuration type (Application, Shell Script, Node, Kotlin, Spring Boot, Compound)
- Compound type runs several configurations together as one group
- Set command, arguments, and working directory
- Write inline Shell Script text in a multi-line editor (monospace font,
  Enter for new lines, bounded height with internal scrolling)
- Manage environment variables (add, edit, delete)
- Enable or disable each environment variable with the checkbox in the editor; disabled ones stay
  saved but are not passed to runs
- Reorder configurations with drag and drop
- Save configurations (versioned JSON format)
- Export selected configurations to a file / import from a file with selective merge

### Node Project Support
- Node-oriented commands supported (run, install, start, test, build, etc.)
- Auto-detect Node Runtime (system PATH, nvm, nvm-windows)
- Auto-scan package.json and parse scripts
- Select or auto-detect package manager (npm, yarn, pnpm, bun)
- Async initialization for fast app startup

### Kotlin Support
- Run Kotlin/JVM apps through `java` — Main class or JAR launch mode
- Click the refresh button next to **Main Class** to scan `.kt`/`.java` sources for main functions (top-level Kotlin `fun main`, Java `public static void main`; test sources, build output and hidden directories are skipped). Kotlin file classes follow the compiler rule (`Main.kt` -> `MainKt`, or the `@file:JvmName` name); Java class names are assumed to match the file name; `@JvmStatic` mains inside objects and `.kts` scripts are not detected
- Click the refresh button next to **JAR Path** to list JARs in `build/libs` and `target`, excluding `-plain`, `-sources`, `-javadoc`, `-tests` and `original-` artifacts
- A single result fills an empty field automatically; several results appear as a dropdown you can still type over. Classpath and dependencies are never detected
- Set VM options (e.g., `-Xmx2g`) and program arguments
- Auto-detect JDKs (JAVA_HOME, SDKMAN, standard macOS/Linux/Windows locations) with manual override

### Spring Boot Support
- Run Spring Boot apps with Auto / Gradle (`bootRun`) / Maven (`spring-boot:run`) / JAR build tools
- Auto detects, in the working directory, `gradlew` > `mvnw` > `build.gradle(.kts)`/`settings.gradle(.kts)` > `pom.xml` (never falls back to JAR); the wrapper is looked up in the working directory and up to 3 ancestor directories
- An invalid working directory with Auto is reported without the command banner
- Multi-module builds: set **Module** to run one module only. Gradle takes a project path (`:app`, `:services:api`, or `app/api`) and runs `:app:bootRun`; Maven takes a `-pl` value (`app/api` or `:artifactId`). An unqualified `bootRun` at a multi-module root runs in every module and fails on modules without a main class
- Click the refresh button next to **Module** to detect modules: it scans `src/main` for `@SpringBootApplication` (skipping `build`, `target`, hidden and dependency directories, without following symlinks), fills the field when exactly one module is found and it is empty, and otherwise lists the candidates in a dropdown. A custom Gradle `projectDir` mapping can make the detected path wrong
- Maven runs `-pl <module> spring-boot:run` without `-am`, so sibling modules must already be installed (`mvn install`); allowed characters are letters, digits, `_ . - : /` (no `::`, `//`, `..`, or a leading `/` or `-`)
- Set Spring profiles (letters, digits, `_ . , -` only), VM options, and program arguments
- Pick a JDK (auto-detected list or manual path); it is applied as `JAVA_HOME` for Gradle/Maven
- Gradle passes VM options via `JAVA_TOOL_OPTIONS`; an already-running Gradle daemon may ignore it, and "Picked up JAVA_TOOL_OPTIONS" appears in the output
- Program arguments are passed raw to the shell in JAR mode, but as one quoted option value for Gradle/Maven
- A `JAVA_HOME` you set in environment variables wins over the one derived from the selected JDK
- Note: saved configuration files now use format version 2, so older app versions show a "newer version" message and won't open them

### Execution Session Management
- Run multiple sessions simultaneously
- Real terminal execution everywhere: PTY on macOS/Linux, ConPTY on
  Windows 10 1809+ — programs detect a real console, so colors, progress
  bars, and interactive prompts behave as in a real shell (viewport-aware
  resize; `TERM=xterm-256color` on unix)
- Live single-line progress bars (carriage-return redraws render in place;
  backspace erases)
- stdin input bar per session (toggle button or Cmd+I): answer prompts and
  feed REPLs — the terminal echoes input naturally; on the legacy Windows
  pipe fallback (pre-1809) the app echoes locally. Submitted lines are kept
  in a per-session history (recall with ArrowUp/ArrowDown), the ^C
  button — or Ctrl+C while the input is focused — sends an interrupt to the
  running process, and ^D / Ctrl+D sends EOF (ends REPLs and stdin readers)
- Real-time output display (ANSI color support; OSC/DCS control sequences
  are filtered out)
- Rerun, stop, remove, and hide sessions from a workspace
- Status badge on finished sessions (success, failed exit code, run duration)
- Finished sessions dim slightly so still-running panes stand out at a glance
- Desktop notification when a run finishes while the window is unfocused
- Bulk actions: Stop All, Rerun All, Rerun Failed
- Persistent session list with workspace-aware open state
- Running sessions stay at the top of the session list; ended ones move
  below a divider that counts them
- Workspace tab system
  - Keep at least one workspace tab available
  - Add, close, and rename workspaces
  - Open sessions into the selected workspace from the session list
- Pane-based workspace layout
  - Split panes with the iced pane grid
  - Drag and drop pane rearrangement
  - Resize panes
  - Maximize and restore panes when multiple panes are open
  - Compact overflow (⋯) menu on narrow panes, opening independently per pane

### Output Search and Export
- Search output (Ctrl+F): case-insensitive substring or regex
- Match-line highlighting with next/previous navigation and a match count
- Filter mode to show only matching lines
- Export the full session output to a text/log file

### UI Features
- Catppuccin Mocha theme
- Bundled JetBrainsMonoHangul Nerd Font Mono for the UI and terminal
- Terminal-style output
- Custom window title bar and rounded window chrome
- Unified icon button styling across toolbar, sessions, and panes
- Open URLs in browser on click
- Clipboard copy support
- Auto-scroll functionality

## Screenshots

### Configuration Management Screen
![Configuration Management](static/config.png)

### Execution Sessions Screen
![Execution Sessions](static/session.png)

## Installation and Running

### Requirements
- Rust 1.85 or higher
- Cargo

### Build
```bash
cargo build --release
```

### Run
```bash
cargo run --release
```

### Linux runtime dependencies
On Linux the app relies on a few desktop services at runtime. They are present on a normal desktop session but may be missing on minimal/headless setups, in which case the related feature degrades silently:

- **File dialogs** (open / save / export output) use the XDG Desktop Portal over D-Bus — install and run `xdg-desktop-portal` plus a backend (`xdg-desktop-portal-gtk`, `-kde`, or `-hyprland`).
- **Desktop notifications** need a running notification daemon implementing `org.freedesktop.Notifications` (GNOME/KDE provide one; otherwise `dunst` / `mako`).
- **Opening URLs** uses `xdg-open` from `xdg-utils`.
- **Rendering** uses wgpu (Vulkan/GL); a working GPU driver (Mesa) is recommended (a tiny-skia software path is the fallback).

Build-time system libraries (for compiling from source) are listed in the CI workflow: `libfontconfig1-dev`, `libwayland-dev`, `libx11-xcb-dev`, `libxkbcommon-dev`, `pkg-config`.

### Platform Check
The project is intended to run on Windows, macOS, and Linux.

The following compile checks have been verified:
```bash
cargo check --target x86_64-pc-windows-msvc
cargo check --target x86_64-unknown-linux-gnu
cargo check --target x86_64-apple-darwin
cargo check --target aarch64-apple-darwin
```

Runtime behavior that depends on the OS compositor, such as transparent rounded window corners, should still be visually checked on each platform.

### Automated Release
GitHub Actions runs CI checks on pull requests and on pushes to `develop` and `release/**` branches.
Release artifacts are built for four platforms:
- Windows x64 — MSI installer
- Linux x64 — tarball with a desktop entry, icon, and install script
- macOS x64 — DMG disk image
- macOS arm64 — DMG disk image

To install a Linux release archive:
```bash
tar -xzf run_config_manager-linux-x64.tar.gz
cd run_config_manager-linux-x64
./install-linux.sh
```

#### Automatic release (recommended)
Push a `release/vX.Y.Z` branch to trigger an automatic build and a draft GitHub Release:
```bash
git checkout -b release/v0.2.0 develop
# update Cargo.toml version, finalize any last touches
git push -u origin release/v0.2.0
```
The workflow validates the version format (`vX.Y.Z` or `vX.Y.Z-suffix`), builds all four platforms, attaches a `checksums.txt`, and uploads them to a draft release.
Review the draft on the GitHub Releases page and click **Publish release** to make it public — the tag is created at the branch tip on publish.
Then merge `release/v0.2.0` back into `develop`.

#### Manual release (fallback)
If a tag already exists or you need to bypass the branch flow, push the tag first and then run the `Release` workflow manually from the GitHub Actions tab:
```bash
git tag v0.2.0 <commit>
git push origin v0.2.0
```

Either path stops if a release with the same tag already exists.
Run the `Checksum` workflow only when checksums need to be regenerated for an existing release.

### macOS — First Launch

The .app bundle is ad-hoc signed (no paid Apple Developer ID). On first launch macOS may show one of:
- `Apple could not verify "RunConfigManager" is free of malware...` (macOS 14+)
- `"RunConfigManager" is damaged and can't be opened` (when the quarantine attribute is active)

![macOS Gatekeeper dialog](static/done.png)

Two ways to allow it:

**Option 1 — System Settings (recommended)**
1. Click `Done` on the dialog to dismiss it.
2. Open **System Settings → Privacy & Security**.
3. Scroll to the Security section; you should see `"RunConfigManager" was blocked` with an **Open Anyway** button.

   ![Privacy & Security – Open Anyway](static/openanyway.png)

4. Click **Open Anyway** and authenticate with Touch ID or your password.
5. Launch RunConfigManager again — it will run from then on.

**Option 2 — Terminal (one shot)**
```bash
xattr -dr com.apple.quarantine /Applications/RunConfigManager.app
open /Applications/RunConfigManager.app
```

This removes the `com.apple.quarantine` attribute that triggers the Gatekeeper check, so the app launches directly without the dialog.

## How to Use

### 1. Create Configuration
1. Click the `Add` button in the `Configurations` tab
2. Set configuration name, type, command, etc.
3. Add environment variables if needed
4. Save with the `Save` button

### 2. Run Program
1. Select the configuration to run
2. Click the `Run` button or the play button in the configuration list
3. Automatically switches to the `Sessions` tab to view execution results

### 3. Pane Management
- **Open Session**: Click a session in the left session list to open it in the selected workspace
- **Hide Session**: Click the close button in a pane to remove it from the workspace without removing the running session
- **Stop/Remove Session**: Use the session list actions to stop or remove a session
- **Remove Ended Sessions**: Use the trash button in the Sessions header to remove every ended session
- **Move Pane**: Drag the pane header to rearrange panes
- **Resize Pane**: Drag the pane border to resize
- **Maximize Pane**: Use the pane maximize button when the workspace has more than one pane

### 4. Open/Save Configurations
- **Open**: Open a JSON configuration file and replace the current configurations
- **Save**: Save configurations to the current file, or choose a file when no path is set

## AI Integration (MCP)

The app can host a local MCP server so an external AI agent (Claude Code and other MCP
clients) can list configurations, run them, read session output and edit configurations.
The app never calls an LLM itself.

The defaults are off and read-only — nothing listens until you turn it on.

1. `Settings` → `AI (MCP)` → `Enable local MCP server`, choose a `Permission` tier, `Apply`.
2. Expand `Client connection guide`, copy the command for your client, and paste it into
   your terminal. Both commands include the real token. The Codex command registers
   the server and saves its authorization header in one paste.

Claude Code:

```bash
claude mcp add --transport http rundebugconfig http://127.0.0.1:47355/mcp \
  -H "Authorization: Bearer <token>"
```

Codex on macOS / Linux using zsh or bash:

```bash
codex mcp add rundebugconfig --url http://127.0.0.1:47355/mcp &&
printf '\n%s\n%s\n' '[mcp_servers.rundebugconfig.http_headers]' \
  'Authorization = "Bearer <token>"' >> "${CODEX_HOME:-$HOME/.codex}/config.toml"
```

The copied command already contains your token; the screen masks it. On Windows, Copy
provides a PowerShell command. Restart Codex and check `rundebugconfig` with `/mcp`.
The token is stored in plain text in `~/.codex/config.toml`, or under `CODEX_HOME`
if set, so new terminals need no token environment variable. Other settings are preserved;
the `rundebugconfig` entry is replaced. Copy and run the updated command after changing
the port or regenerating the token. See the [connection steps](docs/MCP.md#클라이언트-등록).

| Tier | Tools |
|---|---|
| `Read only` (default) | list/get configurations, list sessions, read and search session output |
| `Execute` | + run, stop, rerun, send one line to stdin |
| `Edit` | + create, update, delete configurations |

- Loopback only (`127.0.0.1`), bearer token required, non-loopback `Origin` rejected
- The server token lives in `~/.run_config_mcp_token` (`0600` on unix) and never in the app settings
  file. On Windows it relies on the user-profile ACL
- Pasting the registration command into a shell leaves the token in shell history — clear
  that line, or regenerate the token afterwards (the refresh button on the `Token` row) to
  invalidate it
- Environment variable values are masked as `<hidden>` unless you enable
  `Expose environment variable values`
- `Execute` is arbitrary command execution and `Edit` changes saved data with no
  confirmation dialog. Raise the tier only as far as you need it
- Every mutating call is stamped into the app's status bar with an `[MCP]` prefix

Full reference — tool-by-tool behavior, retry semantics (`request_id`), input limits and
error codes: [docs/MCP.md](docs/MCP.md) (Korean).

## Data Storage Location

Configuration files are automatically saved in the OS-specific settings directory:
- **Linux**: `~/.config/run_config_manager/configs.json`
- **macOS**: `~/Library/Application Support/run_config_manager/configs.json`
- **Windows**: `%APPDATA%\run_config_manager\configs.json`

## Known Limitations

- **Full-screen TUI apps are out of scope**: the terminal is a line-scrollback
  renderer, not a screen grid — `vim`, `htop`, `less` and other alt-screen
  programs will render garbage (the app stays responsive; use Stop to recover).
  Interactive line-based prompts (`python`'s `input()`, `read`, REPLs) work.
  Tabs render literally (no column-stop expansion).
- **Windows specifics**: ConPTY delivers an already-rendered VT stream and the
  app shows it as line scrollback — cursor-heavy editing is approximated per
  line (backspace erases, carriage return rewrites the line). Pane resizes are
  not propagated to a running session's console (ConPTY answers a live resize
  with a full-screen repaint that would duplicate output in scrollback); the
  new size applies from the next run/rerun. New sessions spawn at the most
  recently observed pane size (120×40 before any pane has been measured) — if
  that guess misses, the mismatch also persists until the next run/rerun. Stop uses
  `taskkill /T /F`: processes are killed hard, typically reporting exit code 1
  (a rare 259/STILL_ACTIVE can surface during teardown races). After the child
  exits, a grandchild that stays silent for ~300ms has any later output cut
  off (unix keeps streaming until true EOF). On Windows before 10 1809 (no
  ConPTY) the app falls back to pipes — no colors/progress bars, input echoes
  locally, interrupts (^C) cannot be delivered, and a banner marks the
  session; the old note about a PowerShell cmdlet prompting unexpectedly
  (appearing to hang — press Stop) applies to this fallback only.
- **Ctrl+C in the stdin bar means interrupt**: while a session's stdin input
  is focused, Ctrl+C always sends an interrupt to the process; on
  Windows/Linux, if the input has an active selection, the text is also
  copied. Copying from the output area and macOS Cmd+C are unaffected.
- **Ctrl+D sends EOF**: like a real terminal it takes effect at the start of
  a line — an unsubmitted draft in the stdin bar is not sent first (press
  Enter, then Ctrl+D). On Windows the console EOF sequence (Ctrl+Z+Enter) is
  delivered under the hood; the legacy pipe fallback closes the stdin handle
  instead.
- On macOS/Linux, `sh -l` plus a real tty means shell profiles may print
  banners into the session output.

## Shutdown Handling

The application automatically cleans up all running processes on exit:
1. Drop trait executes on Ctrl+C or window close
2. Unix: immediate SIGKILL to each session's process group (no grace window —
   a graceful SIGTERM-then-wait is what the Stop button does; blocking the
   closing UI thread for it would freeze the window)
3. Windows: `taskkill /T /F` immediately — ConPTY offers no graceful signal
   path, so the tree is force-killed

## License

This project is licensed under the GNU General Public License v3.0. See [LICENSE](LICENSE) for details.

On Linux, run `run_config_manager --font-licenses` to print the copyright notices and licenses for the bundled font.
