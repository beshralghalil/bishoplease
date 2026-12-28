use std::thread::available_parallelism;

use serde::{Deserialize, Serialize};
use sysinfo::{MemoryRefreshKind, RefreshKind, System};

/// A setting an engine offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineOption {
    pub name: String,
    #[serde(flatten)]
    pub kind: OptionKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OptionKind {
    Check { default: bool },
    Spin { default: i64, min: i64, max: i64 },
    Combo { default: String, choices: Vec<String> },
    Text { default: String },
}

impl EngineOption {
    /// Whether a value fits. A text always does, so it needs care where it comes from.
    pub fn accepts(&self, value: &str) -> bool {
        match &self.kind {
            OptionKind::Check { .. } => matches!(value, "true" | "false"),
            OptionKind::Spin { min, max, .. } => {
                value.parse::<i64>().is_ok_and(|value| (*min..=*max).contains(&value))
            }
            OptionKind::Combo { choices, .. } => choices.iter().any(|choice| choice == value),
            OptionKind::Text { .. } => true,
        }
    }

    /// Reads the part after `option`. Buttons are left out: they are actions, not settings.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let (name, rest) = text.trim().strip_prefix("name ")?.split_once(" type ")?;
        let (kind, rest) = rest.split_once(' ').unwrap_or((rest, ""));
        let default = || {
            let value = after(rest, "default").unwrap_or_default();
            // Engines write an empty text as `<empty>`.
            if value == "<empty>" { String::new() } else { value.to_owned() }
        };
        let kind = match kind {
            "check" => OptionKind::Check { default: default() == "true" },
            "spin" => OptionKind::Spin {
                default: default().parse().ok()?,
                min: after(rest, "min")?.parse().ok()?,
                max: after(rest, "max")?.parse().ok()?,
            },
            "combo" => {
                let choices = rest.split("var ").skip(1).map(|choice| choice.trim().to_owned());
                OptionKind::Combo { default: default(), choices: choices.collect() }
            }
            "string" => OptionKind::Text { default: default() },
            _ => return None,
        };
        Some(Self { name: name.to_owned(), kind })
    }
}

/// The text after a keyword, up to the next one.
fn after<'a>(text: &'a str, keyword: &str) -> Option<&'a str> {
    let padded = text.split_once(keyword)?.1;
    let end = [" min ", " max ", " var "].iter().filter_map(|next| padded.find(next)).min();
    Some(padded[..end.unwrap_or(padded.len())].trim())
}

/// Settings that suit this computer, for the options the engine has.
pub fn automatic(options: &[EngineOption]) -> Vec<(String, String)> {
    let cores = available_parallelism().map_or(1, |cores| cores.get() as i64);
    let memory = RefreshKind::nothing().with_memory(MemoryRefreshKind::nothing().with_ram());
    let bytes = System::new_with_specifics(memory).map_or(0, |system| system.total_memory());
    let megabytes = (bytes / 1024 / 1024) as i64;
    let wanted = [
        // Half the cores, so the computer stays usable.
        ("Threads", cores / 2),
        // Phones close apps that take too much.
        ("Hash", (megabytes / 16).clamp(64, if cfg!(target_os = "android") { 128 } else { 2048 })),
        ("MultiPV", 3),
    ];
    options
        .iter()
        .filter_map(|option| {
            let OptionKind::Spin { min, max, .. } = option.kind else { return None };
            let (_, value) = wanted.iter().find(|(name, _)| *name == option.name)?;
            Some((option.name.clone(), value.clamp(&min, &max).to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(text: &str) -> Option<OptionKind> {
        EngineOption::parse(text).map(|option| option.kind)
    }

    #[test]
    fn reads_every_kind_of_setting() {
        assert_eq!(
            EngineOption::parse("name Skill Level type spin default 20 min 0 max 20"),
            Some(EngineOption {
                name: "Skill Level".into(),
                kind: OptionKind::Spin { default: 20, min: 0, max: 20 },
            })
        );
        assert_eq!(
            kind("name Ponder type check default false"),
            Some(OptionKind::Check { default: false })
        );
        assert_eq!(
            kind("name Style type combo default Very Solid var Very Solid var Risky"),
            Some(OptionKind::Combo {
                default: "Very Solid".into(),
                choices: vec!["Very Solid".into(), "Risky".into()],
            })
        );
        assert_eq!(
            kind("name Log type string default <empty>"),
            Some(OptionKind::Text { default: String::new() })
        );
        assert_eq!(kind("name Log type string"), Some(OptionKind::Text { default: String::new() }));
    }

    #[test]
    fn ignores_buttons_and_nonsense() {
        assert_eq!(kind("name Clear Hash type button"), None);
        assert_eq!(kind("name Hash type spin default many min 1 max 2"), None);
        assert_eq!(kind("nonsense"), None);
    }

    #[test]
    fn automatic_settings_stay_within_the_engine_limits() {
        let option = |name: &str, max| EngineOption {
            name: name.into(),
            kind: OptionKind::Spin { default: 1, min: 1, max },
        };
        let chosen = automatic(&[option("Threads", 1), option("Hash", 32), option("Other", 9)]);
        let expected = [("Threads", "1"), ("Hash", "32")].map(|(k, v)| (k.into(), v.into()));
        assert_eq!(chosen, expected);
    }
}
