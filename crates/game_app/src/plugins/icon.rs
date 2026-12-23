//! The picture of the window in the task bar and the title bar (Windows, Linux). The
//! executable's own icon is a resource (`build.rs`), and macOS takes its icon from the
//! `.app` bundle: there this changes nothing.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::winit::WINIT_WINDOWS;
use winit::window::Icon;

/// Where the picture is, below `assets/`.
const PICTURE: &str = "icon/window.png";

/// The pixels of `image` as an icon takes them: four bytes each, row by row. `None` for
/// a picture in another layout or without pixels.
fn pixels(image: &Image) -> Option<(Vec<u8>, u32, u32)> {
    let (width, height) = (image.width(), image.height());
    let data = image.data.as_ref()?;
    let wanted = usize::try_from(width.checked_mul(height)?.checked_mul(4)?).ok()?;
    (wanted > 0 && data.len() == wanted).then(|| (data.clone(), width, height))
}

/// Gives the window its picture as soon as the picture is loaded, once. The windows
/// of the system live on the main thread, which the marker asks for.
pub(crate) fn set(
    windows: Query<Entity, With<PrimaryWindow>>,
    server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut picture: Local<Option<Handle<Image>>>,
    mut done: Local<bool>,
    _main_thread: NonSendMarker,
) {
    if *done {
        return;
    }
    let handle = picture.get_or_insert_with(|| server.load(PICTURE));
    let Some(image) = images.get(&*handle) else { return };
    let Ok(entity) = windows.single() else { return };
    // Whatever happens now, it happens once: a picture that is no icon stays none.
    *done = true;
    let icon =
        pixels(image).and_then(|(data, width, height)| Icon::from_rgba(data, width, height).ok());
    WINIT_WINDOWS.with_borrow(|all| {
        if let Some(window) = all.get_window(entity) {
            window.set_window_icon(icon);
        }
    });
    *picture = None;
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

    use super::*;

    fn image(width: u32, height: u32, data: Vec<u8>) -> Image {
        let size = Extent3d { width, height, depth_or_array_layers: 1 };
        let mut image = Image::new_fill(
            size,
            TextureDimension::D2,
            &[0, 0, 0, 0],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.data = Some(data);
        image
    }

    #[test]
    fn a_picture_becomes_an_icon_only_with_four_bytes_a_pixel() {
        let (data, width, height) = pixels(&image(2, 3, vec![7; 24])).expect("2 x 3 pixels");
        assert_eq!((data.len(), width, height), (24, 2, 3), "all of it, with its size");
        assert!(Icon::from_rgba(data, width, height).is_ok(), "and the window takes it");
        assert!(pixels(&image(2, 3, vec![7; 18])).is_none(), "three bytes a pixel are no icon");
        assert!(pixels(&image(2, 3, Vec::new())).is_none(), "nor is a picture without pixels");
    }

    #[test]
    fn the_icons_of_the_window_the_executable_and_the_bundle_are_in_the_repository() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for file in [
            format!("assets/{PICTURE}"),
            "packaging/icon/revolution.ico".to_owned(),
            "packaging/icon/revolution.icns".to_owned(),
            "packaging/macos/Info.plist".to_owned(),
        ] {
            assert!(root.join(&file).is_file(), "{file} is missing");
        }
    }
}
