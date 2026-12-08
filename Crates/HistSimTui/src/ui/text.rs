//! All fixed in-UI strings, kept in one place for a later Japanese localization.

/// Game title.
pub const TITLE: &str = "HistSim: 1840-1991";
/// Tab titles in [`crate::app::Tab::ALL`] order.
pub const TAB_TITLES: [&str; 5] = ["1 Overview", "2 Actions", "3 Exchange", "4 World", "5 Log"];
/// Footer key summary during play.
pub const HELP_LINE: &str = "Space pause | 1-5 tabs | +/- speed | v view | [ ] region | j/k move | Enter act | ? help | q quit";
/// Start screen footer.
pub const START_HELP: &str = "Up/Down choose a polity | Enter start | q quit";
/// Lines of the help overlay.
pub const HELP_LINES: [&str; 14] = [
    "Space        pause / resume time",
    "+ / -        game speed 1-5",
    "1-5          switch tab",
    "v            cycle map view (World / Europe / East Asia)",
    "[ / ]        select previous / next region",
    "Up/Down, j/k move selection (actions, channels, log scroll)",
    "Enter        perform action / propose exchange",
    "Tab          next exchange form field (Shift+Tab: previous)",
    "Left/Right   change the focused field (PgUp/PgDn: quantity by 10)",
    "x            close the selected channel",
    "?            toggle this help",
    "q            quit",
    "",
    "Every figure about your realm is shown through your regime's lens.",
];
