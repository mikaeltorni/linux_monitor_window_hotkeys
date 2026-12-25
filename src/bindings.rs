//! The extension's GSettings setup: free conflicting shortcuts and enable it.

use std::path::Path;
use std::process::Command;

use crate::gsettings::{edit_strv, run, schema_exists};
use crate::gsettings_strv::format_strv;

const EXTENSION_UUID: &str = "monitor-window-hotkeys@local";
const EXTENSION_SCHEMA: &str = "org.gnome.shell.extensions.monitor-window-hotkeys";
const WM_SCHEMA: &str = "org.gnome.desktop.wm.keybindings";
const WM_PREFERENCES: &str = "org.gnome.desktop.wm.preferences";
const TILING_SCHEMA: &str = "org.gnome.shell.extensions.tiling-assistant";
const TILING_UUID: &str = "tiling-assistant@ubuntu.com";

/// GNOME window-manager accelerators that conflict with the extension.
const WM_UNBINDINGS: &[(&str, &[&str])] = &[
    ("minimize", &["<Alt><Super>R", "<Super>Down"]),
    ("maximize", &["<Super>Up"]),
    ("unmaximize", &["<Super>Down"]),
];

/// Tiling Assistant accelerators that conflict with the extension.
const TILING_UNBINDINGS: &[(&str, &[&str])] = &[
    ("tile-maximize", &["<Super>Up"]),
    ("tile-top-half", &["<Control><Super>X", "<Super>Up"]),
    ("tile-bottom-half", &["<Control><Super>W", "<Super>Down"]),
    ("tile-left-half", &["<Control><Super>C"]),
    ("tile-right-half", &["<Super>Right"]),
];

/// Compile the schemas in a directory.
///
/// Parameters: schema_dir - directory holding the schema XML.
///
/// Returns: nothing, or a message describing the failure.
fn compile_schemas(schema_dir: &Path) -> Result<(), String> {
    eprintln!("schema_dir={schema_dir:?}");
    let status = Command::new("glib-compile-schemas")
        .arg(schema_dir)
        .status()
        .map_err(|_| "glib-compile-schemas not found; install libglib2.0-bin".to_string())?;
    if !status.success() {
        return Err(format!("glib-compile-schemas failed: {status}"));
    }
    eprintln!("()");
    Ok(())
}

/// Remove each listed accelerator from its key.
///
/// Parameters: schema - schema id; entries - keys with the accelerators to drop.
///
/// Returns: nothing, or the first failure.
fn remove_bindings(schema: &str, entries: &[(&str, &[&str])]) -> Result<(), String> {
    eprintln!("schema={schema}, entries={entries:?}");
    for (key, values) in entries {
        edit_strv(schema, key, values, &[])?;
    }
    eprintln!("()");
    Ok(())
}

/// Reset the extension's keys, clear conflicting shortcuts and enable it.
///
/// Parameters: extension_dir - directory holding the extension and its `schemas/`.
///
/// Returns: nothing, or a message describing the first failure.
pub fn apply_system_bindings(extension_dir: &Path) -> Result<(), String> {
    eprintln!("extension_dir={extension_dir:?}");
    let schema_dir = extension_dir.join("schemas");
    compile_schemas(&schema_dir)?;
    if !schema_exists(Some(&schema_dir), EXTENSION_SCHEMA) {
        return Err(format!(
            "extension schema {EXTENSION_SCHEMA} not found under {}",
            schema_dir.display()
        ));
    }
    run(Some(&schema_dir), &["reset-recursively", EXTENSION_SCHEMA])?;

    remove_bindings(WM_SCHEMA, WM_UNBINDINGS)?;
    run(
        None,
        &["set", WM_PREFERENCES, "mouse-button-modifier", "'<Super>'"],
    )?;
    run(
        None,
        &["set", WM_PREFERENCES, "resize-with-right-button", "true"],
    )?;

    if schema_exists(None, TILING_SCHEMA) {
        run(
            None,
            &["set", TILING_SCHEMA, "enable-tiling-popup", "false"],
        )?;
        remove_bindings(TILING_SCHEMA, TILING_UNBINDINGS)?;
    } else {
        println!(
            "Tiling Assistant settings schema not found; skipping conflicting binding cleanup."
        );
    }

    // Tiling Assistant's other tiling features stay available next to ours.
    edit_strv(
        "org.gnome.shell",
        "enabled-extensions",
        &[],
        &[EXTENSION_UUID, TILING_UUID],
    )?;
    println!("Applied monitor/window hotkeys. Log out and back in if GNOME Shell has not loaded the extension yet.");
    eprintln!("()");
    Ok(())
}

/// Set or clear the shortcut that moves the active window to one monitor.
///
/// Parameters: schema_dir - compiled schema directory; monitor - monitor number;
/// accelerator - GTK accelerator, or empty to clear the shortcut.
///
/// Returns: nothing, or a message describing the failure.
pub fn set_monitor_move(schema_dir: &Path, monitor: &str, accelerator: &str) -> Result<(), String> {
    eprintln!("schema_dir={schema_dir:?}, monitor={monitor}, accelerator={accelerator}");
    let values = match accelerator {
        "" => Vec::new(),
        value => vec![value.to_string()],
    };
    let key = format!("move-active-window-to-monitor-{monitor}");
    run(
        Some(schema_dir),
        &["set", EXTENSION_SCHEMA, &key, &format_strv(&values)],
    )?;
    eprintln!("()");
    Ok(())
}

/// Remove the extension from GNOME's enabled extensions.
///
/// Parameters: none.
///
/// Returns: nothing, or a message describing the failure.
pub fn remove_enabled_extension() -> Result<(), String> {
    eprintln!("parameters=none");
    edit_strv(
        "org.gnome.shell",
        "enabled-extensions",
        &[EXTENSION_UUID],
        &[],
    )?;
    eprintln!("()");
    Ok(())
}
