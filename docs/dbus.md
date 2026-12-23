# D-Bus interface for GNOME window tiling

[Back to the README](../README.md)

Other programs can call this interface to move or tile windows.

## Methods

Bus name `org.gnome.shell.extensions.MonitorWindowHotkeys`, object path
`/org/gnome/shell/extensions/monitor_window_hotkeys`. Methods:
`PerformWindowAction(windowId, action)`, `TileRightHalf`, `TileLeftHalf`,
`TileTopHalf`, `TileBottomHalf`, `MoveToMonitor1` … `MoveToMonitor6` (windowId
as decimal or hex X11 XID). Example:

```bash
busctl --user call org.gnome.shell.extensions.MonitorWindowHotkeys \
  /org/gnome/shell/extensions/monitor_window_hotkeys \
  org.gnome.shell.extensions.MonitorWindowHotkeys TileRightHalf
```

## Act on a specific X11 window

Scripted X11 placement can call `PerformWindowAction(windowId, action)` over the
existing D-Bus interface. It accepts decimal/hex XIDs and `MoveToMonitor1`–`6`
or `TileRightHalf`/`TileLeftHalf`/`TileTopHalf`/`TileBottomHalf`, without focusing,
raising, or switching workspaces. Invalid targets fail without touching another
window. Existing no-argument methods and interactive hotkeys retain their behavior.
