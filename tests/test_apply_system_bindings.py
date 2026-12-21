"""Behavior test for apply-system-bindings.sh against a fake gsettings.

Verifies the deployed binding script frees the Super+Up and Super+Down
conflicts needed by the extension's top- and bottom-half tiling. Ported from
linux_hotkey_setup when the extension was extracted into this repository.
"""

from __future__ import annotations

import ast
import json
import os
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent



FAKE_GSETTINGS_SCRIPT = """#!/usr/bin/env python3
import json
import os
import sys

STATE_PATH = os.environ["MWH_FAKE_GSETTINGS_STATE"]
LOG_PATH = os.environ["MWH_FAKE_GSETTINGS_LOG"]

DEFAULTS = {
    ("org.gnome.desktop.wm.keybindings", "maximize"): "['<Super>Up', '<Alt>F10']",
    ("org.gnome.desktop.wm.keybindings", "unmaximize"): "['<Super>Down', '<Alt>F5']",
    ("org.gnome.desktop.wm.keybindings", "minimize"): "['<Super>Down', '<Alt><Super>R']",
    ("org.gnome.shell", "enabled-extensions"): "[]",
    ("org.gnome.shell.extensions.tiling-assistant", "tile-maximize"): "['<Super>Up', '<Super>KP_5']",
    ("org.gnome.shell.extensions.tiling-assistant", "tile-top-half"): "[]",
    ("org.gnome.shell.extensions.tiling-assistant", "tile-bottom-half"): "['<Super>Down']",
    ("org.gnome.shell.extensions.tiling-assistant", "tile-left-half"): "['<Super>Left']",
    ("org.gnome.shell.extensions.tiling-assistant", "tile-right-half"): "[]",
}


def load_state():
    if not os.path.exists(STATE_PATH):
        return {}
    with open(STATE_PATH, "r", encoding="utf-8") as handle:
        return json.load(handle)


def save_state(state):
    with open(STATE_PATH, "w", encoding="utf-8") as handle:
        json.dump(state, handle)


def state_key(schema, key):
    return f"{schema}::{key}"


args = sys.argv[1:]
if args[:1] == ["--schemadir"]:
    args = args[2:]

if args == ["list-schemas"]:
    print("org.gnome.desktop.wm.keybindings")
    print("org.gnome.shell")
    print("org.gnome.shell.extensions.monitor-window-hotkeys")
    print("org.gnome.shell.extensions.tiling-assistant")
    raise SystemExit(0)

if args[:1] == ["reset-recursively"]:
    with open(LOG_PATH, "a", encoding="utf-8") as handle:
        handle.write(json.dumps({"cmd": "reset-recursively", "schema": args[1]}) + "\\n")
    raise SystemExit(0)

if args[:1] == ["get"]:
    schema, key = args[1], args[2]
    state = load_state()
    print(state.get(state_key(schema, key), DEFAULTS.get((schema, key), "[]")))
    raise SystemExit(0)

if args[:1] == ["set"]:
    schema, key, value = args[1], args[2], args[3]
    state = load_state()
    state[state_key(schema, key)] = value
    save_state(state)
    with open(LOG_PATH, "a", encoding="utf-8") as handle:
        handle.write(json.dumps({"cmd": "set", "schema": schema, "key": key, "value": value}) + "\\n")
    raise SystemExit(0)

raise SystemExit(f"unsupported fake gsettings args: {args}")
"""


def _write_fake_tools(bin_dir: Path) -> None:
    """Write the fake gsettings and glib-compile-schemas tools into bin_dir.

    Parameters: bin_dir - temporary bin directory placed first on PATH.
    Returns: None.
    """
    print(f"parameters={bin_dir}")
    fake_gsettings = bin_dir / "gsettings"
    fake_gsettings.write_text(FAKE_GSETTINGS_SCRIPT, encoding="utf-8")
    fake_gsettings.chmod(0o755)
    fake_compile_schemas = bin_dir / "glib-compile-schemas"
    fake_compile_schemas.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
    fake_compile_schemas.chmod(0o755)
    print(None)


def _run_apply_system_bindings(bin_dir: Path, log_path: Path, state_path: Path) -> subprocess.CompletedProcess:
    """Run apply-system-bindings.sh against the fake tools and return the process.

    Parameters: bin_dir - fake-tools bin dir; log_path - fake gsettings JSONL log path; state_path - fake gsettings state path.
    Returns: the completed apply-system-bindings.sh process.
    """
    print(f"parameters={bin_dir}, log_path={log_path}, state_path={state_path}")
    env = os.environ.copy()
    env["PATH"] = f"{bin_dir}:{env['PATH']}"
    env["MWH_FAKE_GSETTINGS_LOG"] = str(log_path)
    env["MWH_FAKE_GSETTINGS_STATE"] = str(state_path)
    proc = subprocess.run(
        ["bash", str(ROOT / "apply-system-bindings.sh")],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=False,
        env=env,
    )
    print(proc)
    return proc


def _read_log_entries(log_path: Path) -> list:
    """Parse the fake gsettings JSONL log into a list of entry dicts.

    Parameters: log_path - path of the fake gsettings JSONL log.
    Returns: list of parsed log entry dicts.
    """
    print(f"parameters={log_path}")
    entries = [
        json.loads(line)
        for line in log_path.read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]
    print(entries)
    return entries


def _latest_value(entries: list, schema: str, key: str):
    """Return the last fake GSettings value written for a schema/key pair.

    Parameters: entries - parsed log entries; schema - GSettings schema; key - GSettings key.
    Returns: the last written value string, or None when never written.
    """
    print(f"parameters={entries}, schema={schema}, key={key}")
    matches = [
        entry["value"]
        for entry in entries
        if entry.get("cmd") == "set" and entry.get("schema") == schema and entry.get("key") == key
    ]
    result = matches[-1] if matches else None
    print(result)
    return result


def _effective_value(entries: list, schema: str, key: str, default: str) -> list:
    """Resolve the binding list after the script run (set value or default).

    Parameters: entries - parsed log entries; schema - GSettings schema; key - GSettings key; default - default binding list source.
    Returns: the effective binding list.
    """
    print(f"parameters={entries}, schema={schema}, key={key}, default={default}")
    written = _latest_value(entries, schema, key)
    result = ast.literal_eval(written if written is not None else default)
    print(result)
    return result


def _assert_half_tiling_bindings(entries: list) -> None:
    """Assert Super+Up/Down conflicts are freed for extension half tiling.

    Parameters: entries - parsed fake gsettings log entries.
    Returns: None.
    """
    print(f"parameters={entries}")
    # Super+Up conflicts are cleared for extension-owned top-half tiling.
    assert "<Super>Up" not in _effective_value(
        entries, "org.gnome.desktop.wm.keybindings", "maximize", "['<Super>Up', '<Alt>F10']"
    )
    maximize_bindings = _effective_value(
        entries,
        "org.gnome.shell.extensions.tiling-assistant",
        "tile-maximize",
        "['<Super>Up', '<Super>KP_5']",
    )
    assert "<Super>Up" not in maximize_bindings
    assert "<Super>KP_5" in maximize_bindings

    # Super+Down conflicts are cleared for extension-owned bottom-half tiling.
    assert "<Super>Down" not in _effective_value(
        entries, "org.gnome.desktop.wm.keybindings", "unmaximize", "['<Super>Down', '<Alt>F5']"
    )
    assert "<Super>Down" not in _effective_value(
        entries, "org.gnome.desktop.wm.keybindings", "minimize", "['<Super>Down', '<Alt><Super>R']"
    )
    assert "<Super>Down" not in _effective_value(
        entries, "org.gnome.shell.extensions.tiling-assistant", "tile-bottom-half", "['<Super>Down']"
    )
    assert "<Super>Left" in _effective_value(
        entries, "org.gnome.shell.extensions.tiling-assistant", "tile-left-half", "['<Super>Left']"
    )
    print(None)


def test_apply_system_bindings_frees_super_up_and_down_for_half_tiling():
    """System binding application should free Super+Up and Super+Down.

    Parameters: none.
    Returns: None.
    """
    print("parameters=none")
    with tempfile.TemporaryDirectory() as td:
        temp_dir = Path(td)
        bin_dir = temp_dir / "bin"
        bin_dir.mkdir()
        log_path = temp_dir / "gsettings.jsonl"
        state_path = temp_dir / "gsettings-state.json"
        _write_fake_tools(bin_dir)
        proc = _run_apply_system_bindings(bin_dir, log_path, state_path)
        assert proc.returncode == 0, proc.stderr
        entries = _read_log_entries(log_path)
    _assert_half_tiling_bindings(entries)
    print(None)
