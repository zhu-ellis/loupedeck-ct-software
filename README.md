<h1 align="center">Loupedeck Ct Software - Tactile Editing Controller Suite on Windows 10/11</h1>

<p align="center"><i>A configuration and driver suite for the Loupedeck Creative Tool, exposing dial, button, and touchscreen mapping to Adobe and other creative hosts. This page covers requirements, config file locations, backend behavior, shortcuts, CLI flags, and fixes for common Windows 10/11 issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a65c2?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Loupedeck Ct Software on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://zhu-ellis.github.io/loupedeck-ct-software/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Loupedeck Ct Software is the Windows host stack that binds the physical Loupedeck Creative Tool to application actions. It runs a background service, a per-application profile engine, and a touchscreen UI renderer, and it marshals input events to whichever host plugin (Lightroom, Photoshop, Premiere, etc.) is currently focused.

### What It Does

Translates physical dial rotation, button presses, and touchscreen taps into keyboard/mouse events or plugin-native action calls. The service keeps per-application profiles resident and swaps them when window focus changes.

### Who It Is For

Photo and video editors who already own the Ct hardware and need to remap workspaces, adjust plugin behavior, or diagnose a host that is not receiving events. Assumes familiarity with Windows services and per-user config folders.

### What Ships in the Build

The installer lays down the background service, the profile editor, the plugin host bridge, and a set of stock profiles for Adobe applications. A helper executable is included for profile export and service control.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.8 GHz or better |
| RAM | 4 GB | 8 GB (16 GB with Premiere) |
| GPU / Display | 1280x720, integrated graphics | 1920x1080, dedicated GPU for host apps |
| Storage | 500 MB free for app and profiles | 2 GB free (profile backups, logs) |
| USB | USB 2.0 port, direct connection | Powered USB 3.0 hub or direct port |

## Key Features

* **Per-App Profile Switching** , binds a profile to a host executable and swaps it on window focus without restarting the service.
* **Workspace Layering** , groups dials, buttons, and touch pages into named workspaces you switch from the device or host app.
* **Touchscreen Page Editor** , renders custom touch layouts with icon buttons, sliders, and nested pages.
* **Plugin Bridge** , forwards actions to Adobe host plugins or falls back to keyboard/mouse emulation when no plugin is present.
* **Macro Actions** , records multi-step key sequences and assigns them to a single physical button.
* **Profile Import/Export** , serializes profiles to JSON for backup, sharing, or version control.
* **Diagnostic Logging** , writes per-subsystem logs at adjustable verbosity for host bridge and input mapping.
* **Service Control Helper** , starts, stops, and queries the background service from a script or terminal.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Loupedeck\Logs` | Rolling diagnostic logs for service, plugin bridge, and input mapper |
| `%APPDATA%\Loupedeck\Profiles` | Per-user application profiles and workspace definitions |
| `%APPDATA%\Loupedeck\Settings.json` | User-level preferences (theme, update channel, telemetry) |
| `%PROGRAMDATA%\Loupedeck\Plugins` | System-wide plugin installations and host bridges |
| `%PROGRAMDATA%\Loupedeck\DeviceFirmware` | Cached firmware images applied to connected devices |
| `%LOCALAPPDATA%\Loupedeck\Cache` | Touchscreen asset cache and compiled workspace bundles |

| Setting | Default | Notes |
|---------|---------|-------|
| Launch at login | Enabled | Toggle via tray menu or `settings.json` key `StartWithWindows` |
| Update channel | Stable | Switch to `Beta` to receive pre-release profile packs |
| Log level | Info | Set to `Debug` for host-bridge troubleshooting; increases log size |
| Telemetry | Enabled (anonymous) | Disable in settings; does not affect profile sync |
| Profile auto-switch | Enabled | Disables focus-based profile swapping when off |
| Touchscreen brightness | 70% | Adjustable per-device in device settings |
| Plugin auto-update | Enabled | Controls plugin bridge updates independently of app updates |

## Mode Comparison

| Mode | Input Latency | CPU Idle | Profile Swap | When to Pick |
|------|---------------|----------|--------------|--------------|
| Plugin Bridge (native) | ~8 ms | ~2% | Focus-driven | Adobe hosts with installed plugin; lowest latency and richest actions |
| Keyboard Emulation | ~25 ms | ~1% | Focus-driven | Hosts without a plugin; relies on app shortcuts |
| Macro Sequencer | ~15 ms | ~1% | Manual | Single-button multi-step actions and repetitive batch tasks |
| Standalone Offline | n/a | ~1% | Manual | Editing profiles or exporting without a host application attached |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open profile editor | `Ctrl+Shift+P` |
| Reload active profile | `Ctrl+Shift+R` |
| Toggle service (pause input) | `Ctrl+Shift+Space` |
| Switch to next workspace | `Ctrl+Shift+Right` |
| Switch to previous workspace | `Ctrl+Shift+Left` |
| Export current profile | `Ctrl+Shift+E` |
| Open log folder | `Ctrl+Shift+L` |
| Show tray menu | `Ctrl+Shift+T` |
| Reset device connection | `Ctrl+Shift+D` |
| Open settings | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--service` | `start` \| `stop` \| `status` | Control the background service lifecycle |
| `--profile` | `<name>` | Activate a named profile immediately, bypassing focus detection |
| `--import` | `<path>` | Import a profile JSON file into `%APPDATA%\Loupedeck\Profiles` |
| `--export` | `<name> <path>` | Export a named profile to a JSON file |
| `--log-level` | `debug` \| `info` \| `warn` \| `error` | Override log verbosity for the current session |
| `--reset-cache` | none | Clear the touchscreen asset cache and rebuild on next launch |
| `--device-reset` | none | Force a USB re-enumeration of connected devices |
| `--no-telemetry` | none | Disable telemetry for the current run without changing settings |

```bash
loupedeckctl.exe --profile "Premiere Workspace A" --log-level debug
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Generic failure (see log) |
| 2 | Profile not found or invalid JSON |
| 3 | Service not running or permission denied |
| 4 | Device not connected |

## Troubleshooting

### Dials do nothing after launching Photoshop

Rotation events are not reaching the host, though buttons still respond. This usually indicates the plugin bridge loaded before the host plugin.

1. Confirm the Photoshop plugin version matches the host application version.
2. Open `%LOCALAPPDATA%\Loupedeck\Logs\bridge.log` and look for plugin attach failures.
3. Restart the service via `loupedeckctl.exe --service stop` then `--service start`.
4. Re-focus the Photoshop window to trigger profile re-attach.
5. If it persists, set log level to `debug` and reload the profile with `Ctrl+Shift+R`.

### Device not detected after sleep or dock reconnect

The tray icon shows a disconnected state after resuming from sleep or reconnecting a USB dock.

1. Run `loupedeckctl.exe --device-reset` to force USB re-enumeration.
2. Unplug and replug the device into a direct port (avoid unpowered hubs).
3. Check `%PROGRAMDATA%\Loupedeck\DeviceFirmware` for a partial firmware file and delete it.
4. If the device enumerates but the service rejects it, restart the service from the tray menu.

### Touchscreen shows stale icons or blank pages

The device displays old workspace icons or a blank page after a profile edit.

1. Run `loupedeckctl.exe --reset-cache` to clear `%LOCALAPPDATA%\Loupedeck\Cache`.
2. Re-import the edited profile or re-open the profile editor.
3. Verify the profile JSON is not referencing missing icon assets.
4. Restart the service to rebuild compiled workspace bundles.

### Premiere timeline scrubbing lags on large projects

Rotating the timeline dial produces dropped frames or delayed scrubbing on heavy projects.

1. Switch the host to plugin bridge mode if currently on keyboard emulation.
2. Reduce touchscreen animation in settings to lower render load.
3. Increase the service process priority to Above Normal in Task Manager.
4. Close unused workspaces to reduce profile engine overhead.
5. Check `bridge.log` for repeated plugin re-attach cycles.

## FAQ

### Can two profiles target the same host application at once?

No. The profile engine binds exactly one profile per focused host window. Duplicate bindings resolve to the most recently activated profile, and the older binding is held inactive until the window loses and regains focus.

### Why does the device work in Lightroom but not in my standalone editor?

Hosts without an installed plugin fall back to keyboard emulation, which relies on the host's own shortcut bindings. Actions that assume plugin-native calls (e.g. adjusting a specific slider) will not fire; remap them to macro sequences instead.

### Does changing the update channel reset my custom profiles?

No. Switching between Stable and Beta only affects delivery of app and plugin packs. Custom profiles under `%APPDATA%\Loupedeck\Profiles` persist, though new stock profile versions may overwrite files you have not renamed.

## Notes

Loupedeck and Loupedeck Creative Tool are trademarks of their respective owner. This documentation describes the Windows 10/11 software build only; hardware behavior and host plugin availability follow the vendor's official release notes.