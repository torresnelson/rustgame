//! Headless screenshots: a game's [`Canvas`] written as a binary PPM
//! (`P6`) file, no display or GPU needed, so an agent or a reviewer can
//! look at every screen. Games opt in with a test that draws their
//! screens and saves them through [`Shots`]; it does nothing unless the
//! [`ENV`] variable names a folder, so CI writes no files. The script
//! `.claude/skills/rustgame-pixel-art/scripts/shots.sh <game>` sets it,
//! runs the test and converts the files to PNG.

use std::io;
use std::path::{Path, PathBuf};

use super::cvd;
use crate::canvas::{Canvas, Rgb};

/// The variable naming the folder screenshots go to.
pub const ENV: &str = "RUSTGAME_SHOTS";

/// The canvas as a binary PPM image: a `P6` header, then RGB bytes row
/// by row, at the canvas's fine size (its logical size at render scale 1).
pub fn ppm(canvas: &Canvas) -> Vec<u8> {
    let (w, h) = canvas.fine_size();
    let mut bytes = format!("P6\n{w} {h}\n255\n").into_bytes();
    bytes.reserve((w * h * 3) as usize);
    for pixel in canvas.pixels().as_chunks::<4>().0 {
        bytes.extend_from_slice(&pixel[..3]);
    }
    bytes
}

/// Write the canvas to `path` as a PPM image.
pub fn write_ppm(canvas: &Canvas, path: &Path) -> io::Result<()> {
    std::fs::write(path, ppm(canvas))
}

/// A binary PPM image as [`ppm`] writes it, read back as a canvas at
/// render scale 1 and the image's size (a render scale 2 screenshot
/// comes back at its fine size). Comments and other formats are not
/// read: an `InvalidData` error.
pub fn read_ppm(bytes: &[u8]) -> io::Result<Canvas> {
    let bad = |what: &str| io::Error::new(io::ErrorKind::InvalidData, format!("PPM: {what}"));
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        let start = at;
        while bytes.get(at).is_some_and(|b| !b.is_ascii_whitespace()) {
            at += 1;
        }
        if start == at {
            return Err(bad("short header"));
        }
        fields.push(std::str::from_utf8(&bytes[start..at]).map_err(|_| bad("header"))?);
    }
    let number = |s: &str| s.parse::<i32>().map_err(|_| bad("header number"));
    if fields[0] != "P6" || fields[3] != "255" {
        return Err(bad("not a P6 image of 8-bit channels"));
    }
    let (w, h) = (number(fields[1])?, number(fields[2])?);
    let body = bytes.get(at + 1..).ok_or_else(|| bad("no pixels"))?;
    if w <= 0 || h <= 0 || body.len() != (w * h * 3) as usize {
        return Err(bad("size and pixels disagree"));
    }
    let mut canvas = Canvas::new(w, h);
    for (i, rgb) in (0..).zip(body.as_chunks::<3>().0) {
        canvas.set(i % w, i / w, (rgb[0], rgb[1], rgb[2]));
    }
    Ok(canvas)
}

/// Where one game's screenshots go: `<dir>/<game>-<name>.ppm`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shots {
    pub dir: PathBuf,
    pub game: String,
}

impl Shots {
    /// Screenshots of `game` into the folder [`ENV`] names, or `None`
    /// when it is unset or empty (the normal test run).
    pub fn from_env(game: &str) -> Option<Self> {
        let dir = std::env::var_os(ENV).filter(|d| !d.is_empty())?;
        Some(Self::new(PathBuf::from(dir), game))
    }

    /// Screenshots of `game` into `dir`, which is created when missing.
    pub fn new(dir: PathBuf, game: &str) -> Self {
        Self {
            dir,
            game: game.to_owned(),
        }
    }

    /// The file a screenshot called `name` goes to.
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{}-{name}.ppm", self.game))
    }

    /// Save `canvas` as the screenshot `name` (for example
    /// `"portrait-paused"`). Panics on a write error: it runs in a test.
    pub fn save(&self, name: &str, canvas: &Canvas) {
        let path = self.path(name);
        std::fs::create_dir_all(&self.dir)
            .and_then(|()| write_ppm(canvas, &path))
            .unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
    }

    /// Save a preview sheet (see [`sheet`](super::sheet)) as `name`, plus
    /// its colour-blind copies `name-grey`, `name-deutan`, `name-protan`
    /// and `name-tritan` ([`cvd`]): five files, one call per art family.
    pub fn save_sheet(&self, name: &str, canvas: &Canvas) {
        self.save(name, canvas);
        for (suffix, map) in SHEET_MAPS {
            self.save(&format!("{name}-{suffix}"), &cvd::mapped(canvas, map));
        }
    }
}

/// A colour map applied to every pixel of a sheet copy.
pub type ColourMap = fn(Rgb) -> Rgb;

/// The colour-blind copies [`Shots::save_sheet`] writes, by file suffix.
pub const SHEET_MAPS: [(&str, ColourMap); 4] = [
    ("grey", cvd::grey),
    ("deutan", cvd::deutan),
    ("protan", cvd::protan),
    ("tritan", cvd::tritan),
];

#[cfg(test)]
mod tests {
    use super::*;
    use pixelfont::Rect;

    #[test]
    fn ppm_has_a_header_and_rgb_rows() {
        let mut canvas = Canvas::new(3, 2);
        canvas.fill_rect(Rect::new(1, 0, 1, 1), (10, 20, 30));
        canvas.fill_rect(Rect::new(2, 1, 1, 1), (250, 251, 252));
        let bytes = ppm(&canvas);
        let header = b"P6\n3 2\n255\n";
        assert_eq!(&bytes[..header.len()], header);
        let body = &bytes[header.len()..];
        assert_eq!(body.len(), 3 * 2 * 3);
        assert_eq!(&body[3..6], [10, 20, 30]);
        assert_eq!(&body[15..18], [250, 251, 252]);
        assert!(body[..3].iter().all(|&b| b == 0));
    }

    #[test]
    fn a_ppm_reads_back_as_the_canvas() {
        let mut canvas = Canvas::new(5, 3);
        canvas.fill_rect(Rect::new(1, 1, 3, 2), (10, 20, 30));
        canvas.fill_rect(Rect::new(4, 0, 1, 1), (250, 251, 252));
        assert_eq!(read_ppm(&ppm(&canvas)).unwrap(), canvas);
        assert!(read_ppm(b"P6\n2 2\n255\n\0\0\0").is_err());
        assert!(read_ppm(b"P3\n1 1\n255\n\0\0\0").is_err());
        assert!(read_ppm(b"P6\n1").is_err());
    }

    #[test]
    fn ppm_is_written_at_the_fine_size() {
        let mut canvas = Canvas::with_scale(3, 2, 2);
        canvas.fill_rect(Rect::new(1, 0, 1, 1), (10, 20, 30));
        let bytes = ppm(&canvas);
        let header = b"P6\n6 4\n255\n";
        assert_eq!(&bytes[..header.len()], header);
        let body = &bytes[header.len()..];
        assert_eq!(body.len(), 6 * 4 * 3);
        // Logical (1, 0) is fine (2..4, 0..2).
        for (x, y) in [(2, 0), (3, 0), (2, 1), (3, 1)] {
            let i = (y * 6 + x) * 3;
            assert_eq!(&body[i..i + 3], [10, 20, 30], "({x}, {y})");
        }
        assert_eq!(&body[12..15], [0, 0, 0]);
    }

    #[test]
    fn shots_are_named_after_the_game_and_written() {
        let dir = std::env::temp_dir().join(format!("rustgame-shots-{}", std::process::id()));
        let shots = Shots::new(dir.clone(), "demo");
        assert_eq!(
            shots.path("portrait-ready"),
            dir.join("demo-portrait-ready.ppm")
        );
        let canvas = Canvas::new(4, 4);
        shots.save("x", &canvas);
        assert_eq!(std::fs::read(shots.path("x")).unwrap(), ppm(&canvas));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_sheet_is_saved_with_four_colour_blind_copies() {
        let dir = std::env::temp_dir().join(format!("rustgame-sheet-{}", std::process::id()));
        let shots = Shots::new(dir.clone(), "demo");
        let mut canvas = Canvas::new(3, 2);
        canvas.fill_rect(Rect::new(0, 0, 1, 1), (228, 0, 88));
        canvas.fill_rect(Rect::new(1, 0, 1, 1), (0, 184, 0));
        shots.save_sheet("sheet-cast", &canvas);
        let mut files: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        assert_eq!(
            files,
            [
                "demo-sheet-cast-deutan.ppm",
                "demo-sheet-cast-grey.ppm",
                "demo-sheet-cast-protan.ppm",
                "demo-sheet-cast-tritan.ppm",
                "demo-sheet-cast.ppm",
            ]
        );
        assert_eq!(
            std::fs::read(shots.path("sheet-cast")).unwrap(),
            ppm(&canvas)
        );
        for (suffix, map) in SHEET_MAPS {
            let name = format!("sheet-cast-{suffix}");
            let want = ppm(&cvd::mapped(&canvas, map));
            assert_eq!(std::fs::read(shots.path(&name)).unwrap(), want, "{name}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
