# Linux Monitor & Window Hotkeys — GNOME monitor and tiling shortcuts

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

Linux Monitor & Window Hotkeys is a GNOME monitor and tiling shortcuts extension for users
who move windows between displays, screen halves, and workspaces.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_monitor_window_hotkeys)](https://github.com/mikaeltorni/linux_monitor_window_hotkeys/commits/feat/super-up-only-tile)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_monitor_window_hotkeys)](https://github.com/mikaeltorni/linux_monitor_window_hotkeys/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_monitor_window_hotkeys)](https://github.com/mikaeltorni/linux_monitor_window_hotkeys/issues)

[Installation](#install) · [Options](#options) · [Component contract](#component-contract) · [Tests](#tests) · [MIT license](LICENSE.md)

## Quick start

Run as the desktop user with GNOME Shell and the listed build prerequisites.

Clone the repository and list its installer components:

```bash
git clone https://github.com/mikaeltorni/linux_monitor_window_hotkeys.git
cd linux_monitor_window_hotkeys
bash install.sh --list-components
```

Install the extension for the current desktop user and check the result:

```bash
bash install.sh --select monitor_window_hotkeys
bash install.sh --detect
```

The Ubuntu 24.04.5 GNOME 46 X11 workstation VM detected the installed extension and confirmed it was active.

The `monitor-window-hotkeys@local` GNOME Shell extension provides shortcuts to:

- **move the focused window to a numbered monitor** (up to 6 monitors; the first
  three ship defaults, the fourth is prompted/assignable),
- **tile the focused window to a screen half** (top / bottom / left / right), and
- a **D-Bus interface** (`TileRightHalf`, `TileLeftHalf`, …) used by the
  companion Ctrl+Back tiler service in
  [`linux_hotkey_setup`](https://github.com/mikaeltorni/linux_hotkey_setup) to
  trigger tiling without keybindings, and
- **Super+U send-mode**: hold Super+U, then a configured workspace key, then
  right-click a window to send it without switching workspaces. The key map is
  configured by `linux_workspaces_setup`. Releasing U or Super ends the mode;
  if a release event is missed, the input grab is also released when Super
  is no longer held, restoring the normal workspace shortcuts.

This is the single, cleanest home for the extension. Pointer-driven window drag
and resize live in
[`linux_hotkey_window_tools`](https://github.com/mikaeltorni/linux_hotkey_window_tools)
(`window-move-resize@local`); numbered switch/move accelerators stay in
`linux_hotkey_setup`. The same extension is no longer duplicated across those
repositories.

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11 — the workstation VM used for verification.
- GNOME Shell 45–50 (extension `metadata.json`); actions run through GNOME's own keybindings plus the bundled helper commands

## Repository dependencies

This repository installs and runs **standalone**.

- **Installer support:** the maintained MIT library is included in
  `.installer-support/`, with its license and verifiable source manifest.
  Framework discovery works offline without a private checkout or credentials.
  The package also provides the shared press-to-capture hotkey engine for the
  monitor-move accelerators.
- **Consumer (soft, runtime):** `linux_hotkey_setup`'s Ctrl+Back tiler service
  calls this extension's D-Bus tiling methods. When this extension is absent the
  tiler simply has nothing to drive; nothing here requires `linux_hotkey_setup`.

[Linux Workspaces Setup](https://github.com/mikaeltorni/linux_workspaces_setup) configures Super+U workspace mappings. [Ubuntu Hotkeys Setup](https://github.com/mikaeltorni/linux_hotkey_setup) owns numbered workspace shortcuts.

## Install

```bash
git clone https://github.com/mikaeltorni/linux_monitor_window_hotkeys.git
cd linux_monitor_window_hotkeys
bash install.sh
```

The installer is sudo-free (and also works through `sudo` for the clean-install
chain). It copies the extension into
`~/.local/share/gnome-shell/extensions/monitor-window-hotkeys@local`, compiles
its schema, applies its system bindings (removing conflicting GNOME WM / Tiling
Assistant defaults and setting the `<Super>` mouse-button modifier), and enables
the extension. Supports both X11 and Wayland; it does not skip X11.

If GNOME Shell has not picked up edited extension code, use the sanctioned
X11 `Alt+F2 r` reload, or log out and back in on Wayland.

### Options

Customize the four "move window to monitor N" accelerators non-interactively
with the `MWH_MOVE_1`..`MWH_MOVE_4` environment variables (friendly
`alt+super+x` syntax); on a terminal the installer prompts for each. The
half-screen tiling accelerators come from the extension's bundled schema
defaults.

| Action | Default accelerator |
|---|---|
| Move window to monitor 1 | `Alt+Super+X` |
| Move window to monitor 2 | `Alt+Super+Z` |
| Move window to monitor 3 | `Alt+Super+C` |
| Move window to monitor 4 | *(unset — assign your own)* |
| Tile top half | `Super+Up`, `Ctrl+Super+X` |
| Tile bottom half | `Ctrl+Super+W`, `Super+Down` |
| Tile left half | `Ctrl+Super+C` |
| Tile right half | `Super+Right` |

Among arrow keys, `Super+Up` and `Super+Down` tile by default (top and bottom
halves), and `Super+Right` tiles to the right half. `Ctrl+Super+Right` remains
available to Agent Command Center for terminal selection. The Ctrl+Back mouse
tiler in `linux_hotkey_setup` can also trigger right-half tiling via D-Bus.

Half-tiling also works from a maximized window. The extension restores it
before checking whether it can resize, then uses the monitor work area so
the panel stays visible.

### Full shortcut reference

All shortcuts live in the extension schema
`org.gnome.shell.extensions.monitor-window-hotkeys` (relocatable via
`gsettings --schemadir …/monitor-window-hotkeys@local/schemas`). Complete key
list with defaults:

| Key | Default | Action |
|---|---|---|
| `move-active-window-to-monitor-1` | `['<Alt><Super>X']` | Move to monitor 1 |
| `move-active-window-to-monitor-2` | `['<Alt><Super>Z']` | Move to monitor 2 |
| `move-active-window-to-monitor-3` | `['<Alt><Super>C']` | Move to monitor 3 |
| `move-active-window-to-monitor-4` … `-6` | `[]` | Move to monitors 4–6 (assign your own; D-Bus `MoveToMonitor4`–`6` always exist) |
| `tile-active-window-top-half` | `['<Super>Up', '<Control><Super>X']` | Tile top half |
| `tile-active-window-bottom-half` | `['<Control><Super>W', '<Super>Down']` | Tile bottom half |
| `tile-active-window-left-half` | `['<Control><Super>C', '<Super>Left']` | Tile left half |
| `tile-active-window-right-half` | `['<Super>Right']` | Tile right half |
| `send-window-to-workspace-mode` | `['<Super>U']` | Hold to enter send-mode |
| `send-mode-workspace-bindings` | `['1:<Super>Z', '2:<Super>X', '3:<Super>C', '4:<Super>A', '5:<Super>Q', '6:<Super>W', '7:<Super>E', '8:<Super>R']` | Workspace keys while in send-mode (set by `linux_workspaces_setup`) |
| `send-active-window-to-workspace-1` … `-8` | `['<Control><Shift><Super>Z' … '…R']` | Send without switching (Z X C A Q W E R) |

### Settings the installer changes on system schemas

`apply-system-bindings.sh` (deployed next to the extension) makes these
user-visible system changes:

- `org.gnome.shell enabled-extensions`: adds `monitor-window-hotkeys@local` **and** `tiling-assistant@ubuntu.com`.
- `org.gnome.shell disable-user-extensions` set to `false` (override with `DISABLE_USER_EXTENSIONS=off`).
- `org.gnome.desktop.wm.keybindings`: removes conflicting defaults — `minimize <Alt><Super>R`, `maximize <Super>Up`, `unmaximize <Super>Down`, `minimize <Super>Down`.
- `org.gnome.desktop.wm.preferences`: `mouse-button-modifier '<Super>'`, `resize-with-right-button true`.
- `org.gnome.shell.extensions.tiling-assistant`: `enable-tiling-popup false`, and its conflicting `tile-*` bindings removed.
- The extension's own keys are reset to schema defaults, then the captured monitor-move accelerators are written.

### D-Bus interface

Bus name `org.gnome.shell.extensions.MonitorWindowHotkeys`, object path
`/org/gnome/shell/extensions/monitor_window_hotkeys`. Methods:
`PerformWindowAction(windowId, action)`, `TileRightHalf`, `TileLeftHalf`,
`TileTopHalf`, `TileBottomHalf`, `MoveToMonitor1` … `MoveToMonitor6` (windowId
as decimal or hex X11 XID). Example:

```bash
busctl --user call org.gnome.shell.extensions.MonitorWindowHotkeys \
  /org/gnome/shell/extensions/monitor_window_hotkeys \
  org.gnome.shell.extensions.MonitorWindowHotkeys TileRightHalf
```

### Environment variables and helper

Environment variables owned by this repository (all prefixed `MWH_`). The
installer reads them from its own process environment; it never writes them
into the user's shell rc files, `/etc/environment`, or systemd units, so there
is nothing to overwrite on the target system.

| Variable | Default | Where read | Meaning |
| --- | --- | --- | --- |
| `MWH_MOVE_1`..`MWH_MOVE_N` | per-index defaults (friendly `alt+super+x` syntax; interactive capture on a TTY otherwise) | `lib/monitor_hotkeys.sh` via `isc_capture_hotkey "MWH_MOVE_${i}"`, documented in `install.sh`/`installer/components.sh` | Accelerator that moves the focused window to monitor N. |
| `MWH_MOVE_COUNT` | `4` | `lib/monitor_hotkeys.sh` (`${MWH_MOVE_COUNT:=4}`) | Number of monitor-move accelerators to configure. |
| `MWH_BIN` | repo `dist/gsettings-strv` | `lib/mwh_bin.sh` (`${MWH_BIN:-}`, exported) | Prebuilt helper binary override. |
| `MWH_RUST_IMAGE` | `rust:1.99.1-bookworm` | `scripts/build_gsettings_strv.sh` (`${MWH_RUST_IMAGE:-}`) | Container image for the build fallback. |
| `MWH_LOG_DIR` | repo `.log/` | `src/logging.rs` (`env::var("MWH_LOG_DIR")`) | Directory for the helper log; formerly `MONITOR_WINDOW_HOTKEYS_LOG_DIR`. |
| `MWH_INSTALL_LOG_DIR` | repo `.log/` | `lib/bash_logging.sh` (`${MWH_INSTALL_LOG_DIR:-}`) | Installer log directory. |
| `MWH_INSTALL_LOG_FILE` | `$MWH_INSTALL_LOG_DIR/install.log` | `lib/bash_logging.sh` (`${MWH_INSTALL_LOG_FILE:-}`) | Installer log file. |
| `MWH_REPO_DIR` | repo root | `lib/mwh_bin.sh` / `lib/monitor_hotkeys.sh` | Repository checkout used to locate `extension.js`, schemas and the build script. |
| `MWH_CURRENT` | empty | `src/gsettings_strv.rs` (`env::var("MWH_CURRENT")`), set by `lib/monitor_hotkeys.sh` and `apply-system-bindings.sh` | Existing string-array value passed to the `gsettings-strv` helper. |

`DISABLE_USER_EXTENSIONS` (`on`/`off`) is a stack-shared installer option also
read by `linux_automatic_window_tiling`, so it is intentionally left unchanged.
`MWH_FAKE_GSETTINGS_STATE` / `MWH_FAKE_GSETTINGS_LOG` in
`tests/test_apply_system_bindings.py` are test-only fixtures. The Rust helper
`gsettings-strv` (built by `scripts/build_gsettings_strv.sh`, deployed next to
`apply-system-bindings.sh`) edits string-array keys:
`MWH_CURRENT="['a']" gsettings-strv append|remove <value>`.

## Component contract

The installer implements the shared component framework contract used by the
master installer:

```bash
bash install.sh --list-components   # id<TAB>label<TAB>default (side-effect free)
bash install.sh --default           # install the default-on component set
bash install.sh --select monitor_window_hotkeys
bash install.sh --detect            # report installed/absent
bash install.sh --uninstall monitor_window_hotkeys
```

## Tests

```bash
cargo test
bash tests/test_build_target_dir.sh
python3 -m pytest tests/ -q
```

## Layout

```text
.
├── install.sh                         # standalone installer entry point
├── extension.js                       # GNOME Shell extension (monitor-move + tiling + D-Bus)
├── metadata.json
├── apply-system-bindings.sh           # deployed: reset keys, drop conflicts, enable
├── src/                               # Rust gsettings-strv helper (built to dist/)
├── schemas/…monitor-window-hotkeys.gschema.xml
├── lib/
│   ├── bash_logging.sh                # centralized best-effort install logging
│   └── monitor_hotkeys.sh             # install/configure/detect/uninstall library
├── installer/components.sh            # component manifest (one component)
├── installation_configs/{default,empty}.json
└── tests/
```

Scripted X11 placement can call `PerformWindowAction(windowId, action)` over the
existing D-Bus interface. It accepts decimal/hex XIDs and `MoveToMonitor1`–`6`
or `TileRightHalf`/`TileLeftHalf`/`TileTopHalf`/`TileBottomHalf`, without focusing,
raising, or switching workspaces. Invalid targets fail without touching another
window. Existing no-argument methods and interactive hotkeys retain their behavior.

## GNOME monitor and tiling shortcuts FAQ

### How do I move a window to another monitor?

Focus the window and press the accelerator assigned to the numbered display. Use the `MWH_MOVE_1` through `MWH_MOVE_4` settings to override the first four shortcuts.

### How do I send a window to a workspace without switching?

Hold Super+U, hold its configured workspace key, then right-click the target window. The workspace key map is configured by Linux Workspaces Setup.

### How can another tool trigger half-screen tiling?

Call this extension’s D-Bus tiling interface for the requested screen half. Ubuntu Hotkeys Setup uses that interface for the pointer-driven tiler.

### Does the installer support X11 and Wayland?

The GNOME Shell extension installer supports both session types. For new extension code, follow the session-specific activation instructions.

### How do I check the installed component?

Run `bash install.sh --detect` from the checkout. It reports whether `monitor_window_hotkeys` is installed.

## Installer lifecycle

Run these commands from this checkout. The component IDs printed by discovery
are the same IDs used by the terminal menu and programmatic actions.

| Command | Behavior |
| --- | --- |
| `bash install.sh` | Open component selection on a terminal; use the default/config selection otherwise. |
| `bash install.sh --help` | Show accepted options (`-h` is equivalent). |
| `bash install.sh --list-components` | Print component IDs, labels and defaults. |
| `bash install.sh --default` | Apply default-on components. |
| `bash install.sh --all` | Apply every component. |
| `bash install.sh --select ID,...` | Apply exactly the named components. |
| `bash install.sh --reconfigure ID,...` | Reapply those components through the same install operations. |
| `bash install.sh --uninstall ID,...` | Run the selected removal operations. |
| `bash install.sh --detect` | Print `ID<TAB>installed` or `ID<TAB>absent`. |
| `bash install.sh --export-selection` | Print selection JSON without applying it. |

The shared interface also accepts `--config NAME` (an installation JSON name
or path) and `--auth` (explicit permission for authenticated component actions).
`--config=NAME`, `--select=ID,...`, `--reconfigure=ID,...`,
`--uninstall=ID,...` and `--configure-component=ID` are equivalent forms.
Advanced discovery is available through `--list-configurable-components`,
`--list-select-configure-components` and `--list-component-config-values`;
`--configure-component ID` opens an available nested screen. Atomic owners
return empty advanced listings and reject unavailable nested configuration.

Explicit `--select ""` selects no optional components; a defined mandatory core
or installation preflight still runs. `--uninstall ""` is a no-op. Unknown or
duplicate IDs, missing operands and conflicting modes reject before component
installation/removal. Help, discovery, detection and export perform no installation.
Cancelling the component menu performs no install/removal. Configuration screens
may save their own settings when explicitly accepted.

The shared terminal screen uses arrows to move, Space to toggle, Enter to
apply and `q`/Escape to cancel; installed components support `u` for removal.
A right-arrow detail action appears where the owner provides configuration.
Removal-only selections skip core installation.

The licensed `.installer-support/` package is generated by
`linux_installation_scripts_functions`; `manifest.json` records provenance and
SHA-256 hashes, and `LICENSE.md` retains the MIT grant. It is a shared library
subset, not an application checkout. The default bootstrap requires no private
download or sibling repository. Explicit `ISC_COMPONENT_LIB_DIR` /
`ISC_FUNCTIONS_DIR` overrides remain available for development and the old setup
chain. Regenerate support from its owner rather than editing copies. Bash and
Python 3 are needed for this library; project build/runtime requirements above
still apply.

For example, inspect IDs first, then use the same ID with either interface:

```bash
bash install.sh --list-components
bash install.sh --select monitor_window_hotkeys
bash install.sh --detect
bash install.sh --uninstall monitor_window_hotkeys
```
