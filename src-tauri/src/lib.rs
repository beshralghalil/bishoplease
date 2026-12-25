//! Connects the interface to the plain Rust crates. No chess or engine logic here.

mod bench;
mod board;
mod engines;
mod error;

use tauri::{Manager, RunEvent};

use engines::Engines;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    steady_frames();

    let app = tauri::Builder::default()
        .manage(Engines::default())
        .invoke_handler(tauri::generate_handler![
            board::view_position,
            board::play_move,
            board::sample_tree,
            engines::start_engine,
            engines::analyse,
            bench::bench_enabled,
            bench::finish_bench,
        ])
        .build(tauri::generate_context!());

    match app {
        Ok(app) => app.run(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<Engines>().shut_down();
            }
        }),
        Err(error) => eprintln!("could not start: {error}"),
    }
}

/// WebKitGTK 2.54 drops to about 50 uneven frames on a 144 Hz screen. Its own
/// 60 Hz timer does not.
#[cfg(target_os = "linux")]
fn steady_frames() {
    const TIMER: &str = "WEBKIT_FORCE_VBLANK_TIMER";
    if std::env::var_os(TIMER).is_none() {
        // SAFETY: runs first, before any other thread exists.
        unsafe { std::env::set_var(TIMER, "1") };
    }
}
