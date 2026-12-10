//! Four New Regimes lab model: four mini-scenarios, one per new archetype, each built around one dilemma and one binding stock.

pub mod communal;
pub mod patronal;
pub mod segmentary;
pub mod warlord;

/// A bilingual log or summary line; the UI shows the language the player chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    /// English text.
    pub en: String,
    /// Japanese text.
    pub ja: String,
}

/// Append-only list of bilingual lines explaining what happened and why.
#[derive(Clone, Debug, Default)]
pub struct EventLog {
    lines: Vec<LogLine>,
}

impl EventLog {
    /// Appends one line.
    pub fn push(&mut self, en: impl Into<String>, ja: impl Into<String>) {
        self.lines.push(LogLine {
            en: en.into(),
            ja: ja.into(),
        });
    }

    /// All lines, oldest first.
    pub fn lines(&self) -> &[LogLine] {
        &self.lines
    }
}

/// Why an action could not be performed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    /// The scenario has ended.
    Finished,
    /// The action does not apply in the current situation.
    NotApplicable,
    /// The action was already taken this turn.
    AlreadyDone,
    /// A required resource is missing.
    Short,
    /// The congress did not pass the proposal.
    Rejected,
}

/// Linear interpolation helper for tuned constants.
pub(crate) fn clamp01(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}
