//! Skip and the jump to the next scene, in every game.

use crate::ui::{bar, Button};
use crate::wheel_tests::{synthetic, PROGRAMS};
use crate::State;

/// Programs whose jump button is the one of the shared engine.
fn has_jump(exe: &str) -> bool {
    !matches!(exe, "nanairo.exe" | "shinsounoise.exe" | "doukyuusei.exe")
}

#[test]
fn the_jump_stops_at_unread_text_and_a_scene_marker() {
    for exe in PROGRAMS.into_iter().filter(|e| has_jump(e)) {
        let (mut s, dir) = synthetic(exe, "jump");
        s.state = State::Text;
        s.ui.title = None;

        // Skip of all text is not what the button does: it stops at an
        // unread line whatever the skip settings say.
        s.rt.system.settings.skip_read_only = false;
        s.rt.play.read_before = false;
        s.press(Button::Bar(bar::NEXT_CHOICE)).unwrap();
        s.tick(1).unwrap();
        assert!(!s.ui.skip, "{exe}: went past an unread line");

        s.rt.play.read_before = true;
        s.press(Button::Bar(bar::NEXT_CHOICE)).unwrap();
        assert!(s.ui.skip && s.rt.play.jump_scene_skip, "{exe}");
        let title = s.rt.assets.game().title;
        let (command, sub) = match title {
            silky_format::game::Title::Haitoku => (26, -1),
            _ => (crate::games::cmd::PORTRAIT, 4),
        };
        s.rt.scene_marker(title, command, sub);
        assert!(s.rt.play.jump_stopped, "{exe}: ran past a scene start");
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn right_click_stops_skip_before_anything_else() {
    for exe in PROGRAMS
        .into_iter()
        .filter(|e| !matches!(*e, "doukyuusei.exe" | "nanairo.exe"))
    {
        let (mut s, dir) = synthetic(exe, "right");
        s.state = State::Text;
        s.ui.title = None;
        s.ui.skip = true;
        s.secondary_click().unwrap();
        assert!(!s.ui.skip && !s.ui.window_hidden, "{exe}");

        s.ui.auto = true;
        s.secondary_click().unwrap();
        let keeps = matches!(
            exe,
            "apeiria.exe" | "casablanca.exe" | "kotonatsu.exe" | "haitoku.exe"
        );
        // シンソウノイズ has its own handling.
        if exe != "shinsounoise.exe" {
            assert_eq!(s.ui.auto, keeps, "{exe}: auto mode");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
