# The app icon

An Evoly swimming for the refuge. Sources: `docs/design/svg/icon`. There are three drawings: full
detail from 96 px, a calmer one from 32 to 64 px, and one with only body, eyes and tail below that.

| File | For |
|---|---|
| `packaging/icon/revolution.ico` | Windows: 16, 20, 24, 32, 40, 48, 64, 96, 128, 256 px |
| `packaging/icon/revolution.icns` | macOS: up to 1024 px, with the margin and shadow of the macOS grid |
| `packaging/icon/png` | Linux, web, store pages: 16 to 1024 px, and an uncut square |
| `assets/icon/window.png` | the icon of the running window, 256 px |
| `packaging/steam/shortcut-icon-512.png` | Steam: Shortcut Icon |
| `packaging/steam/app-icon-184.jpg` | Steam: App Icon |
| `packaging/steam/mac-icon.icns` | Steam: Mac Icon |
| `packaging/steam/achievements` | Steam: both pictures of every achievement at 256 px, coloured and grey, named after the achievement's name at the store (`scripts/steam-icons.sh` renders them from the badges) |

## Wiring it up

**Status:** built as described here. The `.exe` icon comes from `crates/game_app/build.rs`,
the window icon from `crates/game_app/src/plugins/icon.rs`, the macOS bundle from
`scripts/bundle-macos.sh` (`rdt bundle-mac`) with `packaging/macos/Info.plist`. The Windows
parts are not verified on a Windows machine yet.

- **Windows, the `.exe`:** a build script of `game_app` embeds the `.ico` as a resource, for example with
  the `winresource` crate, and only when the target is Windows. Explorer and shortcuts show it.
- **The running window, Windows and Linux:** Bevy 0.20 has no setting for it. Get the window from
  `bevy::winit::WINIT_WINDOWS` in a startup system and call `set_window_icon` with the pixels of
  `assets/icon/window.png`. This runs on the main thread only.
- **macOS:** the icon belongs to the `.app` bundle: put the `.icns` into `Contents/Resources` and name it in
  `Info.plist` as `CFBundleIconFile`. `cargo run` has no bundle and keeps the default icon.
- The Steam pictures carry the name the store knows the achievement by (`AchievementId::api_name`), for example `TAR_PIT_ACHIEVED.png`.
