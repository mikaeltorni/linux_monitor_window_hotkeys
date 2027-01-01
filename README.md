# Linux Monitor & Window Hotkeys — GNOME monitor and tiling shortcuts

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

Linux Monitor & Window Hotkeys is a GNOME monitor and tiling shortcuts extension for users
who move windows between displays, screen halves, and workspaces.
Send the focused window straight to a numbered monitor, fill half the screen, or drop it on another workspace while you stay where you are.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_monitor_window_hotkeys)](https://github.com/mikaeltorni/linux_monitor_window_hotkeys/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_monitor_window_hotkeys)](https://github.com/mikaeltorni/linux_monitor_window_hotkeys/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_monitor_window_hotkeys)](https://github.com/mikaeltorni/linux_monitor_window_hotkeys/issues)

[Quick start](#quick-start) · [Default shortcuts](#default-gnome-monitor-and-tiling-shortcuts) · [Requirements](#requirements) · [Install](#install) · [Options](#options) · [Troubleshooting](#troubleshooting) · [FAQ](#gnome-monitor-and-tiling-shortcuts-faq)

## Quick start

Clone the repository and list its installer components:

```bash
git clone https://github.com/mikaeltorni/linux_monitor_window_hotkeys.git
cd linux_monitor_window_hotkeys
bash install.sh --list-components
```

From a terminal in your GNOME session, install the extension and check the result:

```bash
bash install.sh --select monitor_window_hotkeys
bash install.sh --detect
```

Log out and back in once so GNOME loads the extension.

## Default GNOME monitor and tiling shortcuts

| Action | Shortcut |
| --- | --- |
| Move the window to monitor 1 | `Alt+Super+X` |
| Move the window to monitor 2 | `Alt+Super+Z` |
| Move the window to monitor 3 | `Alt+Super+C` |
| Move the window to monitor 4, 5 or 6 | Not set; assign your own |
| Tile to the top half | `Super+Up` or `Ctrl+Super+X` |
| Tile to the bottom half | `Super+Down` or `Ctrl+Super+W` |
| Tile to the left half | `Super+Left` or `Ctrl+Super+C` |
| Tile to the right half | `Super+Right` |
| Send the window to workspace 1–8 without switching | `Ctrl+Shift+Super` plus `Z`, `X`, `C`, `A`, `Q`, `W`, `E` or `R` |
| Send a window you click to a workspace (send-mode) | Hold `Super+U`, hold the workspace key, then right-click the window |

Tiling also works from a maximized window and keeps the panel visible. With Agent Command Center installed, add `Shift` to `Super+arrow` to focus a neighboring terminal.

To make room for these shortcuts, the installer removes the conflicting GNOME and Tiling Assistant shortcuts for minimizing, maximizing, restoring and tiling. It also sets `Super` as the key for moving and resizing windows with the mouse. [Every GNOME setting that changes](docs/configuration.md#gnome-settings-the-installer-changes) is listed in the reference.

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11, in a virtual machine. The installed extension was detected and confirmed active there.
- **Declared support:** GNOME Shell 45–50, from the extension's metadata. Versions other than 46 are not covered by that test.
- X11 or Wayland. The installer does not skip X11.
- Bash and Python 3, plus Cargo, or Docker/Podman when Cargo is missing, to build the small Rust helper.
- `glib-compile-schemas`, from Ubuntu's `libglib2.0-bin` package.
- No accounts or API keys.

## Install

Run the installer as your normal desktop user:

```bash
bash install.sh
```

It has one component, `monitor_window_hotkeys`, which is on by default. The extension is copied to `~/.local/share/gnome-shell/extensions/monitor-window-hotkeys@local`. No `sudo` is needed.

You can also install this project through [Mt_stack](https://github.com/mikaeltorni/mt_stack). From an Mt_stack checkout, preview the commands first, then run it again without `--dry-run`:

```bash
bash install.sh --workstation --fetch --select linux_monitor_window_hotkeys --dry-run
```

Update or remove it:

```bash
git pull && bash install.sh --reconfigure monitor_window_hotkeys
bash install.sh --uninstall monitor_window_hotkeys
```

Uninstalling removes the extension and its shortcuts, but does not give GNOME back the shortcuts and mouse settings the installer changed. To [restore them](docs/configuration.md#restore-the-gnome-settings), run a few reset commands.

After an update, log out and back in to load the new extension code. On X11, if you have the managed reload helper installed, you can run `"$HOME/.local/bin/gnome-shell-reload"` instead. It plays two short beeps and one long beep before restarting GNOME Shell in place.

[Installer commands](docs/installer.md) covers `--all`, `--default`, `--config`, `--export-selection` and the menu keys.

## Options

Choose your own monitor shortcuts in front of the install command. Join keys with `+`:

```bash
MWH_MOVE_4=alt+super+v bash install.sh --reconfigure monitor_window_hotkeys
```

Or press the keys you want when asked:

```bash
ISC_HOTKEY_INTERACTIVE=1 bash install.sh --reconfigure monitor_window_hotkeys
```

Each run resets every shortcut of this extension to its default before applying these variables. Include every monitor shortcut you want to change, and reapply any `gsettings` changes afterwards.

| Variable | Default | What it does |
| --- | --- | --- |
| `MWH_MOVE_1` | `alt+super+x` | Shortcut for monitor 1 |
| `MWH_MOVE_2` | `alt+super+z` | Shortcut for monitor 2 |
| `MWH_MOVE_3` | `alt+super+c` | Shortcut for monitor 3 |
| `MWH_MOVE_4` | not set | Shortcut for monitor 4 |
| `MWH_MOVE_5`, `MWH_MOVE_6` | not set | Shortcuts for monitors 5 and 6; also set `MWH_MOVE_COUNT=6` |
| `MWH_MOVE_COUNT` | `4` | How many monitor shortcuts to set, up to 6 |
| `DISABLE_USER_EXTENSIONS` | `on` | `off` leaves GNOME's global extension switch unchanged |
| `ISC_HOTKEY_INTERACTIVE` | `0` | `1` asks you to press each shortcut |

The [configuration reference](docs/configuration.md) lists the remaining variables and the GNOME setting behind every shortcut, including tiling. Workspace keys for send-mode come from [Linux Workspaces Setup](https://github.com/mikaeltorni/linux_workspaces_setup).

## Control window tiling from other programs

The extension offers a D-Bus interface, which is how Linux desktop programs call each other. For example, this tiles the focused window to the right half:

```bash
busctl --user call org.gnome.shell.extensions.MonitorWindowHotkeys \
  /org/gnome/shell/extensions/monitor_window_hotkeys \
  org.gnome.shell.extensions.MonitorWindowHotkeys TileRightHalf
```

See the [D-Bus interface](docs/dbus.md) for all methods, including acting on a specific X11 window.

## Troubleshooting

- **Shortcuts do nothing after installing:** log out and back in, then run `gnome-extensions info monitor-window-hotkeys@local`. It should be enabled and active.
- **The installer says the bindings were not applied:** log out and back in, then run the installer again.
- **The installer reports that `glib-compile-schemas` is missing:** run `sudo apt install libglib2.0-bin`, then run the installer again.
- **The installer cannot build the helper:** install a current Rust toolchain with [rustup](https://rustup.rs/), or Docker or Podman, then run the installer again. A failed container build or copy leaves the previous helper in place and causes the build script to exit with an error. The build script can reuse a fresh release from `target/release` only when both Cargo and a container engine are unavailable.
- **Minimize, maximize or tiling shortcuts are still missing after uninstalling:** [restore the GNOME settings](docs/configuration.md#restore-the-gnome-settings).
- **A custom monitor shortcut was reset:** a later install without your variable restores the default. Set the variable each time you reinstall.

## GNOME monitor and tiling shortcuts FAQ

### How do I move a window to another monitor?

Focus the window and press the shortcut for that monitor, for example `Alt+Super+Z` for monitor 2. Use `MWH_MOVE_1` through `MWH_MOVE_4` to change the first four shortcuts.

### How do I send a window to a workspace without switching?

Press `Ctrl+Shift+Super` with the workspace key to send the focused window. To pick a window with the mouse, hold `Super+U`, hold the workspace key, then right-click the window.

### How can another tool trigger half-screen tiling?

Call the D-Bus method for the half you want, such as `TileLeftHalf`. [Ubuntu Hotkeys Setup](https://github.com/mikaeltorni/linux_hotkey_setup) uses this interface for its mouse Back button shortcut.

### Does the installer support X11 and Wayland?

Yes. The installer supports both X11 and Wayland.

### How do I check the installed component?

Run `bash install.sh --detect` from the checkout. It reports whether `monitor_window_hotkeys` is installed.

## Related GNOME window and workspace projects

All of these are optional; this extension works without them.

- [Ubuntu Hotkeys Setup](https://github.com/mikaeltorni/linux_hotkey_setup): numbered workspace shortcuts and mouse tiling
- [Linux Hotkey Window Tools](https://github.com/mikaeltorni/linux_hotkey_window_tools): move and resize windows with the pointer
- [Linux Workspaces Setup](https://github.com/mikaeltorni/linux_workspaces_setup): workspaces and the send-mode key map

See the [development guide](docs/development.md) for tests and project structure.

## License

[MIT](LICENSE.md). The software is provided "as is", without warranty. It is general-purpose software and is not designed or certified for safety-critical or other high-risk use.
