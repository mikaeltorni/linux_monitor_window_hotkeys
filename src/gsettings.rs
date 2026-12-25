//! Access to the `gsettings` command and safe edits of string-array keys.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::gsettings_strv::{format_strv, parse_strv};

/// Run `gsettings` and capture its output.
///
/// Parameters: schema_dir - extra schema directory, if any; args - subcommand and arguments.
///
/// Returns: trimmed stdout, or a message describing the failure.
pub fn run(schema_dir: Option<&Path>, args: &[&str]) -> Result<String, String> {
    eprintln!("schema_dir={schema_dir:?}, args={args:?}");
    let mut command = Command::new("gsettings");
    if let Some(dir) = schema_dir {
        command.arg("--schemadir").arg(dir);
    }
    let output = command
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("cannot run gsettings: {error}"))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "gsettings {} failed: {}",
            args.join(" "),
            detail.trim()
        ));
    }
    let result = String::from_utf8_lossy(&output.stdout).trim().to_string();
    eprintln!("{result}");
    Ok(result)
}

/// Check whether a schema is installed.
///
/// Parameters: schema_dir - extra schema directory, if any; schema - schema id.
///
/// Returns: true when `gsettings list-schemas` names the schema.
pub fn schema_exists(schema_dir: Option<&Path>, schema: &str) -> bool {
    eprintln!("schema_dir={schema_dir:?}, schema={schema}");
    let mut command = Command::new("gsettings");
    if let Some(dir) = schema_dir {
        command.arg("--schemadir").arg(dir);
    }
    let found = command
        .arg("list-schemas")
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|line| line == schema)
        });
    eprintln!("{found}");
    found
}

/// Remove and append values of one string-array key, writing only on change.
///
/// A key that cannot be read or parsed is left alone, so a failed read never
/// replaces the user's existing list.
///
/// Parameters: schema - schema id; key - key name; remove - values to drop; append - values to add.
///
/// Returns: nothing, or a message describing the failure.
pub fn edit_strv(schema: &str, key: &str, remove: &[&str], append: &[&str]) -> Result<(), String> {
    eprintln!("schema={schema}, key={key}, remove={remove:?}, append={append:?}");
    let raw = run(None, &["get", schema, key])?;
    let before =
        parse_strv(&raw).ok_or_else(|| format!("{schema} {key} is not a string array: {raw}"))?;
    let mut after: Vec<String> = Vec::new();
    let kept = before.iter().map(String::as_str);
    for value in kept
        .filter(|value| !remove.contains(value))
        .chain(append.iter().copied())
    {
        if !after.iter().any(|item| item == value) {
            after.push(value.to_string());
        }
    }
    if after != before {
        run(None, &["set", schema, key, &format_strv(&after)])?;
    }
    eprintln!("()");
    Ok(())
}
