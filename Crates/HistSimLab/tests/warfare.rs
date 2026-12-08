//! Headless tests of the War and Bargaining lab: rendering, interaction, localization and determinism.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn open(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("warfare"));
    app
}

fn views(app: &mut App) -> Vec<String> {
    let mut screens = Vec::new();
    for _ in 0..3 {
        screens.push(render(app, 120, 40));
        press(app, KeyCode::Tab);
    }
    screens
}

#[test]
fn opens_and_renders_every_view_at_both_sizes() {
    let mut app = open(1);
    for _ in 0..3 {
        for (w, h) in [(120, 40), (80, 24), (50, 14)] {
            let screen = render(&app, w, h);
            assert!(screen.contains("Battle") && screen.contains("Bargaining"));
        }
        press(&mut app, KeyCode::Tab);
    }
}

#[test]
fn battle_steps_and_report_explains_the_break() {
    let mut app = open(2);
    let before = render(&app, 120, 40);
    assert!(before.contains("Why cohesion falls"));
    press(&mut app, KeyCode::Char(' '));
    assert_ne!(before, render(&app, 120, 40));
    type_keys(&mut app, "b");
    let after = render(&app, 120, 40);
    assert!(after.contains("cohesion broke at hour"), "{after}");
    assert!(after.contains("Contribution to the break"));
    assert!(after.contains("in pursuit"));
}

#[test]
fn battle_scenario_can_be_switched() {
    let mut app = open(2);
    let first = render(&app, 120, 40);
    press(&mut app, KeyCode::Right);
    assert_ne!(first, render(&app, 120, 40));
}

#[test]
fn campaign_orders_travel_with_delay_and_supply_is_drawn() {
    let mut app = open(3);
    press(&mut app, KeyCode::Tab);
    let start = render(&app, 120, 40);
    assert!(start.contains("DEPOT"));
    assert!(start.contains("Orders and command delay"));
    press(&mut app, KeyCode::Enter);
    let sent = render(&app, 120, 40);
    assert!(sent.contains("in transit"), "{sent}");
    assert!(sent.contains("ETA"));
    for _ in 0..6 {
        press(&mut app, KeyCode::Char(' '));
    }
    let later = render(&app, 120, 40);
    assert!(later.contains("Commander holds: Hold the river"), "{later}");
}

#[test]
fn campaign_intent_cycles_and_threshold_adjusts() {
    let mut app = open(3);
    press(&mut app, KeyCode::Tab);
    type_keys(&mut app, "i");
    assert!(render(&app, 120, 40).contains("Advance if enemy weak"));
    let before = render(&app, 120, 40);
    press(&mut app, KeyCode::Right);
    assert_ne!(before, render(&app, 120, 40));
}

#[test]
fn campaign_advance_order_leads_to_contact_and_battle() {
    let mut app = open(4);
    press(&mut app, KeyCode::Tab);
    type_keys(&mut app, "iii");
    press(&mut app, KeyCode::Enter);
    for _ in 0..14 {
        press(&mut app, KeyCode::Char(' '));
    }
    let screen = render(&app, 120, 40);
    assert!(screen.contains("CONTACT"), "{screen}");
    type_keys(&mut app, "b");
    assert!(render(&app, 120, 40).contains("Campaign battle"));
    type_keys(&mut app, "b");
    assert!(render(&app, 120, 40).contains("Battle report"));
}

#[test]
fn bargaining_shows_war_reason_and_beliefs_converge() {
    let mut app = open(5);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    let start = render(&app, 120, 40);
    assert!(start.contains("Bargaining range"));
    assert!(start.contains("Private information"), "{start}");
    press(&mut app, KeyCode::Char(' '));
    assert!(render(&app, 120, 40).contains("WAR"));
    for _ in 0..4 {
        type_keys(&mut app, "b");
    }
    let end = render(&app, 120, 40);
    assert!(end.contains("A settlement exists"), "{end}");
}

#[test]
fn bargaining_offer_mobilize_and_cases() {
    let mut app = open(6);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    let before = render(&app, 120, 40);
    type_keys(&mut app, "m");
    assert_ne!(before, render(&app, 120, 40));
    for _ in 0..3 {
        type_keys(&mut app, "n");
    }
    let control = render(&app, 120, 40);
    assert!(control.contains("Control case"));
    assert!(control.contains("A settlement exists"));
    press(&mut app, KeyCode::Enter);
    assert!(render(&app, 120, 40).contains("SETTLED"));
}

#[test]
fn commitment_and_indivisibility_are_named() {
    let mut app = open(7);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    type_keys(&mut app, "n");
    assert!(render(&app, 120, 40).contains("Commitment problem"));
    type_keys(&mut app, "n");
    assert!(render(&app, 120, 40).contains("Indivisible stake"));
}

#[test]
fn japanese_mode_renders_every_view() {
    let mut app = open(8);
    press(&mut app, KeyCode::F(2));
    for screen in views(&mut app) {
        assert!(!screen.is_empty());
    }
    let screens = views(&mut app);
    assert!(screens[0].contains("凝集力"));
    assert!(screens[1].contains("補給"));
    assert!(screens[2].contains("交渉可能範囲"));
    for (w, h) in [(80, 24), (60, 18)] {
        for _ in 0..3 {
            render(&app, w, h);
            press(&mut app, KeyCode::Tab);
        }
    }
}

#[test]
fn same_seed_renders_the_same() {
    let play = |seed| {
        let mut app = open(seed);
        type_keys(&mut app, "b");
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Enter);
        for _ in 0..5 {
            press(&mut app, KeyCode::Char(' '));
        }
        press(&mut app, KeyCode::Tab);
        type_keys(&mut app, "mb");
        views(&mut app)
    };
    assert_eq!(play(9), play(9));
}

#[test]
fn reset_restores_the_start() {
    let mut app = open(10);
    let start = render(&app, 120, 40);
    type_keys(&mut app, "b");
    press(&mut app, KeyCode::Char(' '));
    type_keys(&mut app, "r");
    let after = render(&app, 120, 40);
    assert!(after.contains("Reset"));
    assert_eq!(
        start.lines().skip(3).collect::<Vec<_>>(),
        after.lines().skip(3).collect::<Vec<_>>()
    );
}
