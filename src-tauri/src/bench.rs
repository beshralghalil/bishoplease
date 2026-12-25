//! Phase 0 measurements. `EN_PASSANT_BENCH=1` runs them, prints the result and quits.
//! Phones have no such variables, so there it is set while building.

use tauri::AppHandle;

#[tauri::command]
pub fn bench_enabled() -> bool {
    option_env!("EN_PASSANT_BENCH").is_some() || std::env::var_os("EN_PASSANT_BENCH").is_some()
}

#[tauri::command]
pub fn finish_bench(app: AppHandle, report: serde_json::Value) {
    println!("{report}");
    app.exit(0);
}
