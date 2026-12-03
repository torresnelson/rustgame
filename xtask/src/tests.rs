use super::*;

fn template(name: &str) -> String {
    fs::read_to_string(root().join("web").join(name)).unwrap()
}

#[test]
fn every_game_is_a_workspace_crate() {
    for game in &GAMES {
        let manifest = fs::read_to_string(
            root()
                .join("games")
                .join(game.crate_name)
                .join("Cargo.toml"),
        )
        .unwrap();
        assert!(
            manifest.contains(&format!("name = \"{}\"", game.crate_name)),
            "{}",
            game.crate_name
        );
    }
}

#[test]
fn the_size_profile_exists() {
    let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    assert!(manifest.contains(&format!("[profile.{PROFILE}]")));
}

#[test]
fn game_page_fills_title_and_module_name() {
    let html = game_page(&template("game.html"), game("gameoflife"), 5_270_535);
    assert!(html.contains("<title>Game of Life</title>"));
    assert!(html.contains(&format!("import init from './{OUTPUT_NAME}.js';")));
    assert!(html.contains(&format!("'./{OUTPUT_NAME}_bg.wasm'")));
    assert!(!html.contains("{{"));
}

#[test]
fn game_page_has_the_canvas_loading_screen_and_phone_settings() {
    let html = template("game.html");
    assert!(html.contains("<canvas id=\"bevy\"")); // sandbox_ui::CANVAS_SELECTOR
    assert!(html.contains("window.hide_loading = ")); // called by sandbox_ui::web::hide_loading
    assert_eq!(html.matches("<meta name=\"viewport\"").count(), 1);
    assert!(html.contains("width=device-width"));
    assert!(html.contains("touch-action: none"));
    // `?debug` shows the log on screen, for phones without developer tools.
    assert!(html.contains(".has('debug')"));
    // The wasm reaches `init` as a stream, so the browser compiles while it
    // downloads; wasm-bindgen streams only `application/wasm` responses.
    assert!(html.contains("new Response(counted"));
    // sandbox_ui::audio plays into the context made on the first gesture.
    assert!(html.contains("window.gameAudio = new Context()"));
    assert!(html.contains("'Content-Type': 'application/wasm'"));
    // sandbox_ui::web's fullscreen bridge and the page state the games rely
    // on: audio suspended while hidden, a wake lock asked for again.
    assert!(html.contains("window.gameFullscreen = {"));
    for method in ["available:", "active:", "toggle()"] {
        assert!(html.contains(method), "{method}");
    }
    assert!(html.contains("audio.suspend()"));
    assert!(html.contains("navigator.wakeLock.request('screen')"));
    assert!(html.contains("height: 100dvh"));
}

#[test]
fn every_game_page_gets_the_real_wasm_size() {
    let template = template("game.html");
    assert!(template.contains("Number('{{WASM_BYTES}}')"));
    for game in &GAMES {
        let html = game_page(&template, game, 1_588_411);
        assert!(!html.contains("{{"), "{}", game.path);
        assert!(html.contains("Number('1588411')"), "{}", game.path);
    }
}

fn game(path: &str) -> &'static Game {
    GAMES.iter().find(|game| game.path == path).unwrap()
}

#[test]
fn every_game_has_a_card_blurb_genre_and_players() {
    for game in &GAMES {
        let blurb = game.blurb;
        assert!(blurb.ends_with('.'), "{}: {blurb}", game.path);
        // One line on a desktop card, two or three on a phone.
        assert!((20..=64).contains(&blurb.len()), "{}: {blurb}", game.path);
        assert!(!game.players.is_empty(), "{}", game.path);
        assert!(blurb.is_ascii(), "{}", game.path);
    }
}

#[test]
fn blurbs_name_no_commercial_game() {
    const NAMES: [&str; 12] = [
        "tetris",
        "asteroids",
        "invaders",
        "frogger",
        "flappy",
        "breakout",
        "arkanoid",
        "sokoban",
        "connect four",
        "lunar lander",
        "lights out",
        "2048",
    ];
    for game in &GAMES {
        let text = format!("{} {} {}", game.blurb, game.about, game.keys).to_lowercase();
        for name in NAMES {
            assert!(!text.contains(name), "{}: {name}", game.path);
        }
    }
}

#[test]
fn every_game_has_an_about_text_and_controls() {
    for game in &GAMES {
        for text in [game.about, game.keys] {
            assert!(text.ends_with('.'), "{}: {text}", game.path);
            assert!(text.is_ascii(), "{}: {text}", game.path);
        }
        assert!((60..=360).contains(&game.about.len()), "{}", game.path);
        assert!((20..=160).contains(&game.keys.len()), "{}", game.path);
    }
}

#[test]
fn every_game_has_a_picture_in_the_palette() {
    for game in &GAMES {
        for row in game.picture {
            assert_eq!(row.chars().count(), PICTURE_W, "{}: {row}", game.path);
            for cell in row.chars() {
                assert!(
                    cell == '.' || PALETTE.iter().any(|(letter, _)| *letter == cell),
                    "{}: {cell}",
                    game.path
                );
            }
        }
        // Something is drawn.
        let drawn: usize = game
            .picture
            .iter()
            .map(|row| row.chars().filter(|&cell| cell != '.').count())
            .sum();
        assert!(drawn >= 12, "{}", game.path);
    }
}

#[test]
fn games_are_listed_by_genre() {
    let order: Vec<usize> = GAMES
        .iter()
        .map(|game| Genre::ALL.iter().position(|&g| g == game.genre).unwrap())
        .collect();
    assert!(order.is_sorted(), "{order:?}");
}

#[test]
fn picture_svg_draws_runs_of_each_colour() {
    let svg = picture_svg(game("bricks"));
    assert!(svg.starts_with("<svg viewBox=\"0 0 16 12\" aria-hidden=\"true\""));
    assert!(svg.contains("fill=\"#080818\"")); // the background
    // Row 1 starts with three red bricks, row 10 holds a six-wide paddle.
    assert!(svg.contains("<path fill=\"#e40058\" d=\"M0 1h3v1h-3z"));
    assert!(svg.contains("M5 10h6v1h-6z"));
    // Colours that are not drawn have no path.
    assert!(!svg.contains("#ac7c00"));
}

#[test]
fn tags_show_genre_players_and_touch() {
    assert_eq!(tags(game("pong")), ["Arcade", "VS CPU", "2P", "Touch"]);
    assert_eq!(tags(game("rocks")), ["Arcade", "1P"]);
    assert_eq!(tags(game("fourinarow"))[0], "Board");
}

fn shot(file: &str) -> Shot {
    Shot {
        file: file.to_owned(),
        width: 256,
        height: 144,
    }
}

#[test]
fn landing_page_has_a_shelf_and_a_page_per_game() {
    let games: Vec<&Game> = GAMES.iter().collect();
    let shots = read_shots(&root().join("web").join(SHOTS_DIR)).unwrap();
    let html = landing_page(&template("landing.html"), &games, &shots);
    assert_eq!(html.matches("<article class=\"game\"").count(), GAMES.len());
    assert_eq!(html.matches("<svg ").count(), GAMES.len());
    for game in &GAMES {
        let path = game.path;
        assert_eq!(
            html.matches(&format!("href=\"#{path}\"")).count(),
            1,
            "{path}"
        );
        assert_eq!(
            html.matches(&format!("href=\"{path}/\"")).count(),
            1,
            "{path}"
        );
        assert!(
            html.contains(&format!("src=\"shots/{path}-1.png\"")),
            "{path}"
        );
        assert!(html.contains(&format!(">{}</h2>", escape(game.title))));
        assert!(html.contains(&escape(game.blurb)));
        assert!(html.contains(&escape(game.about)));
        assert!(html.contains(&escape(game.keys)));
    }
    // A shelf group for each genre, in order, with its count; the arcade
    // games come before the puzzles.
    let mut last = 0;
    for genre in Genre::ALL {
        let count = GAMES.iter().filter(|game| game.genre == genre).count();
        let group = html
            .find(&format!(
                "<h2 id=\"shelf-{}\">{} <span>{count}</span></h2>",
                genre.id(),
                genre.name()
            ))
            .unwrap();
        assert!(group > last, "{genre:?}");
        last = group;
    }
    assert!(html.find("href=\"pinball/\"").unwrap() < html.find("href=\"tetris/\"").unwrap());
    // Only the first page loads its big picture straight away.
    assert_eq!(html.matches("loading=\"eager\"").count(), 1);
    // The header, a phone viewport and calm motion for those who ask.
    assert!(html.contains("<h1>rustgame</h1>"));
    assert!(html.contains(&format!("<b>{}</b>", GAMES.len())));
    assert!(html.contains("width=device-width"));
    assert!(html.contains("prefers-reduced-motion"));
    assert!(html.contains(":focus-visible"));
    assert!(!html.contains("{{"));
}

#[test]
fn every_game_has_screenshots() {
    let shots = read_shots(&root().join("web").join(SHOTS_DIR)).unwrap();
    for game in &GAMES {
        let list = shots.get(game.path).map_or(&[][..], Vec::as_slice);
        assert!(
            (1..=4).contains(&list.len()),
            "{}: {} shots",
            game.path,
            list.len()
        );
        assert_eq!(list[0].file, format!("{}-1.png", game.path));
        for shot in list {
            assert!(shot.width >= 64 && shot.height >= 64, "{}", shot.file);
        }
    }
    // No stray pictures of games that are not in the table.
    for path in shots.keys() {
        assert!(GAMES.iter().any(|game| game.path == path), "{path}");
    }
}

#[test]
fn png_size_reads_the_header() {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend(320u32.to_be_bytes());
    bytes.extend(180u32.to_be_bytes());
    assert_eq!(png_size(&bytes), Some((320, 180)));
    assert_eq!(png_size(b"GIF89a"), None);
    assert_eq!(png_size(&bytes[..20]), None);
}

#[test]
fn landing_page_leaves_out_empty_genres() {
    let html = landing_page("{{SHELF}}{{GAMES}}", &[game("lights")], &Shots::new());
    assert!(html.contains("id=\"shelf-puzzle\""));
    assert!(!html.contains("id=\"shelf-arcade\""));
    assert_eq!(html.matches("<article class=\"game\"").count(), 1);
    // No screenshots: no picture and no thumbnails, but still a page.
    assert!(!html.contains("<figure") && !html.contains("class=\"thumbs\""));
}

#[test]
fn game_pages_show_thumbnails_only_for_several_shots() {
    let one = game_page_html(game("snake"), &[shot("snake-1.png")], false);
    assert!(one.contains("<img src=\"shots/snake-1.png\" width=\"256\" height=\"144\""));
    assert!(one.contains("loading=\"lazy\""));
    assert!(!one.contains("thumbs"));
    let two = game_page_html(
        game("snake"),
        &[shot("snake-1.png"), shot("snake-2.png")],
        true,
    );
    assert_eq!(two.matches("<li><a href=\"shots/").count(), 2);
    assert!(two.contains("data-w=\"256\" data-h=\"144\" aria-current=\"true\""));
    assert!(two.contains("alt=\"Snake screenshot 2\""));
    assert!(two.contains("loading=\"eager\""));
}

#[test]
fn landing_page_escapes_the_text() {
    let odd = Game {
        path: "x",
        crate_name: "x",
        title: "A <b> & C",
        blurb: "Say \"hi\" & go.",
        about: "One < two.",
        keys: "Press > now.",
        genre: Genre::Toy,
        players: &[Play::Solo],
        touch: false,
        picture: GAMES[0].picture,
    };
    let html = landing_page("{{SHELF}}{{GAMES}}", &[&odd], &Shots::new());
    assert!(html.contains("<span>A &lt;b&gt; &amp; C</span>"));
    assert!(html.contains(">A &lt;b&gt; &amp; C</h2>"));
    assert!(html.contains("Say &quot;hi&quot; &amp; go."));
    assert!(html.contains("One &lt; two.") && html.contains("Press &gt; now."));
    assert!(
        html.contains("data-search=\"a &lt;b&gt; &amp; c say &quot;hi&quot; &amp; go. toy 1p\"")
    );
}

#[test]
fn commands_build_bind_and_optimise() {
    let game = GAMES
        .iter()
        .find(|game| game.path == "sandsimulator")
        .unwrap();
    let build = build_command(&[game]);
    assert_eq!(&build[..4], ["cargo", "build", "--profile", PROFILE]);
    assert_eq!(build.last().unwrap(), game.crate_name);
    // Every game goes into the same cargo build, each with its own `-p`.
    let all: Vec<&Game> = GAMES.iter().collect();
    let build = build_command(&all);
    assert_eq!(build.iter().filter(|arg| *arg == "-p").count(), GAMES.len());
    for game in &GAMES {
        assert!(build.contains(&game.crate_name.to_owned()));
    }
    let bindgen = bindgen_command(Path::new("/w/target"), game, Path::new("/site/x"));
    assert_eq!(bindgen[0], "wasm-bindgen");
    assert_eq!(
        bindgen.last().unwrap(),
        "/w/target/wasm32-unknown-unknown/web-release/sand-simulator.wasm"
    );
    let optimise = optimise_command(Path::new("/site/x/game_bg.wasm"));
    assert_eq!(&optimise[..2], ["wasm-opt", "-Oz"]);
    assert!(optimise.contains(&"--enable-reference-types".to_owned()));
}

#[test]
fn locked_version_reads_the_lockfile() {
    let lock = "[[package]]\nname = \"wasm-bindgen\"\nversion = \"0.2.130\"\n\
                [[package]]\nname = \"wasm-bindgen-shared\"\nversion = \"0.2.130\"\n";
    assert_eq!(
        locked_version(lock, "wasm-bindgen").as_deref(),
        Some("0.2.130")
    );
    assert_eq!(locked_version(lock, "serde"), None);
    // The real lockfile has it (Pages installs the CLI from the same line).
    let real = fs::read_to_string(root().join("Cargo.lock")).unwrap();
    assert!(locked_version(&real, "wasm-bindgen").is_some());
}

#[test]
fn check_bindgen_names_the_install_command() {
    assert_eq!(
        check_bindgen(Some("wasm-bindgen 0.2.130\n"), "0.2.130"),
        Ok(())
    );
    let old = check_bindgen(Some("wasm-bindgen 0.2.100\n"), "0.2.130").unwrap_err();
    assert!(old.contains("0.2.100") && old.contains("--version 0.2.130 --locked"));
    let missing = check_bindgen(None, "0.2.130").unwrap_err();
    assert!(missing.contains("not installed"));
}

#[test]
fn target_dir_follows_cargo_target_dir() {
    let root = Path::new("/w");
    assert_eq!(target_dir(root, None), Path::new("/w/target"));
    assert_eq!(
        target_dir(root, Some("/cache/target".into())),
        Path::new("/cache/target")
    );
    // Relative to the workspace root, where cargo runs.
    assert_eq!(target_dir(root, Some("out".into())), Path::new("/w/out"));
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|&arg| arg.to_owned()).collect()
}

#[test]
fn parse_args_defaults_to_every_game_in_the_root_site() {
    let (site, games) = parse_args(&[], Path::new("/w"), Path::new("/w/xtask")).unwrap();
    assert_eq!(site, Path::new("/w/site"));
    assert_eq!(games.len(), GAMES.len());
}

#[test]
fn parse_args_picks_games_and_resolves_the_site_from_the_caller() {
    let (site, games) = parse_args(
        &args(&["tetris", "--site", "out"]),
        Path::new("/w"),
        Path::new("/home/me"),
    )
    .unwrap();
    assert_eq!(site, Path::new("/home/me/out"));
    assert_eq!(games, [game("tetris")]);
    let (site, _) =
        parse_args(&args(&["--site", "/abs"]), Path::new("/w"), Path::new("/x")).unwrap();
    assert_eq!(site, Path::new("/abs"));
}

#[test]
fn parse_args_rejects_unknown_games_and_a_missing_folder() {
    let root = Path::new("/w");
    let unknown = parse_args(&args(&["asteroids"]), root, root).unwrap_err();
    assert!(unknown.contains("unknown game asteroids"), "{unknown}");
    assert!(parse_args(&args(&["--site"]), root, root).is_err());
}

/// Emoji and pictographic symbols (arrows, shapes, dingbats, emoji ranges,
/// variation selectors, zero-width joiner); same rule as the pygame repo.
fn is_emoji(char: char) -> bool {
    const RANGES: [(u32, u32); 8] = [
        (0x2190, 0x21FF),
        (0x2300, 0x23FF),
        (0x25A0, 0x25FF),
        (0x2600, 0x27BF),
        (0x2B00, 0x2BFF),
        (0x1F000, 0x1FAFF),
        (0xFE0E, 0xFE0F),
        (0x200D, 0x200D),
    ];
    RANGES
        .iter()
        .any(|&(low, high)| (low..=high).contains(&(char as u32)))
}

fn text_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            text_files(&path, found);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| ["rs", "toml", "md", "html", "yml", "nix"].contains(&e))
        {
            found.push(path);
        }
    }
}

#[test]
fn the_repository_has_no_emoji() {
    let root = root();
    let mut files = vec![
        root.join("Cargo.toml"),
        root.join("README.md"),
        root.join("shell.nix"),
    ];
    for folder in ["crates", "games", "xtask", "web", "plans", ".github"] {
        text_files(&root.join(folder), &mut files);
    }
    let found: Vec<String> = files
        .iter()
        .filter_map(|path| {
            let text = fs::read_to_string(path).ok()?;
            text.lines()
                .position(|line| line.chars().any(is_emoji))
                .map(|line| format!("{}:{}", path.display(), line + 1))
        })
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_emoji_rule_catches_emoji_but_not_plain_text() {
    for code in [0x23CF, 0x25B6, 0x1F600, 0xFE0F] {
        assert!(is_emoji(char::from_u32(code).unwrap()), "{code:x}");
    }
    assert!(
        !"plain ascii -> <- [ ] and accents: \u{e9}"
            .chars()
            .any(is_emoji)
    );
}

/// The master palette's colours, read from its source as `(r, g, b)`.
fn master_palette() -> Vec<(u8, u8, u8)> {
    let source = include_str!("../../crates/sandbox-ui/src/pixel/palette.rs");
    source
        .lines()
        .filter_map(|line| {
            let value = line.trim().strip_prefix("pub const ")?;
            let (_, rgb) = value.split_once(": Rgb = (")?;
            let parts: Vec<u8> = rgb
                .trim_end_matches(");")
                .split(", ")
                .map(|n| n.parse().unwrap())
                .collect();
            Some((parts[0], parts[1], parts[2]))
        })
        .collect()
}

fn hex(color: &str) -> (u8, u8, u8) {
    assert!(color.starts_with('#') && color.len() == 7, "{color}");
    let byte = |i: usize| u8::from_str_radix(&color[i..i + 2], 16).unwrap();
    (byte(1), byte(3), byte(5))
}

#[test]
fn landing_colours_come_from_the_master_palette() {
    let master = master_palette();
    assert!(master.len() >= 30, "{} colours read", master.len());
    for (letter, color) in PALETTE {
        let rgb = hex(color);
        assert!(
            master.contains(&rgb),
            "{letter} {color} is not a master colour"
        );
    }
    assert!(master.contains(&hex(PICTURE_BACKGROUND)));
}

#[test]
fn parallel_tasks_visit_every_game_and_report_errors() {
    use std::sync::Mutex;
    let games: Vec<&'static Game> = GAMES.iter().collect();
    for workers in [0, 1, 3, 64] {
        let seen = Mutex::new(Vec::new());
        for_each_parallel(&games, workers, |game| {
            seen.lock().unwrap().push(game.path);
            Ok(())
        })
        .unwrap();
        let mut seen = seen.into_inner().unwrap();
        seen.sort_unstable();
        let mut all: Vec<&str> = GAMES.iter().map(|game| game.path).collect();
        all.sort_unstable();
        assert_eq!(seen, all, "{workers} workers");
    }
    let failed = for_each_parallel(&games, 4, |game| {
        if game.path == "pong" {
            Err("pong failed".to_owned())
        } else {
            Ok(())
        }
    });
    assert_eq!(failed, Err("pong failed".to_owned()));
}
