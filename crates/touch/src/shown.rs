//! How a frame is scaled onto a screen: a whole number of device pixels
//! per frame pixel where that wastes little room, sharp bilinear where it
//! would waste much (`plans/claude/display-whole-scale.md`). The desktop
//! and browser displays draw with it, pointers map through it and
//! [`crate::phone`] measures text and targets with it, so all agree.

/// The smallest share of the fitted area a whole-factor box may cover
/// before the sharp path takes over (`plans/claude/display-whole-scale.md`).
///
/// Over every game canvas on 13 real viewports (phones at DPR 2 to 3
/// both ways up, desktops 1280 x 720 to 2560 x 1440), the share whole
/// factors keep falls in two groups with nothing from 0.81 to 0.85:
/// 0.85 and up (the box at least 92 % of the fit's width, bars a few
/// percent wider) and 0.81 and down (a fifth of the screen or more
/// lost). The cut sits in that empty band, so a rounding change on any
/// listed screen cannot flip its mode.
pub const WHOLE_SHARE: f32 = 0.83;

/// How the frame is scaled to its box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scaling {
    /// Each frame pixel is exactly `k` x `k` device pixels, nearest
    /// neighbour: every art pixel one width.
    Whole(u32),
    /// Sharp bilinear: the frame drawn at `k` x (the next whole factor
    /// up) with nearest neighbour, then scaled down to the box with
    /// smoothing, so only a 1 px seam between art pixels blends.
    Sharp(u32),
}

/// Where and how a frame shows on the screen, in device pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub scaling: Scaling,
}

impl Shown {
    /// The box (x, y, w, h).
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        (self.x, self.y, self.w, self.h)
    }
}

/// Where a `width` x `height` frame shows on a `page_w` x `page_h` page
/// or window, all in device pixels, letterboxed and on whole pixels:
/// sharp edges, and every frame covers exactly the same pixels, so only
/// the bars need clearing, and only when the box moves.
///
/// The frame is scaled by the largest whole factor k that fits, centred,
/// when that box keeps at least [`WHOLE_SHARE`] of the fitted area;
/// otherwise it fills the fitted box through [`Scaling::Sharp`] at
/// k + 1.
pub fn shown(page_w: f32, page_h: f32, width: f32, height: f32) -> Shown {
    let fit = (page_w / width).min(page_h / height);
    let k = fit.floor().max(0.0);
    if k >= 1.0 && (k / fit).powi(2) >= WHOLE_SHARE {
        let (w, h) = (width * k, height * k);
        return Shown {
            x: ((page_w - w) / 2.0).floor().max(0.0),
            y: ((page_h - h) / 2.0).floor().max(0.0),
            w,
            h,
            scaling: Scaling::Whole(k as u32),
        };
    }
    let (x, y, w, h) = crate::fit_box(page_w, page_h, width, height);
    let (x, y) = (x.round().max(0.0), y.round().max(0.0));
    let (w, h) = (w.round().min(page_w - x), h.round().min(page_h - y));
    let scaling = Scaling::Sharp(k as u32 + 1);
    Shown {
        x,
        y,
        w,
        h,
        scaling,
    }
}

/// [`shown`] for a screen measured in logical pixels (CSS pixels in the
/// browser, logical window pixels on the desktop) with `ratio` device
/// pixels to each: the box in logical pixels, worked out in device
/// pixels so the frame lands on whole ones. Pointer mapping uses this.
pub fn shown_logical(screen: (f32, f32), ratio: f32, frame: (f32, f32)) -> Shown {
    let ratio = if ratio > 0.0 { ratio } else { 1.0 };
    let device = ((screen.0 * ratio).round(), (screen.1 * ratio).round());
    let on_device = shown(device.0, device.1, frame.0, frame.1);
    Shown {
        x: on_device.x / ratio,
        y: on_device.y / ratio,
        w: on_device.w / ratio,
        h: on_device.h / ratio,
        scaling: on_device.scaling,
    }
}
