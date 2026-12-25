//! Integrity checks for the extension files, schema, installer and docs.

const EXTENSION_JS: &str = include_str!("../extension.js");
const SCHEMA: &str =
    include_str!("../schemas/org.gnome.shell.extensions.monitor-window-hotkeys.gschema.xml");
const METADATA: &str = include_str!("../metadata.json");
const GITIGNORE: &str = include_str!("../.gitignore");
const INSTALL: &str = include_str!("../install.sh");
const LIBRARY: &str = include_str!("../lib/monitor_hotkeys.sh");
const README: &str = include_str!("../README.md");
const AGENTS: &str = include_str!("../AGENTS.md");

/// Assert that every fragment occurs in a text.
///
/// Parameters: text - text to search; fragments - required fragments.
///
/// Returns: nothing.
fn assert_all(text: &str, fragments: &[&str]) {
    eprintln!("text={} bytes, fragments={fragments:?}", text.len());
    for fragment in fragments {
        assert!(text.contains(fragment), "missing: {fragment}");
    }
    eprintln!("()");
}

/// Assert that no fragment occurs in a text.
///
/// Parameters: text - text to search; fragments - forbidden fragments.
///
/// Returns: nothing.
fn assert_none(text: &str, fragments: &[&str]) {
    eprintln!("text={} bytes, fragments={fragments:?}", text.len());
    for fragment in fragments {
        assert!(!text.contains(fragment), "unexpected: {fragment}");
    }
    eprintln!("()");
}

/// The docs describe send mode and X11 support.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn docs_describe_send_mode_and_x11() {
    eprintln!("parameters=none");
    assert!(README.to_lowercase().contains("send-mode") || README.contains("Super+U"));
    assert_all(README, &["does not skip X11"]);
    assert_none(
        AGENTS,
        &["skips cleanly on X11", "Do not reintroduce the legacy"],
    );
    eprintln!("()");
}

/// Generated files and logs stay out of Git.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn generated_files_are_ignored() {
    eprintln!("parameters=none");
    assert_all(GITIGNORE, &["schemas/gschemas.compiled", ".log/", "dist/"]);
    eprintln!("()");
}

/// The metadata names the extension, its schema, GNOME 46 and version 12 or later.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn metadata_identifies_the_extension() {
    eprintln!("parameters=none");
    let compact: String = METADATA.split_whitespace().collect();
    assert_all(
        &compact,
        &[
            r#""uuid":"monitor-window-hotkeys@local""#,
            r#""settings-schema":"org.gnome.shell.extensions.monitor-window-hotkeys""#,
        ],
    );
    let field = |name: &str, end: char| {
        let rest = compact.split_once(name).unwrap().1;
        rest[..rest.find(end).unwrap()].to_string()
    };
    assert!(field(r#""shell-version":["#, ']').contains(r#""46""#));
    let digits: String = compact
        .split_once(r#""version":"#)
        .unwrap()
        .1
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    assert!(digits.parse::<u32>().unwrap() >= 12);
    eprintln!("()");
}

/// The extension and schema provide monitor moves, half tiling and send mode.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn extension_provides_every_feature() {
    eprintln!("parameters=none");
    assert_all(
        EXTENSION_JS,
        &[
            "moveFocusedWindowToMonitor",
            "tileFocusedWindowRightHalf",
            "TileRightHalf",
            "handleWorkspaceSendModeEvent",
            "startWorkspaceSendMode",
            "sendFocusedWindowToWorkspace",
        ],
    );
    let mut keys = vec![
        "send-window-to-workspace-mode".to_string(),
        "send-mode-workspace-bindings".to_string(),
    ];
    keys.extend((1..=6).map(|n| format!("move-active-window-to-monitor-{n}")));
    keys.extend((1..=8).map(|n| format!("send-active-window-to-workspace-{n}")));
    // Prefixed so they do not collide with Tiling Assistant's tile-*-half names.
    let edges = ["top", "bottom", "left", "right"];
    keys.extend(edges.map(|edge| format!("tile-active-window-{edge}-half")));
    for key in keys {
        assert_all(SCHEMA, &[&format!("name=\"{key}\"")]);
    }
    eprintln!("()");
}

/// Pointer drag and resize belong to linux_hotkey_window_tools, not here.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn pointer_features_stay_out() {
    eprintln!("parameters=none");
    let forbidden = [
        "drag-active-window-with-pointer",
        "scale-active-window-from-center",
        "resize-active-window",
        "startPointerDrag",
        "resizeFocusedWindow",
    ];
    assert_none(EXTENSION_JS, &forbidden);
    assert_none(SCHEMA, &forbidden);
    eprintln!("()");
}

/// Half-tiling defaults leave Ctrl+Super+Right free for another tool.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn half_tiling_defaults() {
    eprintln!("parameters=none");
    for (edge, default) in [
        (
            "top",
            "['&lt;Super&gt;Up', '&lt;Control&gt;&lt;Super&gt;X']",
        ),
        (
            "bottom",
            "['&lt;Control&gt;&lt;Super&gt;W', '&lt;Super&gt;Down']",
        ),
        (
            "left",
            "['&lt;Control&gt;&lt;Super&gt;C', '&lt;Super&gt;Left']",
        ),
        ("right", "['&lt;Super&gt;Right']"),
    ] {
        let name = format!("name=\"tile-active-window-{edge}-half\"");
        let key = SCHEMA.split_once(&name).unwrap().1;
        let key = &key[..key.find("</default>").unwrap()];
        assert!(
            key.ends_with(&format!("<default>{default}")),
            "{edge}: {key}"
        );
    }
    eprintln!("()");
}

/// The installer uses the shared logging and one guarded user-extensions write.
///
/// Parameters: none.
///
/// Returns: nothing.
#[test]
fn installer_uses_shared_helpers() {
    eprintln!("parameters=none");
    assert_all(
        INSTALL,
        &[
            "source \"$SCRIPT_DIR/lib/bash_logging.sh\"",
            "component_main",
            "--list-components|--export-selection|--detect|--help|-h|--uninstall",
        ],
    );
    assert_none(INSTALL, &["SESSION_TYPE="]);
    assert_all(LIBRARY, &["install_log_info"]);
    assert_none(LIBRARY, &["\nlog()", "\nlog_info()", "\nwarn()", "\nerr()"]);
    for function in [
        "install_monitor_extension_core() {",
        "uninstall_monitor_window_hotkeys() {",
    ] {
        let body = LIBRARY.split_once(function).unwrap().1;
        let body = body.split_once("\n}\n").unwrap().0;
        assert_all(body, &["due_write_disable_user_extensions"]);
        assert_none(body, &["disable-user-extensions false"]);
    }
    eprintln!("()");
}
