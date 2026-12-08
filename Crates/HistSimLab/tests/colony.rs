//! Headless tests of the Space Colony lab: rendering, interaction, language and determinism.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn open(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("colony"));
    app
}

/// Founds Alpha Centauri and advances until home has heard of the landfall.
fn found_and_hear_of_alpha(app: &mut App) {
    type_keys(app, "n");
    for _ in 0..40 {
        type_keys(app, "f");
        if render(app, 120, 40).contains("picture: news as of") {
            return;
        }
    }
    panic!("never heard of landfall");
}

#[test]
fn opens_and_renders_at_both_sizes() {
    let app = open(1);
    for (w, h) in [(120, 40), (80, 24)] {
        let screen = render(&app, w, h);
        assert!(screen.contains("Colonies"), "{w}x{h}\n{screen}");
        assert!(screen.contains("Alpha Centauri"));
        assert!(screen.contains("Mars"));
    }
}

#[test]
fn every_mode_renders_at_both_sizes() {
    for keys in ["c", "t", "g", "cn", "nf", "nfgc", "nft"] {
        let mut app = open(2);
        type_keys(&mut app, keys);
        for (w, h) in [(120, 40), (80, 24), (40, 8), (20, 5)] {
            let _ = render(&app, w, h);
        }
    }
}

#[test]
fn space_advances_the_year() {
    let mut app = open(1);
    assert!(render(&app, 120, 40).contains("Year 2200"));
    press(&mut app, KeyCode::Char(' '));
    assert!(render(&app, 120, 40).contains("Year 2201"));
    type_keys(&mut app, "f");
    assert!(render(&app, 120, 40).contains("Year 2211"));
}

#[test]
fn founding_sends_a_ship_and_news_arrives_late() {
    let mut app = open(1);
    type_keys(&mut app, "n");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Ship sent to Alpha Centauri"), "{screen}");
    assert!(screen.contains("ship under way"));
    found_and_hear_of_alpha_after_launch(&mut app);
}

fn found_and_hear_of_alpha_after_launch(app: &mut App) {
    for _ in 0..40 {
        type_keys(app, "f");
        let screen = render(app, 120, 40);
        if screen.contains("picture: news as of") {
            assert!(screen.contains("y old"), "stale age is shown");
            return;
        }
    }
    panic!("never heard of landfall");
}

#[test]
fn orders_are_refused_before_landfall_news_and_queue_afterwards() {
    let mut app = open(1);
    type_keys(&mut app, "n");
    type_keys(&mut app, "o");
    assert!(render(&app, 120, 40).contains("no landfall news"));
    let mut app = open(1);
    found_and_hear_of_alpha(&mut app);
    type_keys(&mut app, "o");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("will arrive"), "{screen}");
    assert!(screen.contains("ETA"), "{screen}");
}

#[test]
fn arrow_keys_change_the_order_type() {
    let mut app = open(1);
    let before = render(&app, 120, 40);
    press(&mut app, KeyCode::Right);
    let after = render(&app, 120, 40);
    assert!(before.contains("Raise remittance"));
    assert!(after.contains("Lower remittance"));
}

#[test]
fn god_view_reveals_the_true_state() {
    let mut app = open(1);
    type_keys(&mut app, "n");
    type_keys(&mut app, "ffff");
    let hidden = render(&app, 120, 40);
    assert!(!hidden.contains("GOD VIEW"));
    type_keys(&mut app, "g");
    let shown = render(&app, 120, 40);
    assert!(shown.contains("GOD VIEW"));
    assert!(shown.contains("true state now"), "{shown}");
}

#[test]
fn charter_editor_changes_the_draft() {
    let mut app = open(1);
    type_keys(&mut app, "c");
    let before = render(&app, 120, 40);
    assert!(before.contains("Charter draft"));
    assert!(before.contains("10%"));
    press(&mut app, KeyCode::Right);
    let after = render(&app, 120, 40);
    assert!(after.contains("15%"), "{after}");
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Right);
    assert!(render(&app, 120, 40).contains("elected assembly"));
    type_keys(&mut app, "c");
    assert!(render(&app, 120, 40).contains("Colonies"));
}

#[test]
fn trade_panel_prices_transit_interest() {
    let mut app = open(1);
    type_keys(&mut app, "t");
    let before = render(&app, 120, 40);
    assert!(before.contains("Landed-cost multiplier"), "{before}");
    assert!(before.contains("Krugman"));
    assert!(before.contains("5.0%"));
    press(&mut app, KeyCode::Right);
    assert!(render(&app, 120, 40).contains("5.5%"));
    type_keys(&mut app, "]");
    assert!(render(&app, 120, 40).contains("0.35c"));
}

#[test]
fn japanese_mode_renders_every_screen() {
    let mut app = open(1);
    press(&mut app, KeyCode::F(2));
    for keys in ["", "t", "t", "c", "c", "n"] {
        type_keys(&mut app, keys);
        for (w, h) in [(120, 40), (80, 24)] {
            let _ = render(&app, w, h);
        }
    }
    let screen = render(&app, 120, 40);
    assert!(screen.contains("植民地"), "{screen}");
}

#[test]
fn same_seed_gives_identical_screens() {
    let play = |seed| {
        let mut app = open(seed);
        type_keys(&mut app, "nffffffgo");
        render(&app, 120, 40)
    };
    assert_eq!(play(7), play(7));
}

#[test]
fn order_result_reaches_home_one_lag_after_arrival() {
    let mut app = open(1);
    found_and_hear_of_alpha(&mut app);
    type_keys(&mut app, "o");
    let (mut saw_pending, mut saw_result) = (false, false);
    for _ in 0..30 {
        press(&mut app, KeyCode::Char(' '));
        let screen = render(&app, 120, 40);
        saw_pending |= screen.contains("home learns the result");
        if screen.contains("situation:") {
            saw_result = true;
            break;
        }
    }
    assert!(
        saw_pending,
        "result must be hidden while the reply is in flight"
    );
    assert!(saw_result, "result must eventually reach home");
}
