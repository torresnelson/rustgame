# Which web platform features should Skyfire use on phones and desktop?

Researched 2026-12-03 for game-designer and frontend. Versions in use:
bevy 0.20.1, winit 0.30.13, web-sys 0.3.107, wasm-bindgen 0.2.130
(`Cargo.lock`). Baseline data: web-features 3.48.0 and
mdn/browser-compat-data `main`, both fetched 2026-12-03.

**Answer**: The cheapest wins are all in `web/game.html` plus one small
bevy system: pause on hidden or unfocused (bevy already delivers
`WindowOccluded` and `WindowFocused` on the web), suspend `gameAudio`
when hidden, a Screen Wake Lock during play (Baseline 2025), and a
fullscreen button for Android. Orientation lock is not worth it: iOS
has no lock and no fullscreen on iPhone, and Skyfire already has a
portrait layout. Gamepad works on both targets through bevy's
`bevy_gilrs` feature, but it pulls new crates (gilrs, gilrs-core,
libudev-sys on Linux) and adds wasm size. A service worker is feasible on
GitHub Pages, but the origin is shared with the owner's other Pages
sites and the wasm-bindgen file names are not hashed. Write it with care
or skip it.

## Findings

### What the page and engine already do (repo, confirmed)
- `web/game.html`: viewport `user-scalable=no`; `html, body` and the
  canvas have `touch-action: none`, `overscroll-behavior: none`,
  `user-select: none` and `-webkit-touch-callout: none`; JS blocks double-tap
  (400 ms), pinch, `dblclick` and iOS `gesturestart`; audio unlock on
  `pointerdown`/`touchend`/`keydown` creates/resumes `window.gameAudio`;
  loading screen with streamed-download progress; `?debug` overlay
  (console, UA, dpr, WebGL2, canvas sizes). No `visibilitychange`, wake
  lock, fullscreen, manifest or service worker.
- winit already calls `preventDefault` on canvas touchstart, wheel and
  `contextmenu` when `prevent_default_event_handling` is true
  (`winit-0.30.13/src/platform_impl/web/web_sys/canvas.rs:247,382,437`;
  set in `crates/sandbox-ui/src/lib.rs:47`).
- Browser display draws with the 2D context: `putImageData` of the game
  frame (portrait 256x460, landscape 560x336, `games/skyfire/src/game.rs:165,202`)
  to an off-page canvas, then `fillRect` and a scaled `drawImage` onto a page
  canvas sized to CSS size x `devicePixelRatio`, plus a scanline
  `drawImage` (`crates/sandbox-ui/src/web_display.rs:98-150`).
- Fixed 60 steps/s with at most 4 catch-up steps per frame
  (`crates/sandbox-ui/src/clock.rs:5-21`).
- Live headers (curl, 2026-12-03): `skyfire/game_bg.wasm` is
  `application/wasm`, `cache-control: max-age=600`, ETag, 5 270 535 bytes,
  or 1 588 411 bytes gzipped. Side finding: with gzip, `content-length` is the
  compressed size, but the stream counts decompressed bytes. The
  progress bar therefore reaches its 90% cap at about 30% of the download
  (`web/game.html:150-167`).

### 1. Fullscreen and orientation lock
- Fullscreen API: not Baseline. Chrome/Android 71 and Firefox 64 support it
  unprefixed. Safari 16.4 supports it on desktop and iPad only. On iOS,
  MDN-BCD says "Only available on iPad, not on iPhone"; it shows an overlay
  button that cannot be disabled, and "Swiping down exits fullscreen mode,
  making it unsuitable for some use cases like games" [2][3]. Needs transient
  user activation [1]. Confirmed.
- `screen.orientation.lock()`: not Baseline. Chrome Android 38 and Firefox
  144 support it; Safari has no support; desktop Chrome always throws
  `NotSupportedError` [3][4]. It is "typically enabled only on mobile devices
  and when the browser context is in fullscreen" and rejects with
  `SecurityError` when hidden [4]. Confirmed.
- Manifest `orientation` is honoured by Chrome Android and Firefox Android,
  not by Safari [3]. Confirmed.
- web-sys: `Element::request_fullscreen` (feature `Element`, returns
  `Result<(), JsValue>`, not a Promise), `Document::exit_fullscreen`;
  `Screen`, `ScreenOrientation` and `OrientationLockType` for lock
  (`web-sys-0.3.107/src/features/gen_ScreenOrientation.rs:68`).
  Plain JS in the template is simpler.

### 2. Screen Wake Lock
- Baseline 2025, newly available since 2025-03-31: Chrome 84, Firefox
  126, Safari 16.4, iOS 18.4. On iOS 16.4-18.3 it did not work in Home
  Screen web apps (WebKit bug 254545) [2][3]. HTTPS only. The lock is
  released automatically when the page is hidden, so it must be requested
  again on `visibilitychange` [5]. Confirmed.
- web-sys: `WakeLock`, `WakeLockSentinel` and `WakeLockType` are behind
  `--cfg=web_sys_unstable_apis` (`gen_WakeLock.rs:5`,
  `gen_Navigator.rs:173-175`). This argues for JS in the template.
  Confirmed.

### 3. Page Visibility, hidden tabs and bevy's loop
- `visibilitychange` and `document.hidden`: Baseline widely available
  (2015/2018) [2]. web-sys `Document::hidden` and `visibility_state`
  (feature `VisibilityState`).
- rAF "calls are paused in most browsers when running in background tabs"
  [6]. Chrome hidden-page timers: 1 s alignment, and 1 min "intensive"
  throttling after 5 min hidden and 30 s silent [7]. Confirmed.
- bevy 0.20.1 on wasm, from source reading (likely; not tested in a
  browser). With focus, `UpdateMode::Continuous` -> `ControlFlow::Wait` plus
  `request_redraw` -> `requestAnimationFrame`
  (`bevy_winit-0.20.1/src/state.rs:689-723`,
  `winit-0.30.13/.../web/window.rs:132`). Focus on the web follows the
  canvas focus and blur. Unfocused, the default `WinitSettings::game()` uses
  `reactive_low_power(1/60 s)` (`winit_config.rs:18-22`). That is a
  `WaitUntil` timer via `scheduler.postTask`/`setTimeout`, which runs
  `app.update()` without rAF (`state.rs:628-640`, `:722-740`).
  **So the loop does not fully stop in a hidden tab: it ticks at the throttled
  timer rate (about 1 Hz), and each tick runs up to 4 steps. Skyfire keeps
  playing in slow motion while hidden.** This answers the open gap in
  `plans/claude/research/music-tech.md:233`.
- winit sends `WindowEvent::Occluded(hidden)` on `visibilitychange`
  (`winit .../event_loop/runner.rs:380-403`). bevy forwards it as the
  `WindowOccluded` message (`state.rs:384-386`), alongside `WindowFocused`.
  Pausing therefore needs no web-sys. Confirmed in source.
- `AudioContext.suspend()/resume()` are already in the build (feature
  `AudioContext`); see `music-tech.md` [12][13].

### 4. Gamepad
- Gamepad API: Baseline widely available since 2017-03-27 (Chrome 35,
  Firefox 29, Safari 10.1, iOS 10.3) [2]. Pads become visible only after a
  button press. Unverified detail: some browsers require HTTPS, which
  Pages provides.
- bevy: the `bevy_gilrs` feature (it implies `gamepad`) is part of
  `default_platform` (`bevy-0.20.1/Cargo.toml:2800,2889`), and the repo
  disables it (`Cargo.toml:53-58`; `crates/sandbox-ui/Cargo.toml:16-18` says
  so explicitly). `bevy_gilrs` is **not in `Cargo.lock`**. Enabling it adds
  bevy_gilrs, gilrs 0.11.2 and gilrs-core 0.6.8. On wasm, gilrs-core uses
  web-sys `Gamepad`/`GamepadButton`/`Navigator`
  (`gilrs-core-0.6.8/Cargo.toml:97-106`), so the same Rust code covers
  the browser. On Linux it needs libudev (CI already installs
  `libudev-dev`, `.github/workflows/ci.yml:35`). The wasm size cost is
  unmeasured.
- bevy 0.20 API: the `Gamepad` component exposes `left_stick()`, `dpad()`,
  `pressed`, `just_pressed` and `any_pressed`, with
  `GamepadButton::{South, East, Start, LeftTrigger, DPadUp...}`
  (`bevy_input-0.20.1/src/gamepad.rs:376-461,583-617`).
- Minimal mapping (convention, not a standard): left stick/d-pad = move
  (stick past the deadzone, 8-way); South (A/Cross) = fire, held for
  auto-fire; East (B/Circle) = bomb; West or RightTrigger = active; Start =
  start/pause; Select = sound; d-pad left/right = route cards; South =
  take card.

### 5. Vibration
- Not Baseline. Only Chromium supports it (Chrome/Android 32). There is no
  Safari or iOS support. Firefox desktop removed it in 129. Firefox Android
  returns `true` but never vibrates. Chrome requires a user gesture since
  Chrome 60 and blocks it in cross-origin iframes [3]. Confirmed.
- web-sys: `Navigator::vibrate_with_duration(u32)` and
  `vibrate_with_pattern` (feature `Navigator`). Not unstable.
- Etiquette (likely, general practice): short pulses (10-40 ms) for the
  player being hit or a bomb, never for every shot. An off switch next to
  sound, off when sound is muted or by a separate setting. No vibration
  while paused or hidden.

### 6. Manifest, service worker, install
- Chrome installability (web.dev [8]): HTTPS; `name`/`short_name`;
  192 and 512 px icons; `start_url`; `display` of fullscreen, standalone or
  minimal-ui; one tap and 30 s of engagement. The page lists no service
  worker requirement. `beforeinstallprompt` exists only in Chromium [2][3].
- iOS/iPadOS 26 open every Home Screen site as a web app by default [9].
  Manifest `icons` are used only without `apple-touch-icon` [3].
- Service workers: Baseline widely available since 2018 [2]. Default scope
  is the script's folder, so `/rustgame/skyfire/sw.js` controls only
  `/rustgame/skyfire/` [10].
- Pitfalls:
  - **Shared origin**: `torresnelson.github.io` hosts every Pages site of
    the account. Cache Storage and localStorage are per origin [11], so the
    cache names need a `rustgame-skyfire-` prefix, and `activate` must
    delete only its own prefix. MDN's sample deletes everything not in a
    keep-list [10].
  - **Unhashed files**: `game.js` and `game_bg.wasm` keep their names on
    every build. A cache-first SW can mix a new `game.js` with an old
    wasm, so the glue and the binary no longer match. Version the cache
    with a build id that xtask writes into `sw.js` (the git hash). The
    byte change then installs a new worker, which pre-caches all three
    files together.
  - **Streaming**: cached responses keep `Content-Type: application/wasm`
    only if stored from the network response. Do not rebuild them.
  - **Storage**: Safari deletes script-writable storage, including SW
    registrations and caches and localStorage (the best score), after 7
    days of Safari use without interaction. Home Screen apps keep their own
    counter [12]. `navigator.storage.persist()` is a heuristic request [11].
  - **Size**: 5.3 MB uncompressed per game in Cache Storage (the gzip is not
    kept).

### 7. Pointer and touch
- `touch-action`: Baseline widely available (2019/2022) [2]. Already set.
- `overscroll-behavior`: partial since Chrome 63, Safari 16 and Firefox 59.
  It has "no effect on scroll containers that have no scrollable overflow"
  until Chrome 144 and Firefox 150; Safari is still partial [3]. With
  `overflow: hidden` and `touch-action: none` on the body,
  pull-to-refresh is already blocked in practice (likely). Verify on a
  device.
- Long press: iOS needs `-webkit-touch-callout: none` (set); Android gets
  `contextmenu`, which winit prevents on the canvas (see above). Confirmed
  in source.
- Safe areas: `env(safe-area-inset-*)` is Baseline widely available
  (2020/2022) [2]. It is non-zero only with `viewport-fit=cover`, which the
  viewport meta does not set. Without it, iOS keeps content inside the safe
  area in the browser (likely). In a Home Screen app or Android fullscreen
  with cutouts, the bottom BOMB/ACTIVE buttons can sit under the gesture
  bar.
- `dvh/svh/lvh`: Baseline widely available (2022-12-05/2025-06-05) [2].
  `height: 100dvh` tracks the collapsing mobile toolbar better than
  `100%`.

### 8. Performance on low-end phones
- rAF matches the display rate (60/90/120 Hz) [6]. Skyfire's fixed step
  already handles this.
- Each frame clears and fills a backing store of CSS size x dpr. On a 390x844
  CSS, 3x phone that is about 1170x2532 = 3 Mpx for `fillRect`, the frame
  `drawImage` and the scanline `drawImage`. Capping the backing to an
  integer multiple of the game size (for example 2x or 3x of 256x460) and
  letting CSS `image-rendering: pixelated` (already set) do the final
  upscale cuts the fill work 2-4x. Scanlines need at least 2 device rows per
  game row (`web_display.rs:136-145`). This is arithmetic; the real gain is
  unmeasured.
- 2D context options: `desynchronized` (Chrome Android 75, Safari 15,
  not Baseline) lowers latency; `alpha: false` (not in Safari) [2]. web-sys
  `ContextAttributes2d` has `set_alpha` and `set_will_read_frequently` but
  no desynchronized setter, so pass a `js_sys::Object` to
  `get_context_with_context_options`.
- Measuring: add an fps and frame-time line to the `?debug` overlay. A JS
  rAF loop logging the average and the worst interval needs no wasm
  change. Chrome remote debugging (`chrome://inspect`) gives the
  Performance panel on Android.

## For Skyfire (ranked)

1. **Pause on hidden/unfocused, suspend audio** (S, low risk). In
   `games/skyfire/src/main.rs`, read `MessageReader<WindowOccluded>`
   and `MessageReader<WindowFocused>`, and pause only when playing. Today
   only a toggle exists (`game.rs:438,518`), so add a pause-only call. In
   `web/game.html`, `visibilitychange` -> `gameAudio.suspend()/resume()`.
   This fixes slow-motion play in background tabs and does the same on the
   desktop. It is a good shared candidate for `sandbox-ui`.
2. **Wake lock during play** (S, low). JS in the template: request it on the
   first tap and again on `visibilitychange` to visible, and ignore errors.
   It holds the lock on menus too. Exposing `window.gameWakeLock(on)` for
   the game is M.
3. **Fullscreen button** (S, low). A small HTML button, shown only when
   `document.fullscreenEnabled`, that calls
   `documentElement.requestFullscreen({navigationUI: "hide"})`. It covers
   Android and iPad; iPhone gets nothing. Skip orientation lock: the
   portrait/landscape layouts already adapt.
4. **Debug frame-time readout and loading-bar fix** (S, none). Measure
   before item 6, and fix the gzip progress mismatch.
5. **Safe-area and dvh** (S, low-medium). `height: 100dvh`; if
   `viewport-fit=cover` is added, pad the canvas container with
   `env(safe-area-inset-*)`. Test on a notched iPhone and gesture-nav
   Android.
6. **Integer-capped backing store** (M, medium; affects every game in
   `web_display.rs`). Only if item 4 shows dropped frames.
7. **Gamepad via `bevy_gilrs`** (M, medium). New dependency tree, so it
   needs a justification per the repo rules. Measure the wasm size delta.
   Mapping as above.
8. **Manifest + install** (M, low). Per game: manifest with
   `start_url`/`scope` `./`, display fullscreen, orientation any, and
   192/512 icons generated by xtask. No SW needed for Chrome's prompt.
9. **Service worker offline** (L, medium-high). Prefixed, build-versioned
   pre-cache written by xtask, network-first for `index.html`. Risks:
   stale mixed builds, a shared origin, and 5 MB per game.
10. **Vibration** (S, low value). Android Chrome only; a short pulse on
    the ship lost, with a toggle.

## Gaps
- bevy hidden-tab behaviour comes from source reading only. Confirm with
  `?debug` logging of `Time` deltas while a tab is hidden.
- Whether `blur` fires on the canvas when a phone tab is backgrounded
  (which decides focused vs unfocused mode). `WindowOccluded` covers it
  either way.
- The wasm size cost of `bevy_gilrs` and whether pads need HTTPS in every
  browser are unmeasured.
- iOS pull-to-refresh with `overflow: hidden` and real Android
  safe-area values in fullscreen need device tests.
- The frame-time gain of an integer backing store is unmeasured.

## Sources
1. MDN, Element.requestFullscreen, https://developer.mozilla.org/en-US/docs/Web/API/Element/requestFullscreen (fetched 2026-12-03)
2. web-features 3.48.0 data.json (Baseline status and dates), https://unpkg.com/web-features/data.json (fetched 2026-12-03)
3. mdn/browser-compat-data `main`: api/Element, ScreenOrientation, WakeLock, Navigator, BeforeInstallPromptEvent, css overscroll-behavior, manifests/webapp/*, https://github.com/mdn/browser-compat-data (fetched 2026-12-03)
4. MDN, ScreenOrientation.lock, https://developer.mozilla.org/en-US/docs/Web/API/ScreenOrientation/lock
5. MDN, Screen Wake Lock API, https://developer.mozilla.org/en-US/docs/Web/API/Screen_Wake_Lock_API
6. MDN, Window.requestAnimationFrame, https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame
7. Chrome, Heavy throttling of chained JS timers (Chrome 88, Jan 2021), https://developer.chrome.com/blog/timer-throttling-in-chrome-88
8. web.dev, What does it take to be installable?, https://web.dev/articles/install-criteria
9. WebKit, WebKit Features in Safari 26.0 (2025), https://webkit.org/blog/17333/webkit-features-in-safari-26-0/
10. MDN, Using Service Workers, https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API/Using_Service_Workers
11. WebKit, Updates to Storage Policy (2023-08-10), https://webkit.org/blog/14403/updates-to-storage-policy/ ; web.dev Learn PWA Caching, https://web.dev/learn/pwa/caching
12. WebKit, Full Third-Party Cookie Blocking and More (2020-03-24), https://webkit.org/blog/10218/full-third-party-cookie-blocking-and-more/
13. Registry sources: bevy-0.20.1, bevy_winit-0.20.1, bevy_input-0.20.1, winit-0.30.13, web-sys-0.3.107, gilrs-core-0.6.8 under ~/.cargo/registry/src/index.crates.io-*/
