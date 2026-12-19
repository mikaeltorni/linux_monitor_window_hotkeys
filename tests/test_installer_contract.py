"""Contract tests for the standalone installer and its logging discipline.

Exercises the master-facing component contract (--list-components must be
side-effect free and tab-separated, --detect must report state) and asserts the
installer routes diagnostics through the centralized bash_logging helper rather
than ad-hoc log functions.
"""

from __future__ import annotations

import os
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def _run(args, home):
    """Run the installer with bundled support and isolated settings.

    Parameters: args - public installer arguments; home - temporary target home.
    Returns: the completed installer process with captured streams.
    """
    print(f"args={args}, home={home}")
    env = {"HOME": str(home), "TARGET_HOME": str(home), "PATH": "/usr/bin:/bin"}
    result = subprocess.run(
        ["bash", str(ROOT / "install.sh"), *args],
        cwd=ROOT, env=env, text=True, capture_output=True, check=False,
    )
    print(result)
    return result


def test_list_components_is_side_effect_free_and_tab_separated(tmp_path):
    home = tmp_path / "home"
    home.mkdir()
    before = set(p.name for p in home.iterdir())
    result = _run(["--list-components"], home)
    assert result.returncode == 0, result.stderr
    lines = [ln for ln in result.stdout.splitlines() if ln.strip()]
    assert len(lines) == 1
    fields = lines[0].split("\t")
    assert fields[0] == "monitor_window_hotkeys"
    assert fields[2] == "on"
    # No files created by discovery.
    assert set(p.name for p in home.iterdir()) == before


def test_detect_reports_absent_on_empty_home(tmp_path):
    home = tmp_path / "home"
    home.mkdir()
    result = _run(["--detect"], home)
    assert result.returncode == 0, result.stderr
    assert re.search(r"^monitor_window_hotkeys\tabsent$", result.stdout, re.MULTILINE)


def test_install_sh_routes_probe_flags_and_uses_central_logging():
    install = (ROOT / "install.sh").read_text(encoding="utf-8")
    assert 'source "$SCRIPT_DIR/lib/bash_logging.sh"' in install
    assert "component_main" in install
    assert "--list-components|--export-selection|--detect|--help|-h|--uninstall" in install


def test_lib_uses_centralized_logging_not_adhoc_helpers():
    lib = (ROOT / "lib" / "monitor_hotkeys.sh").read_text(encoding="utf-8")
    assert "install_log_info" in lib
    # The library must not define its own log()/log_info()/warn()/err().
    for adhoc in (r"\nlog\(\)", r"\nlog_info\(\)", r"\nwarn\(\)", r"\nerr\(\)"):
        assert re.search(adhoc, lib) is None, f"ad-hoc logger {adhoc!r} defined in lib"


def test_gitignore_excludes_log_dir():
    assert ".log/" in (ROOT / ".gitignore").read_text(encoding="utf-8")


def test_install_sh_does_not_keep_unused_session_type():
    installer = (ROOT / "install.sh").read_text(encoding="utf-8")
    assert "SESSION_TYPE=" not in installer


def test_x11_clean_home_installs_current_extension_idempotently(tmp_path):
    """Copy real assets with desktop calls stubbed; X11 must not skip the API."""
    script = r'''set -eu
SCRIPT_DIR="$1"
source "$1/lib/bash_logging.sh"
source "$1/lib/monitor_hotkeys.sh"
TARGET_HOME="$2"
TARGET_USER="$(id -un)"
SESSION_TYPE=x11
MONITOR_HOTKEYS_REPO_DIR="$1"
MWH_BIN=/bin/true
is_root() { return 1; }
msg() { :; }
ensure_mwh_bin() { :; }
need_cmd() { command -v "$1" >/dev/null; }
run_as_target() { :; }
install_monitor_extension_core
install_monitor_extension_core
'''
    result = subprocess.run(["bash", "-c", script, "test", str(ROOT), str(tmp_path)],
                            capture_output=True, text=True)
    assert result.returncode == 0, result.stderr
    installed = tmp_path / ".local/share/gnome-shell/extensions/monitor-window-hotkeys@local"
    assert (installed / "extension.js").read_bytes() == (ROOT / "extension.js").read_bytes()
    assert (installed / "schemas/gschemas.compiled").is_file()


def test_lib_routes_both_write_sites_through_due_write_disable_user_extensions():
    """install/uninstall must not write disable-user-extensions directly.

    Parameters: none.
    Returns: None.
    """
    print("parameters=none")
    lib = (ROOT / "lib" / "monitor_hotkeys.sh").read_text(encoding="utf-8")
    assert "DISABLE_USER_EXTENSIONS" in lib
    assert "due_write_disable_user_extensions() {" in lib
    for fn in ("install_monitor_extension_core() {", "uninstall_monitor_window_hotkeys() {"):
        body = lib[lib.index(fn):]
        body = body[: body.index("\n}\n")]
        assert "due_write_disable_user_extensions" in body, fn
        direct = [
            line
            for line in body.splitlines()
            if "gsettings set" in line and "disable-user-extensions" in line
        ]
        assert direct == [], f"{fn} must not write the key directly: {direct}"
    print(None)



_PROBE_SCRIPT = r'''set -uo pipefail
SCRIPT_DIR="$1"
INSTALL_LOG_DIR="$4"
INSTALL_LOG_FILE="$4/install.log"
source "$1/lib/bash_logging.sh"
source "$1/lib/monitor_hotkeys.sh"
TARGET_HOME="$2"
TARGET_USER="$(id -un)"
CALL_LOG="$3"
run_as_target() { printf '%s\n' "$*" >>"$CALL_LOG"; }
msg() { :; }
ensure_mwh_bin() { return 1; }

: >"$CALL_LOG"
rc=0
due_write_disable_user_extensions || rc=$?
printf 'helper_default_rc=%s\n' "$rc"
printf 'helper_default_writes=%s\n' "$(grep -c 'disable-user-extensions' "$CALL_LOG" || true)"

: >"$CALL_LOG"
rc=0
DISABLE_USER_EXTENSIONS=on due_write_disable_user_extensions || rc=$?
printf 'helper_on_rc=%s\n' "$rc"
printf 'helper_on_writes=%s\n' "$(grep -c 'disable-user-extensions' "$CALL_LOG" || true)"

: >"$CALL_LOG"
rc=0
DISABLE_USER_EXTENSIONS=off due_write_disable_user_extensions || rc=$?
printf 'helper_off_rc=%s\n' "$rc"
printf 'helper_off_writes=%s\n' "$(grep -c 'disable-user-extensions' "$CALL_LOG" || true)"

: >"$CALL_LOG"
rc=0
DISABLE_USER_EXTENSIONS=bogus due_write_disable_user_extensions || rc=$?
printf 'helper_bad_rc=%s\n' "$rc"
printf 'helper_bad_writes=%s\n' "$(grep -c 'disable-user-extensions' "$CALL_LOG" || true)"

: >"$CALL_LOG"
rc=0
DISABLE_USER_EXTENSIONS=off uninstall_monitor_window_hotkeys >/dev/null 2>&1 || rc=$?
printf 'uninstall_off_rc=%s\n' "$rc"
printf 'uninstall_off_writes=%s\n' "$(grep -c 'disable-user-extensions' "$CALL_LOG" || true)"

: >"$CALL_LOG"
rc=0
DISABLE_USER_EXTENSIONS=bogus uninstall_monitor_window_hotkeys >/dev/null 2>&1 || rc=$?
printf 'uninstall_bad_rc=%s\n' "$rc"
printf 'uninstall_bad_writes=%s\n' "$(grep -c 'disable-user-extensions' "$CALL_LOG" || true)"
'''


def _probe_script() -> str:
    """Return the embedded bash probe script source.

    Parameters: none.
    Returns: the probe script source string.
    """
    print("parameters=none")
    print(_PROBE_SCRIPT)
    return _PROBE_SCRIPT


def _run_probe(home, call_log, log_dir) -> subprocess.CompletedProcess:
    """Run the DISABLE_USER_EXTENSIONS probe script in an isolated bash process.

    Parameters: home - isolated target home; call_log - fake run_as_target call log; log_dir - installer log dir.
    Returns: the completed probe process.
    """
    print(f"parameters={home}, call_log={call_log}, log_dir={log_dir}")
    env = os.environ.copy()
    env.pop("DISABLE_USER_EXTENSIONS", None)
    result = subprocess.run(
        ["bash", "-c", _probe_script(), "test", str(ROOT), str(home), str(call_log), str(log_dir)],
        capture_output=True,
        text=True,
        check=False,
        env=env,
    )
    print(result)
    return result


def _assert_probe_outcomes(out: str) -> None:
    """Assert the probe's printed helper/uninstall rc and write counts.

    Parameters: out - captured probe stdout.
    Returns: None.
    """
    print(f"parameters={out}")
    assert "helper_default_rc=0" in out
    assert "helper_default_writes=1" in out
    assert "helper_on_rc=0" in out
    assert "helper_on_writes=1" in out
    assert "helper_off_rc=0" in out
    assert "helper_off_writes=0" in out
    assert "helper_bad_rc=2" in out
    assert "helper_bad_writes=0" in out
    assert "uninstall_off_rc=0" in out
    assert "uninstall_off_writes=0" in out
    assert "uninstall_bad_rc=2" in out
    assert "uninstall_bad_writes=0" in out
    print(None)


def _assert_probe_log(log_dir) -> None:
    """Assert the install log records the off-skip and invalid-value rejection.

    Parameters: log_dir - installer log directory containing install.log.
    Returns: None.
    """
    print(f"parameters={log_dir}")
    log_text = (log_dir / "install.log").read_text(encoding="utf-8")
    assert "DISABLE_USER_EXTENSIONS=off" in log_text
    assert "invalid DISABLE_USER_EXTENSIONS value 'bogus'" in log_text
    print(None)


def test_disable_user_extensions_env_option_gates_the_write(tmp_path):
    """unset/on writes, off skips with a log line, invalid is rejected with 2.

    Parameters: tmp_path - pytest temp dir for the isolated home and logs.
    Returns: None.
    """
    print(f"parameters={tmp_path}")
    home = tmp_path / "home"
    home.mkdir()
    call_log = tmp_path / "calls.log"
    call_log.write_text("")
    log_dir = tmp_path / "logs"
    result = _run_probe(home, call_log, log_dir)
    print(result)
    assert result.returncode == 0, result.stderr
    _assert_probe_outcomes(result.stdout)
    _assert_probe_log(log_dir)
    print(None)
