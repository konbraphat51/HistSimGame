//! Headless tests of the Firm under Host Regimes lab.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn open(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("firm"));
    app
}

#[test]
fn opens_and_renders_at_both_sizes() {
    let app = open(1);
    for (w, h) in [(120, 40), (80, 24), (60, 16), (30, 8)] {
        assert!(!render(&app, w, h).is_empty());
    }
    let wide = render(&app, 120, 40);
    for needle in [
        "Stocks",
        "Year log",
        "Liberal corporation",
        "Yardstick",
        "Set price",
        "Not in this host",
        "Binding:",
        "S_a Attention",
        "House 160",
    ] {
        assert!(wide.contains(needle), "missing {needle}\n{wide}");
    }
    let compact = render(&app, 80, 24);
    for needle in ["Why: last year", "Yardstick", "S_f Liquidity", "Binding:"] {
        assert!(compact.contains(needle), "missing {needle}\n{compact}");
    }
}

#[test]
fn hosts_change_verbs_and_yardstick() {
    let mut app = open(2);
    let liberal = render(&app, 120, 40);
    type_keys(&mut app, "3");
    let planning = render(&app, 120, 40);
    assert_ne!(liberal, planning);
    assert!(planning.contains("Bargain plan down"));
    assert!(planning.contains("plan fulfilment"));
    assert!(!planning.contains("Lobby for a tariff"));
    type_keys(&mut app, "4");
    let tributary = render(&app, 120, 40);
    assert!(tributary.contains("Bid for the tax farm"));
    assert!(tributary.contains("secured wealth"));
    type_keys(&mut app, "5");
    let patronal = render(&app, 120, 40);
    assert!(patronal.contains("Pay your patron"));
    assert!(patronal.contains("assets retained"));
    type_keys(&mut app, "2");
    assert!(render(&app, 120, 40).contains("Accept export target"));
}

#[test]
fn absent_verbs_explain_why() {
    let mut app = open(2);
    type_keys(&mut app, "3");
    // Planning offers 5 verbs; the next entry is the first absent one.
    for _ in 0..5 {
        press(&mut app, KeyCode::Down);
    }
    let screen = render(&app, 120, 40);
    assert!(
        screen.contains("not available: prices are set by"),
        "{screen}"
    );
}

#[test]
fn verbs_and_years_change_visible_state() {
    let mut app = open(3);
    let before = render(&app, 120, 40);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    let acted = render(&app, 120, 40);
    assert_ne!(before, acted);
    assert!(acted.contains("You: Invest on credit"));
    press(&mut app, KeyCode::Enter);
    assert!(render(&app, 120, 40).contains("already done this year"));
    press(&mut app, KeyCode::Char(' '));
    let stepped = render(&app, 120, 40);
    assert!(stepped.contains("Sales"));
    assert!(stepped.contains("Risks rolled"));
}

#[test]
fn comparison_table_lists_all_hosts() {
    let mut app = open(4);
    type_keys(&mut app, "c");
    let screen = render(&app, 80, 24);
    for needle in [
        "Same plant, five games",
        "Liberal corporation",
        "National champion",
        "Enterprise director",
        "Tax farmer",
        "Client of a patron",
        "End cause",
    ] {
        assert!(screen.contains(needle), "missing {needle}\n{screen}");
    }
    type_keys(&mut app, "c");
    assert!(render(&app, 80, 24).contains("Year log"));
}

#[test]
fn the_house_outlives_the_entity_and_can_refound() {
    for seed in 0..60 {
        let mut app = open(seed);
        type_keys(&mut app, "4");
        // Hide wealth (4th tributary verb), then let the years run.
        for _ in 0..3 {
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Enter);
        for _ in 0..30 {
            press(&mut app, KeyCode::Char(' '));
        }
        if !render(&app, 120, 40).contains("ENTITY ENDED") {
            continue;
        }
        press(&mut app, KeyCode::Char('f'));
        let refounded = render(&app, 120, 40);
        if refounded.contains("mill 2") {
            return;
        }
    }
    panic!("no seed left the house alive after the entity ended");
}

#[test]
fn japanese_mode_renders() {
    let mut app = open(5);
    press(&mut app, KeyCode::F(2));
    press(&mut app, KeyCode::Char(' '));
    for (w, h) in [(120, 40), (80, 24)] {
        let screen = render(&app, w, h);
        assert!(screen.contains("物差し"), "{screen}");
        assert!(screen.contains("年次ログ"), "{screen}");
    }
    type_keys(&mut app, "3");
    let planning = render(&app, 120, 40);
    assert!(planning.contains("計画目標を値切る"), "{planning}");
    type_keys(&mut app, "c");
    assert!(render(&app, 80, 24).contains("同じ工場、5つのゲーム"));
}

#[test]
fn same_seed_renders_identically() {
    let play = |seed: u64| {
        let mut app = open(seed);
        type_keys(&mut app, "3  ");
        press(&mut app, KeyCode::Enter);
        type_keys(&mut app, "  4  c");
        render(&app, 120, 40)
    };
    assert_eq!(play(9), play(9));
}
