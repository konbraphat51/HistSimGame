//! Application state, input handling and real-time pacing; contains no drawing code.

use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use histsim_core::exchange::{self, TradePolicy};
use histsim_core::regime::Archetype;
use histsim_core::scenario;
use histsim_core::verb::{self, Verb};
use histsim_core::world::{PolityId, World};

use crate::exchange_form::ExchangeForm;
use crate::fog;
use crate::view_preset::ViewPreset;

/// Real-time milliseconds per game month for speeds 1 to 5.
pub const MONTH_MILLIS: [u64; 5] = [1000, 500, 250, 100, 30];
/// Number of polities offered on the start screen.
pub const POLITY_COUNT: usize = 8;
/// Upper bound of months simulated in one frame, so a stall cannot freeze the UI.
const MAX_MONTHS_PER_FRAME: u32 = 12;

/// Which top-level screen is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Polity selection.
    Start,
    /// The running game.
    Playing,
    /// The Era Ledger after the scenario ended.
    Ended,
}

/// A tab of the right-hand panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// Lens information and own statistics.
    Overview,
    /// Lens verbs and laws.
    Actions,
    /// Open channels and the proposal form.
    Exchange,
    /// Table of all polities.
    World,
    /// Event log.
    Log,
}

impl Tab {
    /// All tabs in display order.
    pub const ALL: [Tab; 5] = [
        Tab::Overview,
        Tab::Actions,
        Tab::Exchange,
        Tab::World,
        Tab::Log,
    ];

    /// Position in [`Tab::ALL`].
    pub fn index(self) -> usize {
        Tab::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }
}

/// A blocking dialog drawn over the main screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modal {
    /// The player's active archetype changed to the given one.
    NewLens(Archetype),
}

/// Feedback shown after an action or proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// Message text.
    pub text: String,
    /// Whether it reports a failure.
    pub is_error: bool,
}

/// All state of the terminal application.
#[derive(Debug)]
pub struct App {
    /// Current screen.
    pub screen: Screen,
    /// Highlighted polity on the start screen.
    pub start_index: usize,
    /// Fresh scenario used to preview polities on the start screen.
    pub preview: World,
    /// Active tab.
    pub tab: Tab,
    /// Game speed 1..=5.
    pub speed: usize,
    /// Whether the simulation is paused.
    pub paused: bool,
    /// Selected region index into `World::regions`.
    pub selected_region: usize,
    /// Map viewport.
    pub view: ViewPreset,
    /// Highlighted row in the actions list.
    pub action_index: usize,
    /// Highlighted channel in the exchange tab.
    pub channel_index: usize,
    /// Exchange proposal form.
    pub form: ExchangeForm,
    /// Lines scrolled back in the log tab.
    pub log_scroll: usize,
    /// Result of the last action or proposal.
    pub message: Option<Message>,
    /// Open modal dialog.
    pub modal: Option<Modal>,
    /// Whether the help overlay is open.
    pub show_help: bool,
    /// Set when the application should exit.
    pub should_quit: bool,
    world: Option<World>,
    seed: u64,
    elapsed: Duration,
    last_archetype: Option<Archetype>,
}

impl App {
    /// Creates the application on the start screen; `seed` seeds the scenario.
    pub fn new(seed: u64) -> Self {
        Self {
            screen: Screen::Start,
            start_index: 0,
            preview: scenario::build_1840(scenario::GREAT_BRITAIN, seed),
            tab: Tab::Overview,
            speed: 1,
            paused: true,
            selected_region: 0,
            view: ViewPreset::World,
            action_index: 0,
            channel_index: 0,
            form: ExchangeForm::default(),
            log_scroll: 0,
            message: None,
            modal: None,
            show_help: false,
            should_quit: false,
            world: None,
            seed,
            elapsed: Duration::ZERO,
            last_archetype: None,
        }
    }

    /// The running world, once a polity has been chosen.
    pub fn world(&self) -> Option<&World> {
        self.world.as_ref()
    }

    /// Mutable access to the running world (used for scripted scenarios).
    pub fn world_mut(&mut self) -> Option<&mut World> {
        self.world.as_mut()
    }

    /// Starts the game as `player`.
    pub fn start_game(&mut self, player: PolityId) {
        let world = scenario::build_1840(player, self.seed);
        self.last_archetype = Some(world.polities[player].regime.active);
        self.selected_region = world
            .regions
            .iter()
            .position(|r| r.owner == player)
            .unwrap_or(0);
        self.world = Some(world);
        self.screen = Screen::Playing;
        self.paused = true;
        self.tab = Tab::Overview;
    }

    /// Actions offered to the player: lens verbs followed by law verbs.
    pub fn available_actions(&self) -> Vec<Verb> {
        let Some(world) = &self.world else {
            return Vec::new();
        };
        let archetype = world.polities[world.player].regime.active;
        let mut verbs = Verb::lens_verbs(archetype);
        verbs.extend(Archetype::ALL.map(Verb::EnactEconomicOrder));
        verbs.extend(TradePolicy::ALL.map(Verb::SetTradePolicy));
        verbs
    }

    /// Milliseconds of real time per game month at the current speed.
    pub fn month_interval(&self) -> Duration {
        Duration::from_millis(MONTH_MILLIS[self.speed - 1])
    }

    /// Whether game time currently flows.
    pub fn is_running(&self) -> bool {
        self.screen == Screen::Playing && !self.paused && self.modal.is_none() && !self.show_help
    }

    /// Advances real time by `dt`, ticking the world as months elapse.
    pub fn advance(&mut self, dt: Duration) {
        if self.is_running() {
            self.elapsed += dt;
            let interval = self.month_interval();
            let mut months = 0;
            while self.elapsed >= interval && months < MAX_MONTHS_PER_FRAME && self.is_running() {
                self.elapsed -= interval;
                if let Some(world) = self.world.as_mut() {
                    world.tick();
                }
                months += 1;
                self.sync_with_world();
            }
        } else {
            self.sync_with_world();
        }
    }

    /// Detects lens changes and the end of the scenario.
    fn sync_with_world(&mut self) {
        let Some(world) = &self.world else { return };
        let archetype = world.polities[world.player].regime.active;
        if world.is_over() {
            self.screen = Screen::Ended;
            return;
        }
        if self.last_archetype != Some(archetype) {
            self.last_archetype = Some(archetype);
            self.modal = Some(Modal::NewLens(archetype));
            self.paused = true;
            self.ensure_region_visible();
        }
    }

    fn ensure_region_visible(&mut self) {
        let Some(world) = &self.world else { return };
        let visible = fog::visible_regions(world);
        if !visible.contains(&self.selected_region) {
            self.selected_region = visible.first().copied().unwrap_or(0);
        }
    }

    /// Handles one key press (callers must filter out releases and repeats).
    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }
        match self.screen {
            Screen::Start => self.handle_start_key(key.code),
            Screen::Playing => self.handle_playing_key(key),
            Screen::Ended => {
                if matches!(key.code, KeyCode::Char('q') | KeyCode::Enter | KeyCode::Esc) {
                    self.should_quit = true;
                }
            }
        }
    }

    fn handle_start_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.start_index = (self.start_index + POLITY_COUNT - 1) % POLITY_COUNT
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.start_index = (self.start_index + 1) % POLITY_COUNT
            }
            KeyCode::Enter => self.start_game(self.start_index),
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            _ => {}
        }
    }

    fn handle_playing_key(&mut self, key: KeyEvent) {
        if self.modal.is_some() {
            if matches!(key.code, KeyCode::Enter | KeyCode::Esc | KeyCode::Char(' ')) {
                self.modal = None;
            }
            return;
        }
        if self.show_help {
            self.show_help = false;
            return;
        }
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('?') => self.show_help = true,
            KeyCode::Char(' ') => self.paused = !self.paused,
            KeyCode::Char('+') | KeyCode::Char('=') => self.speed = (self.speed + 1).min(5),
            KeyCode::Char('-') => self.speed = self.speed.saturating_sub(1).max(1),
            KeyCode::Char('v') => self.view = self.view.next(),
            KeyCode::Char(']') => self.select_region(1),
            KeyCode::Char('[') => self.select_region(-1),
            KeyCode::Char(c @ '1'..='5') => self.tab = Tab::ALL[c as usize - '1' as usize],
            _ => self.handle_tab_key(key),
        }
    }

    fn select_region(&mut self, step: isize) {
        let Some(world) = &self.world else { return };
        let visible = fog::visible_regions(world);
        if visible.is_empty() {
            return;
        }
        let position = visible
            .iter()
            .position(|i| *i == self.selected_region)
            .unwrap_or(0) as isize;
        let next = (position + step).rem_euclid(visible.len() as isize) as usize;
        self.selected_region = visible[next];
    }

    fn handle_tab_key(&mut self, key: KeyEvent) {
        let step = match key.code {
            KeyCode::Up | KeyCode::Char('k') => -1,
            KeyCode::Down | KeyCode::Char('j') => 1,
            _ => 0,
        };
        match self.tab {
            Tab::Actions => self.handle_actions_key(key.code, step),
            Tab::Exchange => self.handle_exchange_key(key.code, step),
            Tab::Log => {
                self.log_scroll = (self.log_scroll as isize + step).max(0) as usize;
            }
            Tab::Overview | Tab::World => {}
        }
    }

    fn handle_actions_key(&mut self, code: KeyCode, step: isize) {
        let count = self.available_actions().len();
        if count == 0 {
            return;
        }
        self.action_index = (self.action_index as isize + step).rem_euclid(count as isize) as usize;
        if code == KeyCode::Enter {
            self.perform_selected_action();
        }
    }

    fn perform_selected_action(&mut self) {
        let actions = self.available_actions();
        let Some(verb) = actions.get(self.action_index).copied() else {
            return;
        };
        let Some(world) = self.world.as_mut() else {
            return;
        };
        let player = world.player;
        self.message = Some(match verb::perform(world, player, verb) {
            Ok(()) => Message {
                text: format!("Done: {}", verb.label()),
                is_error: false,
            },
            Err(reason) => Message {
                text: reason,
                is_error: true,
            },
        });
    }

    fn handle_exchange_key(&mut self, code: KeyCode, step: isize) {
        let Some(world) = &self.world else { return };
        let partner_count = ExchangeForm::partners(world).len();
        let channel_count = self.player_channel_ids().len();
        match code {
            KeyCode::Up | KeyCode::Char('k') | KeyCode::Down | KeyCode::Char('j') => {
                if channel_count > 0 {
                    self.channel_index = (self.channel_index as isize + step)
                        .rem_euclid(channel_count as isize)
                        as usize;
                }
            }
            KeyCode::Tab => self.form.move_focus(1),
            KeyCode::BackTab => self.form.move_focus(-1),
            KeyCode::Left | KeyCode::Char('h') => self.form.adjust(-1, partner_count),
            KeyCode::Right | KeyCode::Char('l') => self.form.adjust(1, partner_count),
            KeyCode::PageUp => self.form.adjust(10, partner_count),
            KeyCode::PageDown => self.form.adjust(-10, partner_count),
            KeyCode::Char('x') => self.close_selected_channel(),
            KeyCode::Enter => self.submit_proposal(),
            _ => {}
        }
    }

    /// Ids of open channels that involve the player.
    pub fn player_channel_ids(&self) -> Vec<u64> {
        let Some(world) = &self.world else {
            return Vec::new();
        };
        world
            .channels
            .iter()
            .filter(|c| c.a == world.player || c.b == world.player)
            .map(|c| c.id)
            .collect()
    }

    fn close_selected_channel(&mut self) {
        let ids = self.player_channel_ids();
        let Some(id) = ids.get(self.channel_index).copied() else {
            return;
        };
        if let Some(world) = self.world.as_mut() {
            exchange::close(world, id);
        }
        self.channel_index = self.channel_index.saturating_sub(1);
        self.message = Some(Message {
            text: "Channel closed".into(),
            is_error: false,
        });
    }

    fn submit_proposal(&mut self) {
        let Some(world) = self.world.as_mut() else {
            return;
        };
        let proposal = self.form.proposal(world);
        let partner_name = world.polities[proposal.b].name.clone();
        self.message = Some(match exchange::propose(world, proposal) {
            Ok(true) => Message {
                text: format!("{partner_name} accepted: channel opened"),
                is_error: false,
            },
            Ok(false) => Message {
                text: format!("{partner_name} rejected the offer"),
                is_error: true,
            },
            Err(reason) => Message {
                text: reason,
                is_error: true,
            },
        });
    }
}
