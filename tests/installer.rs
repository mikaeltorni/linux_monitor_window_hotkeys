//! Behavior tests for `install.sh` and its shell library with GNOME calls stubbed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const EXTENSION_DIR: &str = ".local/share/gnome-shell/extensions/monitor-window-hotkeys@local";

/// Loads the library with a recording `run_as_target`; the test body follows.
const PRELUDE: &str = r#"set -uo pipefail
SCRIPT_DIR="$1"
TARGET_HOME="$2/home"
TARGET_USER="$(id -un)"
MWH_INSTALL_LOG_DIR="$2/logs"
MWH_BIN="$3"
source "$1/lib/bash_logging.sh"
source "$1/lib/monitor_hotkeys.sh"
eval "run_as_target() { printf '%s\n' \"\$*\" >>'$2/calls'; }"
is_root() { return 1; }
msg() { :; }
ensure_mwh_bin() { [ -n "$MWH_BIN" ]; }
need_cmd() { command -v "$1" >/dev/null; }
"#;

/// Create an empty directory with a `home` inside.
///
/// Parameters: name - unique test name.
///
/// Returns: the directory path.
fn temp_dir(name: &str) -> PathBuf {
    eprintln!("name={name}");
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("installer-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("home")).unwrap();
    eprintln!("{dir:?}");
    dir
}

/// Run a shell snippet after loading the installer library.
///
/// Parameters: dir - test directory; helper - helper path, or empty when it
/// cannot be built; env - extra variables; body - shell code.
///
/// Returns: the exit code and the recorded target-user commands.
fn run_library(dir: &Path, helper: &str, env: &[(&str, &str)], body: &str) -> (i32, String) {
    eprintln!("dir={dir:?}, helper={helper}, env={env:?}, body={body}");
    fs::write(dir.join("calls"), "").unwrap();
    let output = Command::new("bash")
        .args(["-c", &format!("{PRELUDE}\n{body}"), "test", ROOT])
        .arg(dir)
        .arg(helper)
        .env_remove("DISABLE_USER_EXTENSIONS")
        .envs(env.iter().copied())
        .output()
        .unwrap();
    eprintln!("{output:?}");
    let calls = fs::read_to_string(dir.join("calls")).unwrap();
    let result = (output.status.code().unwrap(), calls);
    eprintln!("{result:?}");
    result
}

/// Run the public installer with an isolated home.
///
/// Parameters: dir - test directory; argument - installer option.
///
/// Returns: the captured process output.
fn run_installer(dir: &Path, argument: &str) -> Output {
    eprintln!("dir={dir:?}, argument={argument}");
    let home = dir.join("home");
    let output = Command::new("bash")
        .args([&format!("{ROOT}/install.sh"), argument])
        .current_dir(ROOT)
        .env_clear()
        .env("HOME", &home)
        .env("TARGET_HOME", &home)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    eprintln!("{output:?}");
    output
}

/// Discovery prints one tab-separated component and creates nothing.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn discovery_has_no_side_effects() {
    eprintln!("parameters=none");
    let dir = temp_dir("discovery");
    let output = run_installer(&dir, "--list-components");
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    assert_eq!(lines.len(), 1);
    let fields: Vec<&str> = lines[0].split('\t').collect();
    assert_eq!((fields[0], fields[2]), ("monitor_window_hotkeys", "on"));

    let output = run_installer(&dir, "--detect");
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text
        .lines()
        .any(|line| line.starts_with("monitor_window_hotkeys\tabsent")));
    assert_eq!(fs::read_dir(dir.join("home")).unwrap().count(), 0);
    eprintln!("()");
}

/// Installing twice deploys current files, removes old ones and applies settings.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn install_deploys_and_configures() {
    eprintln!("parameters=none");
    let dir = temp_dir("install");
    let extension = dir.join("home").join(EXTENSION_DIR);
    fs::create_dir_all(&extension).unwrap();
    for old in ["apply-system-bindings.sh", "gsettings-strv.py"] {
        fs::write(extension.join(old), "old").unwrap();
    }
    let helper = env!("CARGO_BIN_EXE_gsettings-strv");
    let mut calls = String::new();
    for _ in 0..2 {
        let env = [("MWH_MOVE_1", "<Alt>1"), ("SESSION_TYPE", "x11")];
        let (code, recorded) = run_library(&dir, helper, &env, "configure_monitor_window_hotkeys");
        assert_eq!(code, 0);
        calls = recorded;
    }
    for (installed, source) in [
        ("extension.js", format!("{ROOT}/extension.js")),
        ("metadata.json", format!("{ROOT}/metadata.json")),
        ("gsettings-strv", helper.to_string()),
    ] {
        assert!(fs::read(extension.join(installed)).unwrap() == fs::read(source).unwrap());
    }
    assert!(extension.join("schemas/gschemas.compiled").is_file());
    assert!(!extension.join("apply-system-bindings.sh").exists());
    assert!(!extension.join("gsettings-strv.py").exists());
    let path = extension.display();
    for expected in [
        format!("{path}/gsettings-strv apply-system-bindings {path}\n"),
        format!("{path}/gsettings-strv set-monitor-move {path}/schemas 1 <Alt>1\n"),
        format!("{path}/gsettings-strv set-monitor-move {path}/schemas 4 \n"),
    ] {
        assert!(calls.contains(&expected), "{expected}");
    }
    eprintln!("()");
}

/// Uninstalling removes the files, with or without a usable helper.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn uninstall_removes_the_extension() {
    eprintln!("parameters=none");
    let dir = temp_dir("uninstall");
    let extension = dir.join("home").join(EXTENSION_DIR);
    for helper in ["/helper", ""] {
        fs::create_dir_all(&extension).unwrap();
        let (code, calls) = run_library(&dir, helper, &[], "uninstall_monitor_window_hotkeys");
        assert_eq!(code, 0);
        assert_eq!(
            calls.contains("/helper remove-enabled-extension\n"),
            !helper.is_empty()
        );
        assert!(!extension.exists());
    }
    eprintln!("()");
}

/// DISABLE_USER_EXTENSIONS writes by default, skips on `off`, rejects other values.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn disable_user_extensions_gates_the_write() {
    eprintln!("parameters=none");
    let dir = temp_dir("gate");
    for (function, value, code, writes) in [
        ("due_write_disable_user_extensions", None, 0, 1),
        ("due_write_disable_user_extensions", Some("on"), 0, 1),
        ("due_write_disable_user_extensions", Some("off"), 0, 0),
        ("due_write_disable_user_extensions", Some("bogus"), 2, 0),
        ("uninstall_monitor_window_hotkeys", Some("off"), 0, 0),
        ("uninstall_monitor_window_hotkeys", Some("bogus"), 2, 0),
    ] {
        let env: Vec<_> = value
            .map(|v| ("DISABLE_USER_EXTENSIONS", v))
            .into_iter()
            .collect();
        let (actual, calls) = run_library(&dir, "", &env, function);
        let count = calls.matches("disable-user-extensions").count();
        assert_eq!((actual, count), (code, writes), "{function} {value:?}");
    }
    let log = fs::read_to_string(dir.join("logs/install.log")).unwrap();
    assert!(log.contains("DISABLE_USER_EXTENSIONS=off"));
    assert!(log.contains("invalid DISABLE_USER_EXTENSIONS value 'bogus'"));
    eprintln!("()");
}
