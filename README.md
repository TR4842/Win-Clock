# Win Clock

A small, native Windows desktop clock inspired by the [Desktop Clock Widget](https://github.com/nicocodes9/desktop-clock-widget). It shows the weekday, date, and time on the desktop with a transparent background, click-through behavior, and a notification-area menu for controls.

## Why this is lightweight

- Written in Rust and uses the Windows desktop APIs directly: no Electron, browser engine, webview, or third-party Rust crates.
- Uses Windows' built-in GDI+ only when it needs to redraw the transparent text.
- Sleeps between clock updates: once a minute by default, or once a second only when seconds are enabled.
- Release builds use size optimization, link-time optimization, and stripping.

## Features

- Transparent, frameless, non-topmost clock with click-through enabled by default.
- Optional weekday, date, time, 24-hour format, and seconds.
- Long, short, and ISO date formats; date/time follow the current Windows locale.
- Font, font size, color, opacity, alignment, and screen position are configurable.
- Notification-area menu to show/hide the clock, open Settings, and quit.
- Optional per-user **Start with Windows** registration. It does not require administrator access.
- Optional **Start hidden at login** and **Hide from taskbar** settings. A tray icon remains available for showing the clock or opening Settings.
- Settings are saved in `%APPDATA%\Win-Clock\config.ini`.

## Build on Windows

Install the stable Rust toolchain with the MSVC target, then run:

```powershell
cargo test
cargo build --release
```

The executable is `target\release\win-clock.exe`. No additional runtime or package installation is required; Windows provides the UI and drawing libraries.

To build from another operating system, install the Windows target and a compatible MSVC linker/toolchain first:

```sh
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

## Use

1. Launch `win-clock.exe`. The widget appears near the upper-middle of the primary monitor, matching the reference widget's placement.
2. Right-click the notification-area icon and choose **Settings...** to customize the clock.
3. Use **Show clock** / **Hide clock** from the tray menu to toggle the desktop display.
4. Enable **Start with Windows** to add or remove the current-user Run entry. Enable **Start hidden at login** if the app should stay in the notification area until you show the clock.
5. Choose **Quit** in the tray menu to exit.

The widget is click-through by default so desktop icons and windows remain usable. Turn off **Click-through** if you want mouse interaction on the widget; the tray menu is still the reliable way to reach Settings.

## Settings

The Settings window lets you change:

- Visible weekday/date/time rows, 12/24-hour time, and seconds.
- Font family, size, text color (`#RRGGBB`), and opacity.
- Date format, horizontal alignment, vertical position, and X/Y offsets.
- Click-through, taskbar visibility, startup, and hidden-at-login behavior.

The clock stays on the primary monitor's work area. Position is clamped to the screen so it cannot be accidentally placed completely off-screen.

## GitHub Releases

A Windows x64 release can be published automatically by pushing a version tag:

```sh
git tag v0.1.0
git push origin v0.1.0
```

The **Release** workflow runs the tests, builds the optimized executable, and creates a GitHub Release containing `Win-Clock.exe` and `Win-Clock-v0.1.0-windows-x64.zip`. You can also run **Actions → Release → Run workflow** and enter a tag; if that tag does not exist yet, it is created at the selected ref. When publishing an existing tag manually, select that same tag in the workflow's ref picker.

## License

MIT. See [LICENSE](LICENSE).
