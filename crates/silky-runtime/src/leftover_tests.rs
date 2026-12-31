//! State that must not outlive a load or a return to the title.

use crate::host::FollowUp;
use crate::{Config, Language, Session};
use silky_format::game::Game;

/// A game folder with empty scripts, known by the program file `exe`.
fn folder(name: &str, exe: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("silky-left-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(exe), b"").unwrap();
    // No offset tables and one `ret`.
    let empty: &[u8] = &[0; 9];
    let scripts = silky_format::arc::build(&[("start.mes", empty), ("main.mes", empty)]);
    std::fs::write(dir.join("script.arc"), scripts).unwrap();
    // The window and title layouts, with no areas.
    let none: &[u8] = &[0; 4];
    let data = silky_format::arc::build(&[
        ("title.area", none),
        ("title2.area", none),
        ("mes_o.area", none),
    ]);
    std::fs::write(dir.join("data.arc"), data).unwrap();
    dir
}

fn session(dir: &std::path::Path) -> Session {
    let config = Config {
        language: Language::Japanese,
        ..Default::default()
    };
    Session::new(Game::open(dir).unwrap(), config, None, "start.mes").unwrap()
}

#[test]
fn a_pending_effect_step_goes_on_reset_and_load() {
    let dir = folder("then", "apeiria.exe");
    let mut s = session(&dir);
    let state = s.rt.save_state(&s.vm);

    s.rt.play.then = Some(FollowUp::FlushWhite);
    s.rt.reset();
    assert!(s.rt.play.then.is_none(), "after a reset");

    s.rt.play.then = Some(FollowUp::MailChoice);
    s.rt.load_state(&mut s.vm, state).unwrap();
    assert!(s.rt.play.then.is_none(), "after a load");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Plays for an hour, goes away (title or load), then shows a notice.
fn notice_after(leave: fn(&mut Session), name: &str) {
    let dir = folder(name, "kimaten.exe");
    let mut s = session(&dir);
    s.tick(3_600_000).unwrap();
    leave(&mut s);
    s.rt.play.k1_notices.push("abc");
    s.rt.play.k1_notices.show();
    for _ in 0..100 {
        s.tick(100).unwrap();
    }
    assert!(!s.rt.play.k1_notices.busy(), "the strip is stuck");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn notices_move_after_a_return_to_the_title() {
    notice_after(|s| s.to_title().unwrap(), "title");
}

#[test]
fn notices_move_after_a_load() {
    notice_after(
        |s| {
            let state = s.rt.save_state(&s.vm);
            s.restore(state).unwrap();
        },
        "load",
    );
}

#[test]
fn system_data_is_written_on_time_after_a_load() {
    let dir = folder("system", "apeiria.exe");
    let mut s = session(&dir);
    s.tick(3_600_000).unwrap();
    s.rt.system_changed = true;
    s.flush_system();
    let state = s.rt.save_state(&s.vm);
    s.restore(state).unwrap();
    s.rt.system_changed = true;
    s.tick(600_000).unwrap();
    assert!(!s.rt.system_changed, "not written after ten minutes");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_dropped_effect_step_leaves_no_roll_lock() {
    let dir = folder("roll", "apeiria.exe");
    let mut s = session(&dir);
    let state = s.rt.save_state(&s.vm);

    (s.rt.play.roll_locked, s.rt.play.roll_cut) = (true, true);
    s.rt.reset();
    assert!(
        !s.rt.play.roll_locked && !s.rt.play.roll_cut,
        "after a reset"
    );

    (s.rt.play.roll_locked, s.rt.play.roll_cut) = (true, true);
    s.rt.load_state(&mut s.vm, state).unwrap();
    assert!(
        !s.rt.play.roll_locked && !s.rt.play.roll_cut,
        "after a load"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_gauge_goes_on_from_where_it_was_saved() {
    use crate::games::apeiria::panels::{Battle, Slide};
    let dir = folder("gauge", "apeiria.exe");
    let mut s = session(&dir);
    let mut battle = Battle {
        frame: Some(10),
        ..Battle::default()
    };
    battle.hp_moves[0] = Some(Slide::new(100, 20, 60));
    battle.waits[1] = Some(u64::MAX);
    s.rt.scene.panels.battle = Some(battle);
    let state = s.rt.save_state(&s.vm);
    s.rt.load_state(&mut s.vm, state).unwrap();

    let battle = s.rt.scene.panels.battle.as_mut().unwrap();
    battle.step(3_600_000);
    assert!(battle.hp[0] > 90, "the change jumped to {}", battle.hp[0]);
    assert_eq!(battle.waits[1], None, "a wait is timed on an old clock");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_reset_and_a_load_start_the_play_state_afresh() {
    let dir = folder("afresh", "kimaten.exe");
    let mut s = session(&dir);
    let state = s.rt.save_state(&s.vm);
    let dirty = |s: &mut Session| {
        s.rt.play.k1_notices.push("abc");
        s.rt.play.k1_notices.show();
        s.rt.play.voice = Some("a.ogg".into());
        s.rt.play.vo_cancel = true;
        s.rt.play.auto_save = true;
    };
    let check = |s: &Session, after: &str| {
        let p = &s.rt.play;
        assert!(!p.k1_notices.visible(), "a notice stays after a {after}");
        assert!(p.voice.is_none() && !p.vo_cancel && !p.auto_save, "{after}");
    };

    dirty(&mut s);
    s.rt.reset();
    check(&s, "reset");

    dirty(&mut s);
    s.play.script_quit = true;
    s.restore(state.clone()).unwrap();
    check(&s, "load");
    assert!(!s.play.script_quit);

    dirty(&mut s);
    s.play.script_quit = true;
    s.to_title().unwrap();
    check(&s, "return to the title");
    assert!(!s.play.script_quit);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A save from before the fields that have a default was made loads.
#[test]
fn a_save_without_the_later_fields_loads() {
    let dir = folder("older", "apeiria.exe");
    let mut s = session(&dir);
    let mut old = serde_json::to_value(s.rt.save_state(&s.vm)).unwrap();
    for field in ["town", "at_panel", "reasoning", "cg"] {
        old.as_object_mut().unwrap().remove(field);
    }
    s.restore(serde_json::from_value(old).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_cg_picture_on_screen_comes_back_with_a_load() {
    let dir = folder("cg", "apeiria.exe");
    let mut s = session(&dir);
    let tables = &crate::games::apeiria::omake::APEIRIA;
    let row = tables.cg_images.iter().find(|r| r.len() == 2).unwrap();
    s.rt.play.cg_track.set_background(row[0]);
    s.rt.play.cg_track.set_layer(0, row[1]);
    let state = s.rt.save_state(&s.vm);
    let json = serde_json::to_string(&state).unwrap();

    s.rt.play.cg_track.set_background("bg_elsewhere.akb");
    s.rt.load_state(&mut s.vm, serde_json::from_str(&json).unwrap())
        .unwrap();
    s.rt.play.cg_track.shown(&mut s.vm);
    let any = crate::games::apeiria::omake::CG_ANY;
    assert_eq!(s.vm.var_b(any), 1, "the picture is not marked as seen");
    let _ = std::fs::remove_dir_all(&dir);
}
