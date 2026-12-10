//! Math Puzzle House · 数学谜题屋: playful math puzzles for children, each
//! adapted from a puzzle on MathPuzzle.com and credited in the game, for
//! Gizlet handhelds and desktops, in Rust + raylib.
//!
//! Environment:
//! - `GIZLET_LANG=en`: English (Simplified Chinese otherwise).
//! - `GIZLET_INPUT_CONFIG`: optional path to a Gizlet input mapping JSON file.
//! - `GIZLET_SWAP_AB=1`: swap the controller's A and B buttons when no mapping file is set.
//! - `GIZLET_SAVE_DIR`: where progress is kept (`./save` otherwise).
//! - `MATHPUZZLE_WINDOW=WxH`: the desktop window size (default 1280x960).
//! - `MATHPUZZLE_MUTE=1`: no sound.
//! - `MATHPUZZLE_MUSIC=0`: no background music (sound effects stay on).
//! - `MATHPUZZLE_CAPTURE=FILE.png` with `MATHPUZZLE_SCENE` (see
//!   `capture::SCENES`): set up a scene, render one frame to a PNG and exit.

// A release build on Windows is a windowed program, with no console of its own.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod capture;
mod coins;
mod dice;
mod fx;
mod gfx;
mod graceful;
mod i18n;
mod input;
mod kobon;
mod magic;
mod music;
mod packing;
mod poly;
mod queens;
mod rolling;
mod ruler;
mod save;
mod sliding;
mod sound;
mod source;
mod text;
mod tiling;
mod tray;
mod ui;
mod voice;

use raylib_sys::{self as ffi, Camera2D, ConfigFlags as F, Vector2};
use std::ffi::CString;
use std::sync::atomic::{AtomicBool, Ordering};

/// Set when the game is asked to end, as Gizlet OS does with SIGTERM when
/// the player presses FN.
static STOP: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
fn stop_on_sigterm() {
    extern "C" fn stop(_: libc::c_int) {
        STOP.store(true, Ordering::Relaxed);
    }
    unsafe { libc::signal(libc::SIGTERM, stop as extern "C" fn(libc::c_int) as libc::sighandler_t) };
}

#[cfg(not(unix))]
fn stop_on_sigterm() {}

/// Without a window system: raylib's DRM platform on the whole panel.
const KMS: bool = cfg!(feature = "gizlet-os");

fn env_size(name: &str) -> Option<(i32, i32)> {
    let v = std::env::var(name).ok()?;
    let (w, h) = v.split_once('x')?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

/// The canvas origin on screen and its zoom, letterboxed to `cw`×`ch`.
fn view(cw: f32, ch: f32) -> (Vector2, f32) {
    let (sw, sh) = unsafe { (ffi::GetRenderWidth() as f32, ffi::GetRenderHeight() as f32) };
    let k = (sw / cw).min(sh / ch);
    (Vector2 { x: ((sw - cw * k) / 2.0).floor(), y: ((sh - ch * k) / 2.0).floor() }, k)
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        let version = option_env!("GIZLET_APP_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
        println!("math-puzzle {version}");
        return;
    }
    let capture = std::env::var("MATHPUZZLE_CAPTURE").ok();
    let profile_frames = std::env::var("MATHPUZZLE_PROFILE_FRAMES")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|count| (1..=10_000).contains(count));
    let scene = std::env::var("MATHPUZZLE_SCENE").unwrap_or_else(|_| "title".into());
    let default = match scene.as_str() {
        "cover" => (1920, 1080),
        "icon" => (1024, 1024),
        _ => (1280, 960),
    };
    let (w, h) = if KMS { (0, 0) } else { env_size("MATHPUZZLE_WINDOW").unwrap_or(default) };
    let mut flags = F::FLAG_VSYNC_HINT as u32;
    if !KMS {
        flags |= F::FLAG_MSAA_4X_HINT as u32;
    }
    if !KMS && capture.is_none() {
        flags |= F::FLAG_WINDOW_RESIZABLE as u32;
    }
    if capture.is_some() {
        flags |= F::FLAG_WINDOW_HIDDEN as u32;
    }
    unsafe {
        ffi::SetTraceLogLevel(if KMS { ffi::TraceLogLevel::LOG_INFO } else { ffi::TraceLogLevel::LOG_WARNING } as i32);
        ffi::SetConfigFlags(flags);
        // Scripted runs on a Mac stay in the background: no menu bar, no
        // Dock icon, no stolen keyboard focus.
        #[cfg(target_os = "macos")]
        if capture.is_some() || profile_frames.is_some() {
            unsafe extern "C" {
                fn glfwInitHint(hint: i32, value: i32);
            }
            const GLFW_COCOA_MENUBAR: i32 = 0x0005_1002;
            glfwInitHint(GLFW_COCOA_MENUBAR, 0);
        }
        ffi::InitWindow(w, h, c"Math Puzzle House · 数学谜题屋".as_ptr());
        // raylib reports the window ready even when the DRM platform failed
        // (another program holding the display); then no GL context exists.
        if !ffi::IsWindowReady() || ffi::rlGetShaderIdDefault() == 0 {
            eprintln!("math-puzzle: the display could not be opened (is another program using it?)");
            std::process::exit(1);
        }
        ffi::SetExitKey(0);
        ffi::SetTargetFPS(60);
        if !KMS {
            ffi::SetWindowMinSize(320, 240);
        }
        // Fonts and sounds take about a second on the handheld: show the
        // title's colours at once rather than a black screen meanwhile.
        if capture.is_none() && profile_frames.is_none() {
            splash();
        }
    }
    let mut device_batch = (KMS || profile_frames.is_some()).then(|| {
        let (buffers, elements) = if KMS { (24, 4096) } else { (1, 8192) };
        Box::new(unsafe { ffi::rlLoadRenderBatch(buffers, elements) })
    });
    if let Some(batch) = &mut device_batch {
        unsafe { ffi::rlSetRenderBatchActive(batch.as_mut()) };
    }
    // Sound is a bonus: a device without audio still plays.
    let audio = capture.is_none()
        && profile_frames.is_none()
        && !std::env::var("MATHPUZZLE_MUTE").is_ok_and(|value| value == "1")
        && unsafe {
            ffi::InitAudioDevice();
            ffi::IsAudioDeviceReady()
        };
    let (canvas_w, canvas_h) = match scene.as_str() {
        "cover" if capture.is_some() => (gfx::H * w as f32 / h as f32, gfx::H),
        "icon" if capture.is_some() => (240.0, 240.0),
        _ => (gfx::W, gfx::H),
    };
    gfx::set_canvas(canvas_w, canvas_h);
    let zoom = view(canvas_w, canvas_h).1.max(1.0);
    let mut controls = input::Controls::new();
    let lang = i18n::Lang::from_env();
    let mut fonts = text::Fonts::new(lang, zoom);
    let scripted = capture.is_some() || profile_frames.is_some();
    let progress = if scripted { save::Progress::memory() } else { save::Progress::from_env() };
    let sounds = audio.then(|| sound::Sounds::new(true));
    let mut app = app::App::new(lang, progress, sounds, !KMS);
    if audio && !std::env::var("MATHPUZZLE_VOICE").is_ok_and(|value| value == "0") {
        app.voice = Some(voice::Voice::default());
    }
    if audio && !std::env::var("MATHPUZZLE_MUSIC").is_ok_and(|value| value == "0") {
        app.music = Some(music::Music::new(app.progress.music_on()));
    }
    if scripted {
        capture::setup(&mut app, &scene);
    }
    stop_on_sigterm();
    let start = unsafe { ffi::GetTime() };
    let mut samples = Vec::with_capacity(profile_frames.unwrap_or_default());
    let mut warmup = 30;
    while !unsafe { ffi::WindowShouldClose() } && !STOP.load(Ordering::Relaxed) && !app.quit {
        let frame_start = profile_frames.map(|_| std::time::Instant::now());
        let dt = unsafe { ffi::GetFrameTime() }.min(0.1);
        let now = unsafe { ffi::GetTime() } - start;
        controls.poll(dt, now);
        if capture.is_none() {
            app.update(&controls.input(), dt);
        }
        let (offset, k) = view(canvas_w, canvas_h);
        fonts.begin_frame(k);
        // Offscreen passes (the 3D of Rolling Block) go before the frame begins.
        app.render_offscreen(k);
        let (sw, sh) = unsafe { (ffi::GetRenderWidth() as f32, ffi::GetRenderHeight() as f32) };
        let clipped = offset.x.abs() >= 1.0
            || offset.y.abs() >= 1.0
            || (canvas_w * k - sw).abs() >= 1.0
            || (canvas_h * k - sh).abs() >= 1.0;
        unsafe {
            ffi::BeginDrawing();
            ffi::ClearBackground(gfx::rgb(0x2B2540));
            ffi::BeginMode2D(Camera2D { offset, target: Vector2 { x: 0.0, y: 0.0 }, rotation: 0.0, zoom: k });
            if clipped {
                ffi::BeginScissorMode(
                    offset.x as i32,
                    offset.y as i32,
                    (canvas_w * k).ceil() as i32,
                    (canvas_h * k).ceil() as i32,
                );
            }
        }
        match scene.as_str() {
            "cover" if capture.is_some() => {
                let ctx = ui::Ctx {
                    fonts: &fonts,
                    lang,
                    swap_ab: false,
                    time: 0.0,
                    show_hints: false,
                    theme: ui::Theme::Play,
                    occluded: None,
                };
                app::draw_cover(&ctx, canvas_w);
            }
            "icon" if capture.is_some() => app::draw_icon(),
            _ => app.draw(&fonts, controls.swap_ab()),
        }
        let batch_stats = profile_frames.and_then(|_| {
            device_batch.as_ref().map(|batch| unsafe {
                let count = batch.drawCounter.max(0) as usize;
                let draws = std::slice::from_raw_parts(batch.draws, count);
                let verts: usize = draws.iter().map(|d| d.vertexCount.max(0) as usize).sum();
                (count, verts)
            })
        });
        unsafe {
            if clipped {
                ffi::EndScissorMode();
            }
            ffi::EndMode2D();
        }
        if let Some(path) = &capture {
            unsafe {
                ffi::rlDrawRenderBatchActive();
                let image = ffi::LoadImageFromScreen();
                if let Ok(c) = CString::new(path.as_str()) {
                    ffi::ExportImage(image, c.as_ptr());
                }
                ffi::UnloadImage(image);
                ffi::EndDrawing();
            }
            break;
        }
        let work = frame_start.map(|start| start.elapsed().as_secs_f64() * 1000.0);
        unsafe { ffi::EndDrawing() };
        if let (Some(limit), Some(work), Some(frame_start)) = (profile_frames, work, frame_start) {
            if warmup > 0 {
                warmup -= 1;
            } else {
                let (draws, verts) = batch_stats.unwrap_or((0, 0));
                samples.push((work, frame_start.elapsed().as_secs_f64() * 1000.0, draws, verts));
                if samples.len() == limit {
                    report_profile(&samples, &scene);
                    break;
                }
            }
        }
    }
    drop(app);
    drop(fonts);
    source::shutdown();
    gfx::shutdown();
    unsafe {
        if let Some(batch) = device_batch {
            ffi::rlSetRenderBatchActive(std::ptr::null_mut());
            ffi::rlUnloadRenderBatch(*batch);
        }
        if audio {
            ffi::CloseAudioDevice();
        }
        ffi::CloseWindow();
    }
}

/// One frame of the title's colours with three dots, shown while the fonts,
/// sounds and music load.
fn splash() {
    let (sw, sh) = unsafe { (ffi::GetRenderWidth() as f32, ffi::GetRenderHeight() as f32) };
    let unit = sh / gfx::H;
    unsafe {
        ffi::BeginDrawing();
        ffi::ClearBackground(gfx::CREAM);
        gfx::gradient(gfx::rect(0.0, 0.0, sw, sh), gfx::CREAM, gfx::PEACH);
        for (i, color) in [gfx::CORAL, gfx::SUN, gfx::SKY].into_iter().enumerate() {
            gfx::circle(sw / 2.0 + (i as f32 - 1.0) * 30.0 * unit, sh / 2.0, 9.0 * unit, color);
        }
        ffi::EndDrawing();
    }
}

fn report_profile(samples: &[(f64, f64, usize, usize)], scene: &str) {
    let mut work: Vec<_> = samples.iter().map(|sample| sample.0).collect();
    let mut frame: Vec<_> = samples.iter().map(|sample| sample.1).collect();
    let w_avg = work.iter().sum::<f64>() / work.len() as f64;
    let f_avg = frame.iter().sum::<f64>() / frame.len() as f64;
    let draws = samples.iter().map(|sample| sample.2).max().unwrap_or(0);
    let verts = samples.iter().map(|sample| sample.3).max().unwrap_or(0);
    work.sort_by(f64::total_cmp);
    frame.sort_by(f64::total_cmp);
    let p95 = (samples.len() * 95).div_ceil(100) - 1;
    let worst = *frame.last().unwrap_or(&0.0);
    let fps = if f_avg > 0.0 { 1000.0 / f_avg } else { 0.0 };
    println!(
        "{scene}: {} frames, work avg {w_avg:.2} p95 {:.2} ms, paced frame avg {f_avg:.2} p95 {:.2} worst {worst:.2} ms ({fps:.1} fps), {draws} draws, {verts} verts",
        samples.len(),
        work[p95],
        frame[p95],
    );
}
