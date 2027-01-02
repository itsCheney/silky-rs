//! Leaving a replayed scene, in every game that does it by the shared rules.

use crate::games::apeiria::REPLAY_VAR;
use crate::screens::Action;
use crate::wheel_tests::synthetic;
use crate::State;

fn asked(exe: &str, state: State, vars: &[(usize, i32)]) -> Option<&'static str> {
    let (mut s, dir) = synthetic(exe, "replay");
    s.state = state;
    s.ui.title = None;
    s.play.screen = None;
    for &(i, v) in vars {
        s.vm.set_h(i, v);
    }
    s.secondary_click().unwrap();
    let action = s.play.dialog.as_ref().map(|d| match d.action {
        Action::ReplayReturn => "scene list",
        Action::ComicReturn => "title",
        Action::CollectionReturn { restart: true } => "collection again",
        Action::CollectionReturn { restart: false } => "collection",
        _ => "other",
    });
    if let Some(d) = s.play.dialog.take() {
        // Yes answers a message with 1 (in place of its 0) and a selection
        // with -1. The made-up script then has nothing to go on with.
        if !matches!(d.action, Action::CollectionReturn { restart: true }) {
            let answer = match s.state {
                State::Text => {
                    s.vm.push(0);
                    1
                }
                _ => -1,
            };
            let _ = s.carry_out(d.action);
            assert_eq!(s.vm.pop().unwrap().int(), answer, "{exe}");
        }
    } else {
        // Nothing asked in a replay: the click is not the setting's either.
        assert!(
            vars.is_empty() || !s.ui.window_hidden || vars == [(55, 1)],
            "{exe} {vars:?}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
    action
}

#[test]
fn a_replayed_scene_asks_to_leave() {
    let message = |exe, vars: &[(usize, i32)]| asked(exe, State::Text, vars);
    let choice = |exe, vars: &[(usize, i32)]| asked(exe, State::Choice, vars);
    let scene = [(REPLAY_VAR, 1)];
    for exe in [
        "apeiria.exe",
        "casablanca.exe",
        "kotonatsu.exe",
        "kanoseka.exe",
        "fuyukuru.exe",
        "kimaten2.exe",
        "butterflyseeker.exe",
        "chaosnightmare.exe",
        "doukyuusei.exe",
        "haitoku.exe",
        "doujin.exe",
    ] {
        assert_eq!(message(exe, &scene), Some("scene list"), "{exe}");
        assert_eq!(message(exe, &[]), None, "{exe}");
    }
    // The doujinshi screen goes back to the title instead.
    let (mut s, dir) = synthetic("doujin.exe", "replay-comic");
    s.state = State::Text;
    s.ui.title = None;
    s.rt.scene.comic = Some(Default::default());
    s.vm.set_h(REPLAY_VAR, 1);
    s.secondary_click().unwrap();
    let action = s.play.dialog.as_ref().map(|d| &d.action);
    assert!(matches!(action, Some(Action::ComicReturn)));
    std::fs::remove_dir_all(dir).unwrap();
    for exe in [
        "apeiria.exe",
        "casablanca.exe",
        "kotonatsu.exe",
        "kanoseka.exe",
        "doujin.exe",
        "fuyukuru.exe",
        "kimaten2.exe",
        "butterflyseeker.exe",
        "chaosnightmare.exe",
    ] {
        assert_eq!(message(exe, &[(55, 1)]), Some("scene list"), "{exe}");
        assert_eq!(message(exe, &[(REPLAY_VAR, 2), (55, 1)]), None, "{exe}");
        assert_eq!(choice(exe, &[(55, 1)]), None, "{exe}");
        assert_eq!(choice(exe, &scene), Some("scene list"), "{exe}");
    }
    assert_eq!(choice("doukyuusei.exe", &scene), Some("scene list"));
    assert_eq!(choice("haitoku.exe", &scene), Some("scene list"));
    assert_eq!(
        message("haitoku.exe", &[(REPLAY_VAR, 2)]),
        Some("collection again")
    );
    assert_eq!(message("haitoku.exe", &[(72, 1)]), Some("collection"));
    assert_eq!(choice("haitoku.exe", &[(72, 1)]), Some("collection"));
}

#[test]
fn a_hidden_window_comes_back_before_the_replay_question() {
    let (mut s, dir) = synthetic("fuyukuru.exe", "replay-hidden");
    s.state = State::Text;
    s.ui.title = None;
    s.vm.set_h(REPLAY_VAR, 1);
    s.ui.window_hidden = true;
    s.secondary_click().unwrap();
    assert!(!s.ui.window_hidden && s.play.dialog.is_none());
    std::fs::remove_dir_all(dir).unwrap();
}
