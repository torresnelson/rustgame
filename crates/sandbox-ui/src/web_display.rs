//! The browser display: draws the `PixelCanvas` into the page's `<canvas>`
//! with its 2D context, scaled with hard pixel edges, letterboxed, and
//! optionally overlaid with scanlines.
//!
//! bevy's renderer is not built for the browser (see `sandbox-ui`'s
//! `Cargo.toml`), so the page canvas has no WebGL context and its 2D context
//! is free to use. The frame goes through an off-page canvas at the
//! game's fine size, which the browser then scales to the page canvas.
//!
//! Nothing is allocated per frame: the frame's `ImageData` is a view on
//! the game's pixels in wasm memory, made once and made again only when
//! the buffer moves (a resize) or the memory grows, so `putImageData`
//! reads the pixels where they are. The page canvas is cleared only when
//! the letterbox changes; each frame then covers the same box.

use std::cell::RefCell;

use bevy::prelude::*;
use js_sys::{Object, Uint8ClampedArray, WebAssembly};
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement, ImageData};

use crate::display::{PixelCanvas, scanline_pixels, shown_box};

/// A view on pixels in wasm memory as an `ImageData`, kept while the
/// pixels stay where they are.
struct View {
    image: ImageData,
    /// The memory's buffer the view is on: a new one after the memory
    /// grows, which leaves views on the old one empty.
    buffer: JsValue,
    /// Address, length, width and height of the pixels it shows.
    key: (u32, u32, u32, u32),
}

impl View {
    /// `pixels` (RGBA, `width` x `height`) as an `ImageData`: the kept
    /// one when it still shows them, else a new view.
    fn of<'a>(
        kept: &'a mut Option<View>,
        pixels: &[u8],
        width: u32,
        height: u32,
    ) -> Option<&'a ImageData> {
        let memory: WebAssembly::Memory = wasm_bindgen::memory().unchecked_into();
        let buffer = memory.buffer();
        let key = (
            pixels.as_ptr() as usize as u32,
            pixels.len() as u32,
            width,
            height,
        );
        let fresh = kept
            .as_ref()
            .is_some_and(|view| view.key == key && Object::is(&view.buffer, &buffer));
        if !fresh {
            let view = Uint8ClampedArray::new_with_byte_offset_and_length(&buffer, key.0, key.1);
            let image =
                ImageData::new_with_js_u8_clamped_array_and_sh(&view, width, height).ok()?;
            *kept = Some(View { image, buffer, key });
        }
        kept.as_ref().map(|view| &view.image)
    }
}

/// The page canvas and the off-page canvases the frame and the scanlines are
/// put on before scaling.
struct Surfaces {
    page: HtmlCanvasElement,
    page_context: CanvasRenderingContext2d,
    frame: HtmlCanvasElement,
    frame_context: CanvasRenderingContext2d,
    scanlines: HtmlCanvasElement,
    scanlines_context: CanvasRenderingContext2d,
    /// Canvas height the scanline image was made for (0: none yet).
    scanlines_for: i32,
    /// The frame's pixels as an `ImageData` on wasm memory.
    view: Option<View>,
    /// Where the frame was last drawn on the page (device pixels): the
    /// page is cleared again only when this changes.
    shown: Option<(f32, f32, f32, f32)>,
}

thread_local! {
    // DOM handles are not `Send`, so they live here rather than in a resource;
    // the browser runs the app on one thread.
    static SURFACES: RefCell<Option<Surfaces>> = const { RefCell::new(None) };
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, present);
}

fn context(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    canvas.get_context("2d").ok()??.dyn_into().ok()
}

fn off_page_canvas(document: &Document) -> Option<(HtmlCanvasElement, CanvasRenderingContext2d)> {
    let canvas: HtmlCanvasElement = document.create_element("canvas").ok()?.dyn_into().ok()?;
    let context = context(&canvas)?;
    Some((canvas, context))
}

/// Size `canvas` to `width` x `height` if it is not already.
fn size_to(canvas: &HtmlCanvasElement, width: u32, height: u32) {
    if canvas.width() != width || canvas.height() != height {
        canvas.set_width(width);
        canvas.set_height(height);
    }
}

impl Surfaces {
    fn find() -> Option<Self> {
        let document = web_sys::window()?.document()?;
        let page: HtmlCanvasElement = document
            .query_selector(crate::CANVAS_SELECTOR)
            .ok()??
            .dyn_into()
            .ok()?;
        let page_context = context(&page)?;
        let (frame, frame_context) = off_page_canvas(&document)?;
        let (scanlines, scanlines_context) = off_page_canvas(&document)?;
        info!("display: 2D canvas");
        Some(Self {
            page,
            page_context,
            frame,
            frame_context,
            scanlines,
            scanlines_context,
            scanlines_for: 0,
            view: None,
            shown: None,
        })
    }

    /// Show the frame; `changed`: the game touched the canvas since the last
    /// call. An unchanged canvas on an unchanged page is not drawn again.
    fn draw(&mut self, pixel: &PixelCanvas, changed: bool) {
        // Without bevy's renderer nothing sizes the page canvas's backing store
        // (it stays at the default 300x150), so match it to its size on the
        // page in device pixels, as the renderer's surface did.
        let ratio = web_sys::window().map_or(1.0, |window| window.device_pixel_ratio());
        let backing = (
            (self.page.client_width() as f64 * ratio).round() as u32,
            (self.page.client_height() as f64 * ratio).round() as u32,
        );
        let resized = backing.0 > 0 && (self.page.width(), self.page.height()) != backing;
        if resized {
            self.page.set_width(backing.0);
            self.page.set_height(backing.1);
        }
        if !changed && !resized {
            return;
        }

        // The buffer holds fine pixels; the scanlines follow logical rows.
        let (width, height) = pixel.canvas.fine_size();
        if changed {
            let (w, h) = (width as u32, height as u32);
            size_to(&self.frame, w, h);
            if let Some(image) = View::of(&mut self.view, pixel.canvas.pixels(), w, h) {
                let _ = self.frame_context.put_image_data(image, 0.0, 0.0);
            }
        }
        let (page_w, page_h) = (self.page.width() as f32, self.page.height() as f32);
        let shown = shown_box(page_w, page_h, width as f32, height as f32);
        let (x, y, w, h) = (
            shown.0 as f64,
            shown.1 as f64,
            shown.2 as f64,
            shown.3 as f64,
        );
        let page = &self.page_context;
        if resized || self.shown != Some(shown) {
            // Resizing the page canvas resets its state; a new box leaves
            // old pixels in the bars. Each frame after this covers the box.
            page.set_image_smoothing_enabled(false);
            page.set_fill_style_str("#000");
            page.fill_rect(0.0, 0.0, page_w as f64, page_h as f64);
            self.shown = Some(shown);
        }
        let _ = page.draw_image_with_html_canvas_element_and_dw_and_dh(&self.frame, x, y, w, h);

        if pixel.scanlines {
            let rows = pixel.canvas.height();
            if self.scanlines_for != rows {
                let lines = scanline_pixels(rows);
                size_to(&self.scanlines, 1, rows as u32 * 2);
                if let Ok(image) =
                    ImageData::new_with_u8_clamped_array_and_sh(Clamped(&lines), 1, rows as u32 * 2)
                {
                    let _ = self.scanlines_context.put_image_data(&image, 0.0, 0.0);
                }
                self.scanlines_for = rows;
            }
            let _ =
                page.draw_image_with_html_canvas_element_and_dw_and_dh(&self.scanlines, x, y, w, h);
        }
    }
}

fn present(canvas: Res<PixelCanvas>) {
    SURFACES.with_borrow_mut(|surfaces| {
        let found_now = surfaces.is_none();
        if found_now {
            *surfaces = Surfaces::find();
        }
        if let Some(surfaces) = surfaces {
            surfaces.draw(&canvas, canvas.is_changed() || found_now);
        }
    });
}
