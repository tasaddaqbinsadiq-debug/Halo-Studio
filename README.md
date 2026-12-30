# Halo Studio

![Status](https://img.shields.io/badge/status-INCOMPLETE-e69c44?style=flat-square)
![Platform](https://img.shields.io/badge/platform-Windows%20x64-477de9?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-1.88-25282e?style=flat-square)

> **INCOMPLETE · Work in progress**  
> Version 2.0 is an unsigned development preview. Windows integration and performance still need testing on real PCs.

Halo Studio is a desktop customization utility written in Rust. It combines a floating app dock, an animated anime-eye notch, local video wallpapers, synchronized lyrics and window styling in one native Windows app.

![Rendered preview of Halo Studio showing the Moonveil scene, notch, floating dock and accent controls](docs/preview.png)

[Eye animation preview](docs/eyes.mp4) · [Setup guide](docs/START-HERE.txt) · [Development build and sample wallpaper](dist/Halo-Studio-2.0-x64.zip)

## Features in development

| Area | Controls |
| --- | --- |
| Anime notch | Three eye styles, blinking, cursor tracking, playback controls and a focus timer |
| Taskbar and dock | Split islands, app pins, window previews, hover zoom and optional taskbar auto-hide |
| Wallpapers | Six still scenes, local video playlists, rotation and battery-aware playback |
| Lyrics | Local LRC pairing, timing adjustment and a floating two-line display |
| Windows | Mica, Acrylic, border colors and corners on compatible windows |
| Widgets and profiles | Clock, CPU and RAM meters, focus sessions and saved setups |

## What remains incomplete

- [ ] Verify the taskbar, dock, notch and wallpaper host on Windows 10 and 11.
- [ ] Test shell restoration after Explorer restarts and unexpected exits.
- [ ] Measure idle memory, CPU, video playback and battery use on integrated graphics.
- [ ] Check lyric timing and media controls with different Windows players.
- [ ] Test mixed-DPI and multi-monitor setups. Overlays currently target the primary display.

The Windows x64 build cross-compiled successfully and 19 portable tests passed. The images and animation show design renders. Actual Windows behavior may differ. Some apps cover system backdrops, and Windows 11 build 22621 or later is needed for the full backdrop controls.

## Build from source

With a Windows x64 Rust toolchain, run these commands from the repository root.

```sh
cargo test --locked
cargo build --release --locked
```

The default Windows build produces `target/release/Halo.exe`. The packaged preview uses the filename `Halo-Studio.exe`. Extract the full ZIP to use the bundled Moonveil video. Select **Wallpapers → Add video** and choose `Moonveil.mp4`.

## Controls

| Shortcut | Action |
| --- | --- |
| Ctrl + Alt + H | Show or hide settings |
| Ctrl + Alt + N | Toggle the notch |
| Ctrl + Alt + P | Pause or resume effects |
| 1–8 | Switch pages while settings have focus |

Use **Quit** in the tray menu to exit and request restoration of the taskbar and window effects. Hold Shift while opening a stopped copy to load defaults.

## Project layout

- `src/win/` contains the native shell, rendering, media and wallpaper integration.
- `src/model.rs` holds settings, timing and power rules.
- `src/ui.rs` and `src/art.rs` draw the controls, eyes and scenes.
- `examples/motion.rs` generates the sample animation frames.
- `Notices/` contains dependency notices.

Design references include [Smooth](https://github.com/fursonek/smooth), [Lite Wallpaper](https://github.com/HM-dev3/lite-wallpaper) and [Notch Hub](https://www.youtube.com/watch?v=SV2ma5uGASM).
