//! Shows the `PixelCanvas` on screen, scaled with hard pixel edges,
//! letterboxed to fit the window, and optionally overlaid with scanlines (the
//! tetris look; a setting in Skyfire).
//!
//! The scale is a whole number of device pixels per frame pixel, so every
//! art pixel comes out one width (principle 2 of the `rustgame-pixel-art`
//! skill). Where the largest whole factor would leave too much of the
//! screen empty ([`WHOLE_SHARE`]), the frame fills the fitted box by sharp
//! bilinear instead: enlarged nearest to the next whole factor, then
//! smoothed down, so only a 1 px seam per art pixel blends ([`shown`]).
//! The screen gets the canvas's fine pixels (its logical size times its
//! render scale, see [`Canvas`]); the scanlines follow its logical rows,
//! so they look the same at any scale.
//!
//! On the desktop the canvas is uploaded to a texture each frame and drawn by
//! bevy's renderer (`gpu`). In the browser it is drawn with the page
//! canvas's 2D context instead (`web_display`): on Firefox for Android,
//! bevy's WebGL2 draws silently produced nothing (see
//! `plans/claude/mobile-black-screen.md`), and one scaled image needs no GPU
//! pipeline.

use bevy::prelude::*;

use crate::canvas::Canvas;
pub use touch::shown::{Scaling, Shown, WHOLE_SHARE, shown, shown_logical};

/// Darkening of every other screen row, as alpha of a black line:
/// 1 - 190/255, the factor the Python tetris multiplies by.
const SCANLINE_ALPHA: u8 = 65;

/// The canvas games draw on each frame.
#[derive(Resource, Debug)]
pub struct PixelCanvas {
    pub canvas: Canvas,
    /// Overlay scanlines, one dark line per logical row; a game may let
    /// the player switch them each frame.
    pub scanlines: bool,
}

/// Two screen rows per canvas row: clear, then a translucent black line.
/// RGBA pixels of a 1 x (2 * `canvas_height`) image.
pub fn scanline_pixels(canvas_height: i32) -> Vec<u8> {
    (0..canvas_height * 2)
        .flat_map(|row| {
            if row % 2 == 1 {
                [0, 0, 0, SCANLINE_ALPHA]
            } else {
                [0, 0, 0, 0]
            }
        })
        .collect()
}

pub(crate) fn plugin(app: &mut App) {
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(crate::web_display::plugin);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(gpu::plugin);
}

/// The desktop display: one texture and two sprites drawn by bevy.
///
/// [`Scaling::Whole`]: the texture is the frame, sampled nearest, on a
/// sprite k times its size placed on whole physical pixels.
/// [`Scaling::Sharp`]: the texture is the frame already enlarged by the
/// sharp factor on the CPU (whole runs and rows copied), sampled
/// bilinear down to the fitted box: bilinear minification by less than
/// 2x reads only the 2 x 2 texels round each pixel, so only the seams
/// between frame pixels blend.
#[cfg(not(target_arch = "wasm32"))]
mod gpu {
    use bevy::asset::RenderAssetUsages;
    use bevy::image::ImageSampler;
    use bevy::prelude::*;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    use bevy::window::PrimaryWindow;

    use super::{PixelCanvas, Scaling, scanline_pixels, shown};
    use crate::canvas::Canvas;

    #[derive(Resource)]
    struct DisplayImages {
        canvas: Handle<Image>,
        scanlines: Handle<Image>,
        /// Texels a side each frame pixel takes in `canvas`.
        factor: u32,
    }

    #[derive(Component)]
    struct CanvasSprite;

    #[derive(Component)]
    struct ScanlineSprite;

    pub(super) fn plugin(app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(PostUpdate, present);
    }

    fn texture(width: i32, height: i32, pixels: Vec<u8>, sampler: ImageSampler) -> Image {
        let mut image = Image::new(
            Extent3d {
                width: width as u32,
                height: height as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = sampler;
        image
    }

    /// A texture of the canvas's fine pixels, each `factor` x `factor`
    /// texels: sampled nearest at 1, bilinear (the sharp path) above.
    pub(super) fn canvas_image(canvas: &Canvas, factor: u32) -> Image {
        let (width, height) = canvas.fine_size();
        let mut pixels = Vec::new();
        enlarge(
            canvas.pixels(),
            width as usize,
            factor as usize,
            &mut pixels,
        );
        let sampler = if factor > 1 {
            ImageSampler::linear()
        } else {
            ImageSampler::nearest()
        };
        let f = factor as i32;
        texture(width * f, height * f, pixels, sampler)
    }

    /// `pixels` (RGBA rows `width` wide) with each pixel made `factor` x
    /// `factor`, into `out` (its buffer reused): runs and whole rows
    /// copied, no per-pixel maths.
    pub(super) fn enlarge(pixels: &[u8], width: usize, factor: usize, out: &mut Vec<u8>) {
        out.clear();
        if factor <= 1 || width == 0 {
            out.extend_from_slice(pixels);
            return;
        }
        let row = width * 4;
        let big_row = row * factor;
        out.reserve(pixels.len() * factor * factor);
        for line in pixels.chunks_exact(row) {
            let start = out.len();
            for pixel in line.as_chunks::<4>().0 {
                for _ in 0..factor {
                    out.extend_from_slice(pixel);
                }
            }
            for _ in 1..factor {
                out.extend_from_within(start..start + big_row);
            }
        }
    }

    fn scanline_image(canvas_height: i32) -> Image {
        let pixels = scanline_pixels(canvas_height);
        texture(1, canvas_height * 2, pixels, ImageSampler::nearest())
    }

    fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, canvas: Res<PixelCanvas>) {
        let handles = DisplayImages {
            canvas: images.add(canvas_image(&canvas.canvas, 1)),
            scanlines: images.add(scanline_image(canvas.canvas.height())),
            factor: 1,
        };
        commands.spawn((Camera2d, Msaa::Off));
        commands.spawn((CanvasSprite, Sprite::from_image(handles.canvas.clone())));
        commands.spawn((
            ScanlineSprite,
            Sprite::from_image(handles.scanlines.clone()),
            Transform::from_xyz(0.0, 0.0, 1.0),
        ));
        commands.insert_resource(handles);
    }

    /// The sprites' size and centre in world units (logical pixels, y
    /// up, origin at the window's centre) for a box in physical pixels
    /// on a `physical` window of `ratio` physical pixels a logical one.
    pub(super) fn placement(
        (x, y, w, h): (f32, f32, f32, f32),
        physical: (f32, f32),
        ratio: f32,
    ) -> (Vec2, Vec2) {
        let size = Vec2::new(w, h) / ratio;
        let centre = Vec2::new(
            x + w / 2.0 - physical.0 / 2.0,
            physical.1 / 2.0 - y - h / 2.0,
        );
        (size, centre / ratio)
    }

    type FrameParts<'a> = (&'a mut Sprite, &'a mut Transform);
    type LineParts<'a> = (&'a mut Sprite, &'a mut Transform, &'a mut Visibility);

    fn present(
        canvas: Res<PixelCanvas>,
        mut handles: ResMut<DisplayImages>,
        mut images: ResMut<Assets<Image>>,
        window: Single<&Window, With<PrimaryWindow>>,
        mut frame: Single<FrameParts, (With<CanvasSprite>, Without<ScanlineSprite>)>,
        mut lines: Single<LineParts, With<ScanlineSprite>>,
    ) {
        let (width, height) = canvas.canvas.fine_size();
        let rows = canvas.canvas.height();
        let physical = window.physical_size().as_vec2();
        let on_screen = shown(physical.x, physical.y, width as f32, height as f32);
        let factor = match on_screen.scaling {
            Scaling::Whole(_) => 1,
            Scaling::Sharp(k) => k,
        };
        let (frame_sprite, frame_place) = &mut *frame;
        let (lines_sprite, lines_place, visibility) = &mut *lines;
        let wanted = UVec2::new(width as u32 * factor, height as u32 * factor);
        let same = handles.factor == factor
            && images
                .get(&handles.canvas)
                .is_some_and(|image| image.size() == wanted);
        if !same {
            // A new size (the phone was turned) or a new scaling: new
            // textures, old ones dropped.
            let old = std::mem::replace(
                &mut *handles,
                DisplayImages {
                    canvas: images.add(canvas_image(&canvas.canvas, factor)),
                    scanlines: images.add(scanline_image(rows)),
                    factor,
                },
            );
            images.remove(&old.canvas);
            images.remove(&old.scanlines);
            frame_sprite.image = handles.canvas.clone();
            lines_sprite.image = handles.scanlines.clone();
        } else if canvas.is_changed()
            && let Some(mut image) = images.get_mut(&handles.canvas)
        {
            // Into the texture's own bytes: no new buffer a frame.
            let data = image.data.get_or_insert_with(Vec::new);
            enlarge(
                canvas.canvas.pixels(),
                width as usize,
                factor as usize,
                data,
            );
        }

        let ratio = window.scale_factor();
        let (size, centre) = placement(on_screen.rect(), (physical.x, physical.y), ratio);
        for (sprite, place) in [
            (&mut **frame_sprite, &mut **frame_place),
            (&mut **lines_sprite, &mut **lines_place),
        ] {
            if sprite.custom_size != Some(size) {
                sprite.custom_size = Some(size);
            }
            if place.translation.truncate() != centre {
                place.translation.x = centre.x;
                place.translation.y = centre.y;
            }
        }
        visibility.set_if_neq(if canvas.scanlines {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanlines_darken_every_second_row() {
        let pixels = scanline_pixels(2);
        let alphas: Vec<u8> = pixels.chunks(4).map(|p| p[3]).collect();
        assert_eq!(alphas, [0, SCANLINE_ALPHA, 0, SCANLINE_ALPHA]);
    }

    #[test]
    fn canvas_image_matches_the_canvas() {
        let image = gpu::canvas_image(&Canvas::new(4, 3), 1);
        assert_eq!(image.size(), UVec2::new(4, 3));
        assert_eq!(image.data.as_deref(), Some(Canvas::new(4, 3).pixels()));
    }

    #[test]
    fn the_screen_gets_the_fine_pixels() {
        let canvas = Canvas::with_scale(4, 3, 2);
        let image = gpu::canvas_image(&canvas, 1);
        assert_eq!(image.size(), UVec2::new(8, 6));
        assert_eq!(image.data.as_deref(), Some(canvas.pixels()));
    }

    #[test]
    fn the_sharp_texture_is_each_pixel_made_a_block() {
        let mut canvas = Canvas::new(3, 2);
        canvas.set(1, 0, (200, 10, 20));
        canvas.set(2, 1, (5, 6, 7));
        let image = gpu::canvas_image(&canvas, 3);
        assert_eq!(image.size(), UVec2::new(9, 6));
        let data = image.data.expect("pixels");
        for y in 0..6 {
            for x in 0..9 {
                let at = (y * 9 + x) * 4;
                let src = ((y / 3) * 3 + x / 3) * 4;
                assert_eq!(&data[at..at + 4], &canvas.pixels()[src..src + 4]);
            }
        }
        // Enlarging into a used buffer replaces what it held.
        let mut out = vec![9; 7];
        gpu::enlarge(canvas.pixels(), 3, 1, &mut out);
        assert_eq!(out, canvas.pixels());
    }

    /// A screen case: name, page and frame (width, height), scaling.
    type Screen = (&'static str, (f32, f32), (f32, f32), Scaling);

    /// Real screens in device pixels, with the game canvas each shows
    /// (portrait canvases upright, landscape ones sideways), and the
    /// scaling expected (`plans/claude/display-whole-scale.md`).
    const SCREENS: &[Screen] = &[
        // Skyfire, Flap and Swarm on a 390 x 844 phone at DPR 3 and 2.
        (
            "skyfire 390x844@3",
            (1170.0, 2532.0),
            (256.0, 504.0),
            Scaling::Sharp(5),
        ),
        (
            "skyfire 390x844@2",
            (780.0, 1688.0),
            (256.0, 504.0),
            Scaling::Whole(3),
        ),
        (
            "skyfire 844x390@3",
            (2532.0, 1170.0),
            (560.0, 336.0),
            Scaling::Sharp(4),
        ),
        (
            "skyfire 844x390@2",
            (1688.0, 780.0),
            (560.0, 336.0),
            Scaling::Sharp(3),
        ),
        (
            "flap 390x844@3",
            (1170.0, 2532.0),
            (256.0, 400.0),
            Scaling::Sharp(5),
        ),
        (
            "flap 844x390@3",
            (2532.0, 1170.0),
            (640.0, 360.0),
            Scaling::Whole(3),
        ),
        (
            "swarm 390x844@3",
            (1170.0, 2532.0),
            (336.0, 600.0),
            Scaling::Sharp(4),
        ),
        (
            "swarm 390x844@2",
            (780.0, 1688.0),
            (336.0, 600.0),
            Scaling::Sharp(3),
        ),
        (
            "swarm 844x390@3",
            (2532.0, 1170.0),
            (720.0, 430.0),
            Scaling::Sharp(3),
        ),
        (
            "snake 390x844@3",
            (1170.0, 2532.0),
            (360.0, 640.0),
            Scaling::Whole(3),
        ),
        (
            "arena 412x915@2.625",
            (1082.0, 2402.0),
            (376.0, 640.0),
            Scaling::Sharp(3),
        ),
        // Desktops at DPR 1.
        (
            "skyfire 1280x720",
            (1280.0, 720.0),
            (560.0, 336.0),
            Scaling::Whole(2),
        ),
        (
            "skyfire 1366x768",
            (1366.0, 768.0),
            (560.0, 336.0),
            Scaling::Sharp(3),
        ),
        (
            "skyfire 1920x1080",
            (1920.0, 1080.0),
            (560.0, 336.0),
            Scaling::Whole(3),
        ),
        (
            "skyfire 2560x1440",
            (2560.0, 1440.0),
            (560.0, 336.0),
            Scaling::Whole(4),
        ),
        (
            "swarm 1280x720",
            (1280.0, 720.0),
            (720.0, 430.0),
            Scaling::Sharp(2),
        ),
        (
            "swarm 1366x768",
            (1366.0, 768.0),
            (720.0, 430.0),
            Scaling::Sharp(2),
        ),
        (
            "swarm 1920x1080",
            (1920.0, 1080.0),
            (720.0, 430.0),
            Scaling::Sharp(3),
        ),
        (
            "swarm 2560x1440",
            (2560.0, 1440.0),
            (720.0, 430.0),
            Scaling::Sharp(4),
        ),
        (
            "flap 1280x720",
            (1280.0, 720.0),
            (640.0, 360.0),
            Scaling::Whole(2),
        ),
        (
            "flap 1920x1080",
            (1920.0, 1080.0),
            (640.0, 360.0),
            Scaling::Whole(3),
        ),
        (
            "flap 2560x1440",
            (2560.0, 1440.0),
            (640.0, 360.0),
            Scaling::Whole(4),
        ),
        // Hi-bit Skyfire's fine frame: too big for a whole 2x, so sharp.
        (
            "skyfire hibit 1920x1080",
            (1920.0, 1080.0),
            (1120.0, 672.0),
            Scaling::Sharp(2),
        ),
    ];

    /// The share of the fitted area a whole factor keeps.
    fn whole_share(page: (f32, f32), frame: (f32, f32)) -> f32 {
        let fit = (page.0 / frame.0).min(page.1 / frame.1);
        (fit.floor() / fit).powi(2)
    }

    /// Device px each frame column covers when a `w` px box shows a
    /// `width` px frame with nearest neighbour (as `drawImage` does with
    /// smoothing off): one count per frame column.
    fn column_widths(width: f32, w: f32) -> Vec<u32> {
        let mut widths = vec![0; width as usize];
        for x in 0..w as usize {
            let column = ((x as f32 + 0.5) * width / w) as usize;
            let last = widths.len() - 1;
            widths[column.min(last)] += 1;
        }
        widths
    }

    #[test]
    fn real_screens_get_their_scaling_on_whole_device_pixels() {
        for &(name, page, frame, want) in SCREENS {
            let got = shown(page.0, page.1, frame.0, frame.1);
            assert_eq!(got.scaling, want, "{name}");
            let (x, y, w, h) = got.rect();
            for v in [x, y, w, h] {
                assert_eq!(v, v.round(), "{name}: {got:?}");
            }
            assert!(
                x >= 0.0 && y >= 0.0 && x + w <= page.0 && y + h <= page.1,
                "{name}"
            );
            let share = whole_share(page, frame);
            let fit = (page.0 / frame.0).min(page.1 / frame.1);
            match got.scaling {
                Scaling::Whole(k) => {
                    assert!(share >= WHOLE_SHARE, "{name}: {share}");
                    assert_eq!(k as f32, fit.floor(), "{name}");
                    assert_eq!((w, h), (frame.0 * k as f32, frame.1 * k as f32), "{name}");
                    // Every art pixel is k device px: one width.
                    for widths in [column_widths(frame.0, w), column_widths(frame.1, h)] {
                        assert!(widths.iter().all(|&n| n == k), "{name}: {widths:?}");
                    }
                    // Centred to within a pixel.
                    assert!((page.0 - w - 2.0 * x).abs() <= 1.0, "{name}");
                    assert!((page.1 - h - 2.0 * y).abs() <= 1.0, "{name}");
                }
                Scaling::Sharp(k) => {
                    assert!(share < WHOLE_SHARE, "{name}: {share}");
                    assert_eq!(k as f32, fit.floor() + 1.0, "{name}");
                    // Fills the fit within a pixel, keeping the aspect.
                    assert!((w - frame.0 * fit).abs() <= 1.0, "{name}: {got:?}");
                    assert!((h - frame.1 * fit).abs() <= 1.0, "{name}: {got:?}");
                }
            }
        }
    }

    #[test]
    fn the_sharp_path_blends_only_one_seam_column_per_art_pixel() {
        // The browser's second draw: the k-times frame scaled down to
        // the box with bilinear smoothing. A device column blends two
        // frame pixels only when its 2-texel window straddles a block
        // edge; it never reaches a third.
        for &(name, page, frame, _) in SCREENS {
            let got = shown(page.0, page.1, frame.0, frame.1);
            let Scaling::Sharp(k) = got.scaling else {
                continue;
            };
            for (width, w) in [(frame.0, got.w), (frame.1, got.h)] {
                let big = width * k as f32;
                let mut blended = vec![0; width as usize];
                for x in 0..w as usize {
                    let u = ((x as f32 + 0.5) * big / w - 0.5).clamp(0.0, big - 1.0);
                    let (left, right) = (u.floor(), (u.floor() + 1.0).min(big - 1.0));
                    let (a, b) = ((left / k as f32) as usize, (right / k as f32) as usize);
                    assert!(b <= a + 1, "{name}");
                    if a != b && u.fract() > 0.0 {
                        blended[b] += 1;
                    }
                }
                assert!(blended.iter().all(|&n| n <= 1), "{name}: {blended:?}");
            }
        }
    }

    #[test]
    fn the_cut_sits_in_the_empty_band_of_real_screens() {
        // No listed screen keeps a share within 0.02 of the cut, so a
        // pixel of rounding cannot flip a mode.
        for &(name, page, frame, _) in SCREENS {
            let share = whole_share(page, frame);
            assert!((share - WHOLE_SHARE).abs() > 0.02, "{name}: {share}");
        }
    }

    #[test]
    fn exact_multiples_and_tiny_windows_still_show() {
        let got = shown(1280.0, 720.0, 640.0, 360.0);
        assert_eq!(got.rect(), (0.0, 0.0, 1280.0, 720.0));
        assert_eq!(got.scaling, Scaling::Whole(2));
        // Smaller than the frame: scaled down smoothly from 1x.
        let got = shown(300.0, 200.0, 640.0, 360.0);
        assert_eq!(got.scaling, Scaling::Sharp(1));
        assert!(got.w <= 300.0 && got.h <= 200.0);
    }

    #[test]
    fn the_logical_box_is_the_device_box_over_the_ratio() {
        let got = shown_logical((390.0, 844.0), 3.0, (256.0, 504.0));
        let device = shown(1170.0, 2532.0, 256.0, 504.0);
        assert_eq!(got.scaling, device.scaling);
        assert_eq!(
            (got.x * 3.0, got.y * 3.0, got.w * 3.0, got.h * 3.0),
            device.rect()
        );
        // A zero ratio (no page yet) counts as 1.
        assert_eq!(
            shown_logical((1280.0, 720.0), 0.0, (640.0, 360.0)).rect(),
            (0.0, 0.0, 1280.0, 720.0)
        );
    }

    #[test]
    fn the_desktop_sprite_sits_on_the_box() {
        // A 3x box on an odd 1921 x 1081 window: whole pixels, so the
        // centre is off the window's middle by half a pixel.
        let got = shown(1921.0, 1081.0, 560.0, 336.0);
        assert_eq!(got.rect(), (120.0, 36.0, 1680.0, 1008.0));
        let (size, centre) = gpu::placement(got.rect(), (1921.0, 1081.0), 1.0);
        assert_eq!(size, Vec2::new(1680.0, 1008.0));
        assert_eq!(centre, Vec2::new(-0.5, 0.5));
        // At a 2x pixel ratio the world units are logical pixels.
        let (size, centre) = gpu::placement((100.0, 50.0, 400.0, 300.0), (800.0, 600.0), 2.0);
        assert_eq!(size, Vec2::new(200.0, 150.0));
        assert_eq!(centre, Vec2::new(-50.0, 50.0));
    }
}
