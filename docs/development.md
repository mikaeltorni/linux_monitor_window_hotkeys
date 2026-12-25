# Developing Linux Monitor & Window Hotkeys

[Back to the README](../README.md)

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

## Tests

```bash
cargo test
bash tests/test_build_target_dir.sh
node tests/test_send_mode.js
node tests/test_window_action.js
python3 tests/check_standalone_support.py
python3 tests/check_selection_export_stream.py
```

## Layout

```text
.
├── install.sh                         # standalone installer entry point
├── extension.js                       # GNOME Shell extension (monitor-move + tiling + D-Bus)
├── metadata.json
├── src/                               # Rust gsettings-strv helper: applies GNOME settings (built to dist/, deployed)
├── schemas/…monitor-window-hotkeys.gschema.xml
├── lib/
│   ├── bash_logging.sh                # centralized best-effort install logging
│   └── monitor_hotkeys.sh             # install/configure/detect/uninstall library
├── installer/components.sh            # component manifest (one component)
├── installation_configs/{default,empty}.json
└── tests/
```
