//! Headless rendering and input tests driven through ratatui's TestBackend.

use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use histsim_core::regime::Archetype;
use histsim_core::scenario::{GREAT_BRITAIN, ZOMIA};
use histsim_tui::app::{App, Modal, Screen, Tab};
use histsim_tui::ui;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

fn render(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| ui::draw(frame, app)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn press(app: &mut App, code: KeyCode) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}

fn playing(player: usize) -> App {
    let mut app = App::new(7);
    app.start_game(player);
    app
}

#[test]
fn start_screen_lists_polities() {
    let app = App::new(7);
    let text = render(&app, 100, 30);
    for name in ["Great Britain", "Zomia Highlanders", "Liberal Capitalism"] {
        assert!(text.contains(name), "missing {name}\n{text}");
    }
    assert!(text.contains("Steer markets with indirect levers"));
}

#[test]
fn start_screen_enter_starts_selected_polity() {
    let mut app = App::new(7);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Playing);
    assert_eq!(app.world().unwrap().player, 1);
}

#[test]
fn liberal_player_sees_exact_numbers_and_the_whole_map() {
    let app = playing(GREAT_BRITAIN);
    let text = render(&app, 160, 45);
    println!("{text}");
    assert!(text.contains("London"));
    assert!(text.contains("Political Capital"));
    assert!(text.contains("PAUSED"));
    assert!(!text.contains('≈'), "liberal lens is exact\n{text}");
    render(&app, 100, 30);
}

#[test]
fn band_player_has_fog_of_war_and_word_figures() {
    let mut app = playing(ZOMIA);
    app.view = histsim_tui::view_preset::ViewPreset::Europe;
    let text = render(&app, 160, 45);
    assert!(!text.contains("London"), "London must be fogged\n{text}");
    assert!(text.contains("fog of war"));
    assert!(text.contains("Consensus"));
    assert!(
        ["Dire", "Scarce", "Enough", "Plenty", "Abundant"]
            .iter()
            .any(|w| text.contains(w)),
        "{text}"
    );
    println!("{}", render(&app, 100, 30));
}

#[test]
fn central_planning_player_sees_ranges_and_gets_a_lens_modal() {
    let mut app = playing(GREAT_BRITAIN);
    app.world_mut().unwrap().polities[GREAT_BRITAIN]
        .regime
        .active = Archetype::CentralPlanning;
    app.advance(Duration::ZERO);
    assert_eq!(app.modal, Some(Modal::NewLens(Archetype::CentralPlanning)));
    let text = render(&app, 160, 45);
    assert!(text.contains("A new lens is active: Central Planning"));
    press(&mut app, KeyCode::Enter);
    assert!(app.modal.is_none());
    let text = render(&app, 100, 30);
    println!("{text}");
    press(&mut app, KeyCode::Char('2'));
    println!("{}", render(&app, 100, 30));
    assert!(text.contains("Plan Authority"));
    assert!(text.contains("(") && text.contains("≈"), "{text}");
}

#[test]
fn exchange_form_proposal_opens_channel_or_reports_rejection() {
    let mut app = playing(GREAT_BRITAIN);
    press(&mut app, KeyCode::Char('3'));
    assert_eq!(app.tab, Tab::Exchange);
    let before = app.world().unwrap().channels.len();
    press(&mut app, KeyCode::Enter);
    let after = app.world().unwrap().channels.len();
    let message = app.message.clone().expect("a message is shown");
    assert!(after == before + 1 || message.is_error, "{message:?}");
    let text = render(&app, 160, 45);
    assert!(text.contains(&message.text), "{text}");
    println!("{text}");
}

#[test]
fn exchange_form_lists_protocol_reasons_and_closes_channels() {
    let mut app = playing(GREAT_BRITAIN);
    press(&mut app, KeyCode::Char('3'));
    // Gift to a partner always works for a gift-friendly lens; open one then close it.
    press(&mut app, KeyCode::Tab);
    for _ in 0..3 {
        press(&mut app, KeyCode::Left);
    }
    press(&mut app, KeyCode::Enter);
    let text = render(&app, 100, 30);
    assert!(text.contains("✗ Tribute"), "{text}");
    let opened = app.player_channel_ids().len();
    assert!(opened > 0, "the scenario or the gift opens channels");
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(app.player_channel_ids().len(), opened - 1);
}

#[test]
fn actions_tab_performs_a_verb() {
    let mut app = playing(GREAT_BRITAIN);
    press(&mut app, KeyCode::Char('2'));
    press(&mut app, KeyCode::Enter);
    let message = app.message.clone().unwrap();
    assert!(!message.is_error, "{message:?}");
    assert!(render(&app, 100, 30).contains("Done:"));
}

#[test]
fn time_flows_only_when_unpaused() {
    let mut app = playing(GREAT_BRITAIN);
    app.advance(Duration::from_secs(5));
    assert_eq!(app.world().unwrap().month, 1);
    press(&mut app, KeyCode::Char(' '));
    app.advance(Duration::from_millis(2500));
    assert_eq!(app.world().unwrap().month, 3);
}

#[test]
fn every_tab_renders_at_small_size() {
    let mut app = playing(GREAT_BRITAIN);
    for key in ['1', '2', '3', '4', '5'] {
        press(&mut app, KeyCode::Char(key));
        render(&app, 100, 30);
    }
    press(&mut app, KeyCode::Char('?'));
    assert!(render(&app, 100, 30).contains("Help"));
}

#[test]
fn ended_scenario_shows_the_era_ledger() {
    let mut app = playing(GREAT_BRITAIN);
    let world = app.world_mut().unwrap();
    world.year = world.end_year + 1;
    app.advance(Duration::ZERO);
    assert_eq!(app.screen, Screen::Ended);
    let text = render(&app, 100, 30);
    assert!(text.contains("Era Ledger") && text.contains("Final regime"));
}

#[test]
fn simulating_for_years_keeps_every_screen_renderable() {
    let mut app = playing(GREAT_BRITAIN);
    press(&mut app, KeyCode::Char(' '));
    for _ in 0..5 {
        press(&mut app, KeyCode::Char('+'));
    }
    for _ in 0..40 {
        app.advance(Duration::from_secs(1));
        if app.modal.is_some() {
            press(&mut app, KeyCode::Enter);
        }
        for key in ['1', '2', '3', '4', '5'] {
            press(&mut app, KeyCode::Char(key));
            render(&app, 100, 30);
        }
    }
    press(&mut app, KeyCode::Char('1'));
    assert!(app.world().unwrap().year > 1840);
    println!("{}", render(&app, 160, 45));
}
