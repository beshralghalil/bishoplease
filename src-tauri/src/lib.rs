//! Connects the interface to the plain Rust crates. No chess or engine logic here.

mod bench;
mod bot;
mod coach;
mod collection;
mod config;
mod engines;
mod error;
mod nearby;
mod openings;
mod people;
mod phone;
mod pictures;
mod reset;
mod review;
mod tasks;
mod updates;
mod workspace;

use tauri::{Manager, RunEvent};

use bot::Opponent;
use collection::Syncing;
use config::Configuration;
use engines::Engines;
use nearby::Nearby;
use people::People;
use phone::Phones;
use pictures::Pictures;
use review::{Judges, Keeping};
use tasks::Stopping;
use workspace::Workspace;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    steady_frames();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Configuration::default())
        .manage(Workspace::default())
        .manage(Engines::default())
        .manage(Opponent::default())
        .manage(Judges::default())
        .manage(Keeping::default())
        .manage(People::default())
        .manage(Phones::default())
        .manage(Pictures::default())
        .manage(Nearby::default())
        .manage(Syncing::default())
        .manage(Stopping::default())
        .setup(|app| {
            app.state::<Configuration>().load(app.handle())?;
            if let Err(error) = reset::finish(app.handle()) {
                eprintln!("some data is still there: {error}");
            }
            app.state::<Configuration>().load(app.handle())?;
            #[cfg(mobile)]
            if let Err(error) = engines::add_bundled(app.handle()) {
                eprintln!("no engine: {error}");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            workspace::resume_game,
            workspace::new_game,
            workspace::open_game,
            workspace::open_collected,
            workspace::merge_collected,
            workspace::keep_game,
            workspace::look_at,
            workspace::first_new_move,
            workspace::new_repertoire,
            workspace::edit_game,
            workspace::undo_edit,
            workspace::redo_edit,
            workspace::view_node,
            workspace::list_games,
            workspace::rename_game,
            workspace::delete_game,
            workspace::move_game,
            workspace::list_folders,
            workspace::add_folder,
            workspace::delete_folder,
            workspace::import_text,
            workspace::import_file,
            workspace::copy_pgn,
            workspace::copy_text,
            workspace::save_picture,
            workspace::export_pgn,
            workspace::choose_games_folder,
            workspace::open_sample,
            engines::list_engines,
            engines::start_engine,
            engines::analyse,
            engines::stop_analysis,
            engines::install_engine,
            engines::cloud_analysis,
            engines::add_engine,
            engines::add_remote_engine,
            engines::use_computer_engine,
            engines::remove_engine,
            engines::use_engine,
            engines::use_second_engine,
            engines::configure_engine,
            bot::start_bot,
            bot::start_person,
            bot::bot_move,
            bot::stop_bot,
            people::has_people,
            people::install_people,
            people::guess_moves,
            people::people_chances,
            review::evaluate,
            review::judge_position,
            review::stop_judge,
            review::limit_cache,
            review::cache_size,
            review::clear_cache,
            review::play_line,
            review::explain_line,
            review::try_move,
            collection::list_sources,
            collection::list_people,
            collection::add_person,
            collection::rename_person,
            collection::use_person,
            collection::remove_person,
            collection::link_account,
            collection::set_rules,
            collection::remove_source,
            collection::sync_accounts,
            collection::database_offers,
            collection::install_database,
            collection::import_database,
            collection::count_duplicates,
            collection::remove_duplicates,
            collection::search_games,
            collection::explore,
            collection::prepare,
            collection::endgame,
            collection::profile,
            coach::training_totals,
            coach::training_progress,
            coach::training_session,
            coach::practise,
            coach::theme_puzzles,
            coach::install_puzzles,
            coach::record_answer,
            coach::solved_endgames,
            coach::master_game,
            coach::sprint_bests,
            coach::keep_sprint,
            coach::list_repertoires,
            coach::repertoire_lines,
            coach::repertoire_gaps,
            coach::check_openings,
            openings::list_openings,
            openings::has_book,
            openings::install_book,
            openings::opening_variations,
            openings::read_opening,
            openings::practise_lines,
            openings::add_to_repertoire,
            coach::next_review,
            coach::keep_review,
            coach::mistake_patterns,
            coach::missed_wins,
            phone::linked,
            phone::start_phones,
            phone::stop_phones,
            phone::set_phone_port,
            phone::forget_phones,
            phone::connect_computer,
            phone::forget_computer,
            phone::sync_computer,
            pictures::paste_picture,
            pictures::read_squares,
            pictures::has_photos,
            pictures::install_photos,
            pictures::read_photo,
            pictures::has_sheets,
            pictures::install_sheets,
            pictures::read_sheet,
            pictures::correct_sheet,
            nearby::invite_nearby,
            nearby::look_nearby,
            nearby::stop_looking_nearby,
            nearby::join_nearby,
            nearby::send_nearby,
            nearby::leave_nearby,
            tasks::stop_task,
            config::load_settings,
            config::save_settings,
            config::games_folder,
            reset::data_folders,
            reset::clear_data,
            reset::is_first_start,
            updates::newer_version,
            updates::open_downloads,
            bench::bench_enabled,
            bench::finish_bench,
        ])
        .build(tauri::generate_context!());

    match app {
        Ok(app) => app.run(|app, event| {
            if let RunEvent::Exit = event {
                if let Err(error) = app.state::<Workspace>().save(app) {
                    eprintln!("could not save the open game: {error}");
                }
                app.state::<Engines>().shut_down();
                app.state::<Opponent>().leave();
                app.state::<Judges>().leave();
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
