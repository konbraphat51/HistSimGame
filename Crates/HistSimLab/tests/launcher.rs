//! Launcher tests: menu, opening labs, help overlay and language toggle.

mod common;

use common::{press, render};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

#[test]
fn menu_lists_every_lab() {
    let app = App::new(1);
    let screen = render(&app, 120, 40);
    assert!(screen.contains("HistSimGame Labs"));
    assert_eq!(app.labs.len(), 12);
    for lab in &app.labs {
        assert!(screen.contains(lab.title(app.lang)), "missing {}", lab.id());
    }
}

#[test]
fn every_lab_opens_renders_and_returns() {
    let mut app = App::new(2);
    for index in 0..app.labs.len() {
        press(
            &mut app,
            KeyCode::Char(histsim_lab::app::menu_shortcut(index)),
        );
        assert_eq!(app.open, Some(index));
        for (w, h) in [(120, 40), (80, 24)] {
            render(&app, w, h);
        }
        press(&mut app, KeyCode::F(1));
        render(&app, 100, 30);
        press(&mut app, KeyCode::Esc);
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.open, None);
    }
}

#[test]
fn language_toggle_switches_to_japanese() {
    let mut app = App::new(3);
    press(&mut app, KeyCode::F(2));
    let screen = render(&app, 120, 40);
    assert!(screen.contains("体験プロトタイプ"));
}

#[test]
fn q_quits_from_menu() {
    let mut app = App::new(4);
    press(&mut app, KeyCode::Char('q'));
    assert!(app.should_quit);
}

#[test]
fn footer_keeps_help_and_menu_keys_at_narrow_width() {
    let pinned = [("F1", "all keys"), ("Esc", "menu")];
    let keys = [
        ("Space", "step"),
        ("Enter", "confirm"),
        ("Tab", "view"),
        ("w", "why"),
    ];
    let fitted = histsim_lab::app::fit_footer_keys(&keys, &pinned, 40);
    assert_eq!(fitted.last(), Some(&("Esc", "menu")));
    assert!(fitted.contains(&("F1", "all keys")));
    assert!(fitted.len() < keys.len() + pinned.len());
    let wide = histsim_lab::app::fit_footer_keys(&keys, &pinned, 200);
    assert_eq!(wide.len(), keys.len() + pinned.len());
}

#[test]
fn menu_shows_every_lab_at_small_size() {
    let app = App::new(4);
    let screen = render(&app, 80, 24);
    for lab in &app.labs {
        assert!(screen.contains(lab.title(app.lang)), "missing {}", lab.id());
    }
    assert_eq!(histsim_lab::app::menu_lines_per_item(12, 40), 3);
    assert_eq!(histsim_lab::app::menu_lines_per_item(12, 22), 1);
}
