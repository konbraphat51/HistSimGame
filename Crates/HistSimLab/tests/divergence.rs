//! Headless tests of the Geography and Divergence lab.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn open(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("divergence"));
    app
}

#[test]
fn opens_and_renders_at_both_sizes() {
    let app = open(1);
    for (w, h) in [(120, 40), (80, 24), (60, 16)] {
        let screen = render(&app, w, h);
        assert!(
            screen.contains("Fertile Crescent") || screen.contains("Sahara"),
            "{w}x{h}"
        );
    }
    assert!(render(&app, 120, 40).contains("Physical inputs"));
}

#[test]
fn stepping_advances_the_year_and_fills_the_log() {
    let mut app = open(1);
    let before = render(&app, 120, 40);
    assert!(before.contains("10000 BC"));
    type_keys(&mut app, " ");
    assert!(render(&app, 120, 40).contains("9900 BC"));
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Enter);
    assert!(render(&app, 120, 40).contains("begins farming"));
    press(&mut app, KeyCode::Char('f'));
    assert!(render(&app, 120, 40).contains("AD 1500"));
}

#[test]
fn selection_changes_the_inputs_panel() {
    let mut app = open(1);
    assert!(render(&app, 120, 40).contains("Fertile Crescent"));
    press(&mut app, KeyCode::Down);
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Nile Valley"));
    assert!(screen.contains("Rivers / coast / disease"));
}

#[test]
fn why_panel_explains_the_selected_region() {
    let mut app = open(2);
    press(&mut app, KeyCode::Char('f'));
    type_keys(&mut app, "w");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Why here?"));
    assert!(screen.contains("First Farming"));
    assert!(screen.contains("Shocks suffered"));
    // Next metric changes the explained quantity.
    press(&mut app, KeyCode::Right);
    assert!(render(&app, 120, 40).contains("First Herding"));
}

#[test]
fn monte_carlo_view_shows_histograms_and_marks_this_run() {
    let mut app = open(3);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    assert!(render(&app, 120, 40).contains("No Monte Carlo yet"));
    type_keys(&mut app, "f");
    type_keys(&mut app, "m");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("200 seeds"));
    assert!(screen.contains("Leader at AD 1500"));
    assert!(screen.contains("this run"));
    let compact = render(&app, 80, 24);
    assert!(compact.contains("Monte Carlo"));
}

#[test]
fn map_view_places_region_codes() {
    let mut app = open(1);
    press(&mut app, KeyCode::Tab);
    let screen = render(&app, 120, 40);
    assert!(screen.contains("World map"));
    for code in ["FCr", "Sah", "Yan", "Mes", "Aus"] {
        assert!(screen.contains(code), "missing {code}");
    }
    render(&app, 80, 24);
}

#[test]
fn new_seed_changes_the_world() {
    let mut app = open(1);
    press(&mut app, KeyCode::Char('f'));
    let first = render(&app, 120, 40);
    type_keys(&mut app, "nf");
    let second = render(&app, 120, 40);
    assert_ne!(first, second);
    assert!(second.contains("seed 2"));
}

#[test]
fn japanese_mode_renders() {
    let mut app = open(1);
    press(&mut app, KeyCode::F(2));
    press(&mut app, KeyCode::Char('f'));
    type_keys(&mut app, "w");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("肥沃な三日月地帯"));
    assert!(screen.contains("なぜここか"));
    press(&mut app, KeyCode::Tab);
    render(&app, 80, 24);
    type_keys(&mut app, "m");
    assert!(render(&app, 120, 40).contains("モンテカルロ"));
    render(&app, 80, 24);
}

#[test]
fn same_seed_renders_identically() {
    let render_run = || {
        let mut app = open(5);
        type_keys(&mut app, "fw");
        render(&app, 120, 40)
    };
    assert_eq!(render_run(), render_run());
}

#[test]
fn tiny_terminals_do_not_panic() {
    let mut app = open(1);
    type_keys(&mut app, "fw");
    for (w, h) in [(20, 6), (40, 10), (10, 3)] {
        render(&app, w, h);
        press(&mut app, KeyCode::Tab);
        render(&app, w, h);
    }
}
