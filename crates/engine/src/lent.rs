//! The engine of your computer, used from your phone. What the engine says goes through as it
//! is. What the phone says is checked first.

use std::{
    io::{self, BufRead, Write},
    thread,
};

use link::{Computer, Line, Request};

use crate::{EngineConfig, EngineOption, Error, OptionKind, session::Process};

/// The settings that suit the computer, and a line to its engine.
pub fn borrow(computer: &Computer) -> Result<(Vec<(String, String)>, Line), Error> {
    let mut line = computer.connect()?;
    let options = line.ask(Request::Engine)?;
    Ok((options, line))
}

/// Runs an engine for a phone until it hangs up.
pub fn lend(
    mut line: Line,
    config: &EngineConfig,
    available: &[EngineOption],
) -> Result<(), Error> {
    let (process, mut stdin, mut stdout) = match Process::spawn(config) {
        Ok(running) => running,
        Err(error) => return Ok(line.refuse(&error)?),
    };
    let is_about_computer = |(name, _): &&(String, String)| name == "Threads" || name == "Hash";
    let options: Vec<_> = config.options.iter().filter(is_about_computer).collect();
    line.send(&Ok::<_, String>(options))?;

    let (input, mut output) = line.split(None)?;
    // Hangs up when the engine is gone, because that drops `output`.
    let answers = thread::spawn(move || io::copy(&mut stdout, &mut output));
    let mut own = own_options(config, available);
    for text in input.split(b'\n').map_while(Result::ok) {
        let text = String::from_utf8_lossy(&text);
        let text = text.trim();
        if text == "isready" {
            stdin.write_all(std::mem::take(&mut own).as_bytes())?;
        }
        if is_allowed(text, available) {
            writeln!(stdin, "{text}")?;
        }
    }
    drop(process);
    let _ = answers.join();
    Ok(())
}

/// Texts are files and folders, which only the computer itself may choose.
fn own_options(config: &EngineConfig, available: &[EngineOption]) -> String {
    let is_text = |name: &str| {
        let option = available.iter().find(|option| option.name == name);
        option.is_some_and(|option| matches!(option.kind, OptionKind::Text { .. }))
    };
    let own = config.options.iter().filter(|(name, _)| is_text(name));
    own.map(|(name, value)| crate::uci::set_option(name, value)).collect()
}

fn is_allowed(text: &str, available: &[EngineOption]) -> bool {
    let (command, rest) = text.split_once(' ').unwrap_or((text, ""));
    match command {
        "uci" | "isready" | "ucinewgame" | "position" | "go" | "stop" | "quit" => true,
        "setoption" => {
            let parts = rest.strip_prefix("name ").and_then(|rest| rest.split_once(" value "));
            parts.is_some_and(|(name, value)| {
                available.iter().any(|option| {
                    option.name.eq_ignore_ascii_case(name)
                        && !matches!(option.kind, OptionKind::Text { .. })
                        && option.accepts(value)
                })
            })
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lets_a_phone_play_but_not_touch_files() {
        let available = [
            "name Debug Log File type string default <empty>",
            "name Hash type spin default 16 min 1 max 1024",
        ];
        let available = available.map(|text| EngineOption::parse(text).unwrap());
        for good in ["uci", "go infinite", "position startpos", "setoption name Hash value 64"] {
            assert!(is_allowed(good, &available), "{good}");
        }
        for bad in [
            "",
            "export_net /tmp/net",
            "setoption name Debug Log File value /tmp/log",
            "setoption name debug log file value /tmp/log",
            "setoption name Hash value 4096",
            "setoption name Hash",
            "setoption name Unknown value 1",
        ] {
            assert!(!is_allowed(bad, &available), "{bad}");
        }
        let options = vec![
            ("Debug Log File".to_owned(), "/tmp/log".to_owned()),
            ("Hash".to_owned(), "64".to_owned()),
        ];
        let config = EngineConfig { options, ..EngineConfig::default() };
        let own = own_options(&config, &available);
        assert_eq!(own, "setoption name Debug Log File value /tmp/log\n");
    }
}
