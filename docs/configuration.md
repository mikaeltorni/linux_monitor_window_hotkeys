# GNOME monitor and tiling shortcut configuration

[Back to the README](../README.md)

Every shortcut, variable and GNOME setting used by the `monitor-window-hotkeys@local` extension.

## Customize the shortcuts

Customize the four "move window to monitor N" accelerators non-interactively
with the `MWH_MOVE_1`..`MWH_MOVE_4` environment variables (friendly
`alt+super+x` syntax); set
`ISC_HOTKEY_INTERACTIVE=1` on a terminal to press the keys instead. The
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
| Tile left half | `Ctrl+Super+C`, `Super+Left` |
| Tile right half | `Super+Right` |

Among arrow keys, `Super+Up` and `Super+Down` tile by default (top and bottom
halves), and `Super+Left` and `Super+Right` tile to the left and right halves. `Ctrl+Super+Right` remains
available to Agent Command Center for terminal selection. The Ctrl+Back mouse
tiler in `linux_hotkey_setup` can also trigger right-half tiling via D-Bus.

Half-tiling also works from a maximized window. The extension restores it
before checking whether it can resize, then uses the monitor work area so
the panel stays visible.

## Full shortcut reference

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

## GNOME settings the installer changes

`gsettings-strv apply-system-bindings` (the helper is deployed next to the extension) makes these
user-visible system changes:

- `org.gnome.shell enabled-extensions`: adds `monitor-window-hotkeys@local` **and** `tiling-assistant@ubuntu.com`.
- `org.gnome.shell disable-user-extensions` set to `false` (override with `DISABLE_USER_EXTENSIONS=off`).
- `org.gnome.desktop.wm.keybindings`: removes conflicting defaults — `minimize <Alt><Super>R`, `maximize <Super>Up`, `unmaximize <Super>Down`, `minimize <Super>Down`.
- `org.gnome.desktop.wm.preferences`: `mouse-button-modifier '<Super>'`, `resize-with-right-button true`.
- `org.gnome.shell.extensions.tiling-assistant`: `enable-tiling-popup false`, and its conflicting `tile-*` bindings removed.
- The extension's own keys are reset to schema defaults, then the captured monitor-move accelerators are written.

## Restore the GNOME settings

Uninstalling leaves the GNOME settings above as they are. These commands put them
back to your system's defaults. They also discard any changes you made to the same
settings yourself:

```bash
for key in minimize maximize unmaximize; do
  gsettings reset org.gnome.desktop.wm.keybindings "$key"
done
gsettings reset org.gnome.desktop.wm.preferences mouse-button-modifier
gsettings reset org.gnome.desktop.wm.preferences resize-with-right-button
```

If you use Ubuntu's Tiling Assistant, restore its shortcuts and popup too:

```bash
for key in tile-maximize tile-top-half tile-bottom-half tile-left-half tile-right-half enable-tiling-popup; do
  gsettings reset org.gnome.shell.extensions.tiling-assistant "$key"
done
```

## Environment variables and helper

Environment variables owned by this repository (all prefixed `MWH_`). The
installer reads them from its own process environment; it never writes them
into the user's shell rc files, `/etc/environment`, or systemd units, so there
is nothing to overwrite on the target system.

| Variable | Default | Where read | Meaning |
| --- | --- | --- | --- |
| `MWH_MOVE_1`..`MWH_MOVE_N` | per-index defaults (friendly `alt+super+x` syntax; interactive capture only with `ISC_HOTKEY_INTERACTIVE=1`) | `lib/monitor_hotkeys.sh` via `isc_capture_hotkey "MWH_MOVE_${i}"`, documented in `install.sh`/`installer/components.sh` | Accelerator that moves the focused window to monitor N. |
| `MWH_MOVE_COUNT` | `4` | `lib/monitor_hotkeys.sh` (`${MWH_MOVE_COUNT:=4}`) | Number of monitor-move accelerators to configure. |
| `MWH_BIN` | repo `dist/gsettings-strv` | `lib/mwh_bin.sh` (`${MWH_BIN:-}`, exported) | Prebuilt helper binary override. |
| `MWH_RUST_IMAGE` | `rust:1.99.1-bookworm` | `scripts/build_gsettings_strv.sh` (`${MWH_RUST_IMAGE:-}`) | Container image for the build fallback. |
| `MWH_LOG_DIR` | repo `.log/` | `src/logging.rs` (`env::var("MWH_LOG_DIR")`) | Directory for the helper log; formerly `MONITOR_WINDOW_HOTKEYS_LOG_DIR`. |
| `MWH_INSTALL_LOG_DIR` | repo `.log/` | `lib/bash_logging.sh` (`${MWH_INSTALL_LOG_DIR:-}`) | Installer log directory. |
| `MWH_INSTALL_LOG_FILE` | `$MWH_INSTALL_LOG_DIR/install.log` | `lib/bash_logging.sh` (`${MWH_INSTALL_LOG_FILE:-}`) | Installer log file. |

### Shared installer variables

These are read only while the installer runs. None of them is required.

| Variable | Default | Meaning |
| --- | --- | --- |
| `DISABLE_USER_EXTENSIONS` | `on` | `on` makes sure GNOME allows user extensions; `off` skips the installer's own write of that setting. Any other value is rejected |
| `ISC_HOTKEY_INTERACTIVE` | `0` | `1` lets you press the shortcuts in a terminal instead of typing them |
| `TARGET_USER` | current user | Desktop account to install for. With `sudo`, the account that ran `sudo` is used instead |
| `ISC_CONFIG_NAME` | `default.json` | Selection file in `installation_configs/`; same as `--config` |
| `ISC_LOG_DIR` | `.log/` in the checkout | Folder for the shared installer log, `installer_components.log` |
| `ISC_LOG_LEVEL` | `debug` | Least important message to log: `verbose`, `debug`, `info`, `warn` or `error` |
| `XDG_STATE_HOME` | `~/.local/state` | Records of installed components go to `isc/receipts/` below this folder |
| `ISC_COMPONENT_LIB_DIR`, `ISC_FUNCTIONS_DIR` | bundled copy | Another copy of the installer support files, for development |
| `CARGO_HOME`, `RUSTUP_HOME` | Cargo's own defaults | Where your Rust toolchain lives, if it is not in the usual place |
| `CARGO_TARGET_DIR` | `target/` in the checkout | Folder for Cargo's build files |
