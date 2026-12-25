//! `gsettings-strv` — applies the extension's GNOME settings for the installer.

mod bindings;
mod cli;
mod gsettings;
mod gsettings_strv;
mod logging;

/// Run the command-line interface and exit with its status.
///
/// Parameters: none.
///
/// Returns: never; the process exits.
fn main() {
    eprintln!("parameters=none");
    std::process::exit(cli::run_cli());
}
