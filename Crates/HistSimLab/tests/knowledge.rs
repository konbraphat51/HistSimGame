//! Headless tests of the technology lab: layout, interactions, fog, Japanese mode and determinism.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn opened(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("knowledge"));
    app
}

#[test]
fn opens_and_renders_at_both_sizes() {
    let app = opened(1);
    for (w, h) in [(120, 40), (80, 24), (60, 12)] {
        let screen = render(&app, w, h);
        assert!(!screen.is_empty());
    }
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Fire control"));
    assert!(screen.contains("Event log"));
    assert!(screen.contains("Why"));
}

#[test]
fn stepping_produces_events_and_changes_the_screen() {
    let mut app = opened(2);
    let before = render(&app, 120, 40);
    type_keys(&mut app, "nnn");
    let after = render(&app, 120, 40);
    assert_ne!(before, after);
    assert!(after.contains("discovered") || after.contains("appears") || after.contains("learns"));
}

#[test]
fn selection_changes_why_panel() {
    let mut app = opened(3);
    let first = render(&app, 120, 40);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    let second = render(&app, 120, 40);
    assert!(first.contains("Fire control (craft)"));
    assert!(second.contains("Pottery (craft)"));
    assert!(second.contains("Hard needs"));
}

#[test]
fn hazard_breakdown_shows_factors() {
    let mut app = opened(3);
    press(&mut app, KeyCode::Down);
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Cordage (craft)"));
    assert!(screen.contains("Discovery hazard"));
    assert!(screen.contains("readiness"));
    assert!(screen.contains("explorers"));
}

#[test]
fn isolation_plague_style_and_fund_act_visibly() {
    let mut app = opened(4);
    type_keys(&mut app, "i");
    assert!(render(&app, 120, 40).contains("ISOLATED"));
    type_keys(&mut app, "p");
    assert!(render(&app, 120, 40).contains("Plague in"));
    let before = render(&app, 120, 40);
    type_keys(&mut app, "s");
    assert!(render(&app, 120, 40).contains("research style"));
    assert_ne!(before, render(&app, 120, 40));
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    type_keys(&mut app, "f");
    assert!(render(&app, 120, 40).contains("You fund the search"));
    type_keys(&mut app, "w");
    assert!(render(&app, 120, 40).contains("Polity info"));
}

#[test]
fn other_polities_are_seen_through_fog() {
    let mut app = opened(5);
    press(&mut app, KeyCode::Tab);
    let screen = render(&app, 120, 40);
    assert!(screen.contains("???"));
    assert!(screen.contains("what you can observe"));
    assert!(!screen.contains("Resources: clay"));
    press(&mut app, KeyCode::BackTab);
    assert!(render(&app, 120, 40).contains("(you)"));
}

#[test]
fn japanese_mode_renders() {
    let mut app = opened(6);
    type_keys(&mut app, "nn");
    press(&mut app, KeyCode::F(2));
    for (w, h) in [(120, 40), (80, 24)] {
        let screen = render(&app, w, h);
        assert!(screen.contains("火の制御") || screen.contains("知識"));
    }
}

#[test]
fn same_seed_renders_identically() {
    let play = |seed| {
        let mut app = opened(seed);
        type_keys(&mut app, "nnnipn");
        render(&app, 100, 30)
    };
    assert_eq!(play(9), play(9));
    assert_ne!(play(9), play(10));
}
