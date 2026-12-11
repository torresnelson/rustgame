use super::*;

/// A folder of its own under the system's temporary folder.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rustgame-evidence-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn screens_and_strips_save_their_pictures() {
    let dir = scratch("save");
    let mut evidence = Evidence::new(Shots::new(dir.clone(), "demo"));
    let canvas = Canvas::new(4, 3);
    let frame = Frame {
        field: Rect::new(0, 0, 4, 3),
        buttons: &[],
    };
    evidence.screen("landscape-ready", &canvas, &frame);
    evidence.strip_canvases("flash", &[canvas.clone(), canvas], Rect::new(0, 0, 4, 3));
    evidence.sheet("cast", &[], &[]);
    evidence.strip("flash", &[0.0, 1.0]);
    evidence.finish();
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "demo-flash-00.ppm",
            "demo-flash-01.ppm",
            "demo-landscape-ready.ppm"
        ]
    );
    let _ = std::fs::remove_dir_all(&dir);
}
