//! Behavior tests for the `gsettings-strv` commands against a fake GNOME.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};

const WM: &str = "org.gnome.desktop.wm.keybindings";
const TILING: &str = "org.gnome.shell.extensions.tiling-assistant";
const EXTENSION: &str = "org.gnome.shell.extensions.monitor-window-hotkeys";

/// Stores each key as a file named `<schema> <key>`; a missing file fails the read.
const FAKE_GSETTINGS: &str = r#"#!/bin/sh
[ "$1" = --schemadir ] && shift 2
echo "$*" >> "$FAKE/log"
case "$1" in
  list-schemas) cat "$FAKE/schemas" ;;
  get) cat "$FAKE/$2 $3" ;;
  set) printf '%s\n' "$4" > "$FAKE/$2 $3" ;;
esac
"#;

/// A temporary fake GNOME session, removed on drop.
struct Fake(PathBuf);

impl Fake {
    /// Create the fake tools and GNOME's default bindings.
    ///
    /// Parameters: name - unique test name.
    ///
    /// Returns: the fake session.
    fn new(name: &str) -> Self {
        eprintln!("name={name}");
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let tools = [
            ("gsettings", FAKE_GSETTINGS),
            ("glib-compile-schemas", "#!/bin/sh\n"),
        ];
        for (tool, script) in tools {
            fs::write(root.join(tool), script).unwrap();
            fs::set_permissions(root.join(tool), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let fake = Self(root);
        fs::write(
            fake.0.join("schemas"),
            format!("{WM}\n{TILING}\n{EXTENSION}\n"),
        )
        .unwrap();
        for (schema, key, value) in [
            (WM, "maximize", "['<Super>Up', '<Alt>F10']"),
            (WM, "unmaximize", "['<Super>Down', '<Alt>F5']"),
            (
                WM,
                "minimize",
                "['<Super>Down', '<Alt><Super>R', '<Super>h']",
            ),
            (TILING, "tile-maximize", "['<Super>Up', '<Super>KP_5']"),
            (TILING, "tile-top-half", "@as []"),
            (TILING, "tile-bottom-half", "['<Super>Down']"),
            (TILING, "tile-left-half", "['<Super>Left']"),
            (TILING, "tile-right-half", "['<Super>Right']"),
            ("org.gnome.shell", "enabled-extensions", "['other@example']"),
        ] {
            fake.put(schema, key, value);
        }
        eprintln!("{:?}", fake.0);
        fake
    }

    /// Store a key.
    ///
    /// Parameters: schema - schema id; key - key name; value - literal value.
    ///
    /// Returns: nothing.
    fn put(&self, schema: &str, key: &str, value: &str) {
        eprintln!("schema={schema}, key={key}, value={value}");
        fs::write(self.0.join(format!("{schema} {key}")), format!("{value}\n")).unwrap();
        eprintln!("()");
    }

    /// Read a stored key.
    ///
    /// Parameters: schema - schema id; key - key name.
    ///
    /// Returns: its literal value.
    fn get(&self, schema: &str, key: &str) -> String {
        eprintln!("schema={schema}, key={key}");
        let text = fs::read_to_string(self.0.join(format!("{schema} {key}"))).unwrap();
        let value = text.trim().to_string();
        eprintln!("{value}");
        value
    }

    /// Run the helper inside the fake session.
    ///
    /// Parameters: args - command-line arguments.
    ///
    /// Returns: the captured process output.
    fn run(&self, args: &[&str]) -> Output {
        eprintln!("args={args:?}");
        let output = Command::new(env!("CARGO_BIN_EXE_gsettings-strv"))
            .args(args)
            .env("PATH", format!("{}:/usr/bin:/bin", self.0.display()))
            .env("FAKE", &self.0)
            .env("MWH_LOG_DIR", self.0.join("logs"))
            .output()
            .unwrap();
        eprintln!("{output:?}");
        output
    }
}

impl Drop for Fake {
    /// Delete the fake session.
    ///
    /// Parameters: self - the fake session.
    ///
    /// Returns: nothing.
    fn drop(&mut self) {
        eprintln!("self={:?}", self.0);
        let _ = fs::remove_dir_all(&self.0);
        eprintln!("()");
    }
}

/// Applying frees every conflicting shortcut, keeps the rest and is repeatable.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn apply_frees_conflicts_and_enables_extensions() {
    eprintln!("parameters=none");
    let fake = Fake::new("apply");
    for _ in 0..2 {
        let output = fake.run(&["apply-system-bindings", "/ext"]);
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "Applied monitor/window hotkeys. Log out and back in if GNOME Shell has not loaded the extension yet.\n"
        );
        for (schema, key, expected) in [
            (WM, "maximize", "['<Alt>F10']"),
            (WM, "unmaximize", "['<Alt>F5']"),
            (WM, "minimize", "['<Super>h']"),
            (TILING, "tile-maximize", "['<Super>KP_5']"),
            (TILING, "tile-top-half", "@as []"),
            (TILING, "tile-bottom-half", "[]"),
            (TILING, "tile-left-half", "['<Super>Left']"),
            (TILING, "tile-right-half", "[]"),
            (TILING, "enable-tiling-popup", "false"),
            (
                "org.gnome.desktop.wm.preferences",
                "mouse-button-modifier",
                "'<Super>'",
            ),
            (
                "org.gnome.desktop.wm.preferences",
                "resize-with-right-button",
                "true",
            ),
            (
                "org.gnome.shell",
                "enabled-extensions",
                "['other@example', 'monitor-window-hotkeys@local', 'tiling-assistant@ubuntu.com']",
            ),
        ] {
            assert_eq!(fake.get(schema, key), expected, "{schema} {key}");
        }
    }
    let log = fs::read_to_string(fake.0.join("log")).unwrap();
    assert!(log.contains(&format!("reset-recursively {EXTENSION}\n")));
    eprintln!("()");
}

/// Without Tiling Assistant its settings are skipped and the rest still applies.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn apply_skips_missing_tiling_assistant() {
    eprintln!("parameters=none");
    let fake = Fake::new("no-tiling");
    fs::write(fake.0.join("schemas"), format!("{EXTENSION}\n")).unwrap();
    let output = fake.run(&["apply-system-bindings", "/ext"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout)
        .starts_with("Tiling Assistant settings schema not found"));
    assert_eq!(fake.get(TILING, "tile-right-half"), "['<Super>Right']");
    eprintln!("()");
}

/// A missing extension schema stops the command before anything is written.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn apply_requires_the_extension_schema() {
    eprintln!("parameters=none");
    let fake = Fake::new("no-schema");
    fs::write(fake.0.join("schemas"), "").unwrap();
    let output = fake.run(&["apply-system-bindings", "/ext"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("not found under /ext/schemas"));
    assert_eq!(
        fs::read_to_string(fake.0.join("log")).unwrap(),
        "list-schemas\n"
    );
    eprintln!("()");
}

/// An unreadable or malformed extension list is never overwritten.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn failed_reads_never_replace_enabled_extensions() {
    eprintln!("parameters=none");
    let fake = Fake::new("failed-read");
    fs::remove_file(fake.0.join("org.gnome.shell enabled-extensions")).unwrap();
    for command in [
        &["apply-system-bindings", "/ext"][..],
        &["remove-enabled-extension"],
    ] {
        assert_eq!(fake.run(command).status.code(), Some(1), "{command:?}");
    }
    fake.put("org.gnome.shell", "enabled-extensions", "garbage");
    assert_eq!(
        fake.run(&["remove-enabled-extension"]).status.code(),
        Some(1)
    );
    assert_eq!(fake.get("org.gnome.shell", "enabled-extensions"), "garbage");
    let log = fs::read_to_string(fake.0.join("log")).unwrap();
    assert!(!log.contains("set org.gnome.shell enabled-extensions"));
    eprintln!("()");
}

/// Uninstalling drops only this extension.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn remove_enabled_extension_keeps_others() {
    eprintln!("parameters=none");
    let fake = Fake::new("remove");
    fake.put(
        "org.gnome.shell",
        "enabled-extensions",
        "['a@b', 'monitor-window-hotkeys@local', 'c@d']",
    );
    assert!(fake.run(&["remove-enabled-extension"]).status.success());
    assert_eq!(
        fake.get("org.gnome.shell", "enabled-extensions"),
        "['a@b', 'c@d']"
    );
    eprintln!("()");
}

/// Monitor shortcuts are set, quoted and cleared.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn set_monitor_move_sets_and_clears() {
    eprintln!("parameters=none");
    let fake = Fake::new("monitor");
    for (accelerator, expected) in [
        ("<Alt><Super>x", "['<Alt><Super>x']"),
        ("it's", r"['it\'s']"),
        ("", "[]"),
    ] {
        assert!(fake
            .run(&["set-monitor-move", "/s", "2", accelerator])
            .status
            .success());
        assert_eq!(
            fake.get(EXTENSION, "move-active-window-to-monitor-2"),
            expected
        );
    }
    eprintln!("()");
}

/// Unknown commands and wrong argument counts print usage and exit 2.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn rejects_wrong_usage() {
    eprintln!("parameters=none");
    let fake = Fake::new("usage");
    for args in [
        &[][..],
        &["append", "x"],
        &["apply-system-bindings"],
        &["set-monitor-move", "/s", "1"],
        &["remove-enabled-extension", "x"],
    ] {
        let output = fake.run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Usage:"));
    }
    eprintln!("()");
}
