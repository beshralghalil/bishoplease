//! Long work that tells how far it is, and that the person can stop.

use std::{
    collections::HashSet,
    sync::{Mutex, MutexGuard, PoisonError},
};

use tauri::{AppHandle, Manager, State, ipc::Channel};

/// The tasks that should stop, by the names the interface gives them.
#[derive(Default)]
pub struct Stopping(Mutex<HashSet<String>>);

impl Stopping {
    fn names(&self) -> MutexGuard<'_, HashSet<String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[tauri::command]
pub fn stop_task(stopping: State<'_, Stopping>, task: String) {
    stopping.names().insert(task);
}

/// Returns a check for use during a task. It fails once the task should stop.
pub fn watch(app: &AppHandle, task: &'static str) -> impl Fn() -> Result<(), net::Error> + use<> {
    let app = app.clone();
    app.state::<Stopping>().names().remove(task);
    move || {
        let is_stopped = app.state::<Stopping>().names().contains(task);
        if is_stopped { Err(net::Error::Stopped) } else { Ok(()) }
    }
}

/// For work that knows its share. It has news thousands of times, so only full percents are sent.
pub fn progress(
    app: &AppHandle,
    task: &'static str,
    channel: Channel<f64>,
) -> impl FnMut(f64) -> Result<(), net::Error> + use<> {
    let check = watch(app, task);
    let mut last = 0.0;
    move |done| {
        if done - last >= 0.01 || done >= 1.0 {
            last = done;
            let _ = channel.send(done);
        }
        check()
    }
}
