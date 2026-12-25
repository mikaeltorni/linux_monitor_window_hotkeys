//! Command-line parsing and dispatch for `gsettings-strv`.

use std::env;
use std::path::Path;

use crate::bindings::{apply_system_bindings, remove_enabled_extension, set_monitor_move};
use crate::logging;

const USAGE: &str = "Usage: gsettings-strv apply-system-bindings <extension-dir>
       gsettings-strv set-monitor-move <schema-dir> <monitor> <accelerator>
       gsettings-strv remove-enabled-extension";

/// Run the command named by the process arguments.
///
/// Parameters: none.
///
/// Returns: 0 on success, 1 when the command fails, 2 on usage errors.
pub fn run_cli() -> i32 {
    eprintln!("parameters=none");
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["apply-system-bindings", dir] => apply_system_bindings(Path::new(dir)),
        ["set-monitor-move", dir, monitor, accelerator] => {
            set_monitor_move(Path::new(dir), monitor, accelerator)
        }
        ["remove-enabled-extension"] => remove_enabled_extension(),
        _ => {
            logging::error(USAGE);
            eprintln!("{USAGE}");
            eprintln!("2");
            return 2;
        }
    };
    let code = match result {
        Ok(()) => {
            logging::info(format!("completed {args:?}"));
            0
        }
        Err(message) => {
            logging::error(&message);
            eprintln!("ERROR: {message}");
            1
        }
    };
    eprintln!("{code}");
    code
}
