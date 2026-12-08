//! Headless tests of the culture lab UI: rendering at two sizes, key interactions, Japanese mode and determinism.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn opened(seed: u64) -> App {
    let mut app = App::new(seed);
    app.open_lab("culture");
    app
}

#[test]
fn opens_and_renders_at_both_sizes() {
    let app = opened(1);
    for (w, h) in [(120, 40), (80, 24), (60, 16), (30, 10)] {
        let screen = render(&app, w, h);
        assert!(!screen.is_empty());
    }
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Court elite") && screen.contains("Distribution: Market"));
    assert!(screen.contains("Credibility") && screen.contains("Event log"));
    let small = render(&app, 80, 24);
    assert!(small.contains("Port merch") && small.contains("Reported"));
}

#[test]
fn space_steps_the_year() {
    let mut app = opened(1);
    assert!(render(&app, 120, 40).contains("Y0"));
    type_keys(&mut app, "   ");
    assert!(render(&app, 120, 40).contains("Y3"));
}

#[test]
fn selection_keys_change_the_view() {
    let mut app = opened(1);
    press(&mut app, KeyCode::Right);
    assert!(render(&app, 120, 40).contains("Distribution: Religion"));
    press(&mut app, KeyCode::Down);
    assert!(render(&app, 120, 40).contains("Temple clergy/"));
}

#[test]
fn controls_change_visible_state_and_log() {
    let mut app = opened(1);
    type_keys(&mut app, "pttttt");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Prop ON") && screen.contains("Trade 5/10"));
    assert!(screen.contains("Propaganda campaign ON"));
    type_keys(&mut app, "rrrx");
    assert!(render(&app, 120, 40).contains("Economic shock"));
}

#[test]
fn survey_replaces_the_estimated_marker() {
    let mut app = opened(1);
    assert!(render(&app, 120, 40).contains("est.=rep."));
    type_keys(&mut app, "v");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("honest") && screen.contains("Survey:"));
}

#[test]
fn cascade_is_visible_after_propaganda_repression_and_shock() {
    let mut app = opened(1);
    type_keys(&mut app, "prrr");
    for _ in 0..4 {
        type_keys(&mut app, "g");
    }
    type_keys(&mut app, "x ");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("CASCADE"), "{screen}");
    assert!(screen.contains("REGIME CRISIS"));
}

#[test]
fn japanese_mode_renders() {
    let mut app = opened(1);
    press(&mut app, KeyCode::F(2));
    type_keys(&mut app, "ptt ");
    for (w, h) in [(120, 40), (80, 24)] {
        let screen = render(&app, w, h);
        assert!(screen.contains("宮廷エリート"), "{screen}");
    }
    assert!(render(&app, 120, 40).contains("分布"));
}

#[test]
fn same_seed_renders_identically() {
    let play = |seed: u64| {
        let mut app = opened(seed);
        type_keys(&mut app, "ptttgvx g");
        render(&app, 120, 40)
    };
    assert_eq!(play(5), play(5));
    assert_ne!(play(5), play(6));
}
