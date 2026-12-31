//! リルカは幾重に夜を彩る: the session's parts that only this game uses.

use crate::menus::ExtrasScreen;
use crate::screens::{Action, Screen};
use crate::session::Session;
use crate::Extras;

use crate::Result;

impl Session {
    /// A button of リルカは幾重に夜を彩る's extras.
    pub(crate) fn press_riruka(&mut self, id: i32, y: i32) -> Result<()> {
        use crate::games::riruka::omake::{self, ids::*, View};
        let Some(Screen::Extras(s)) = &mut self.play.screen else {
            return Ok(());
        };
        self.frame = None;
        if let Some(v) = &mut s.r.view {
            if id == BACK {
                // CCGMode sets its page to (result >> 8) / 12 on closing.
                s.page = (v.entry / 12).min(omake::CG_PAGES - 1);
                s.r.view = None;
                self.ui.hover = None;
            } else if id == PREVIOUS {
                v.page = v.page.saturating_sub(1);
                self.ui.hover = None;
            } else if id == NEXT {
                v.page = (v.page + 1).min(omake::view_pages(v.entry) - 1);
                self.ui.hover = None;
            } else if id >= omake::VIEW_CELL {
                v.picture = Some(v.page * 12 + (id - omake::VIEW_CELL) as usize);
                self.ui.hover = None;
            }
            return Ok(());
        }
        match id {
            _ if (MODE..MODE + 3).contains(&id) => {
                let kind = [Extras::Gallery, Extras::Scenes, Extras::Music][(id - MODE) as usize];
                if kind != s.kind {
                    self.rt.stop_music();
                    *s = ExtrasScreen::new(kind);
                    if !self.rt.music_playing() {
                        let _ = self.rt.play_music("M01.wav");
                    }
                }
            }
            BACK => return self.leave_extras(-1),
            UNLOCK => {
                let kind = s.kind;
                return self.ask(Action::Unlock(kind));
            }
            _ if s.kind == Extras::Music => match id {
                PREVIOUS => s.scroll = s.scroll.saturating_sub(1),
                NEXT => s.scroll = (s.scroll + 1).min(omake::MAX_SCROLL),
                SCROLL => s.scroll = omake::scroll_at(y),
                VOLUME => s.r.dragging_volume = true,
                _ if (0..8).contains(&id) => {
                    let Some(t) = omake::item(Extras::Music, 0, s.scroll, id as usize) else {
                        return Ok(());
                    };
                    if s.playing == Some(t) {
                        s.playing = None;
                        self.rt.stop_music();
                    } else {
                        s.playing = Some(t);
                        self.rt.play_music(omake::track_file(t))?;
                    }
                }
                _ => {}
            },
            PREVIOUS => s.page = s.page.saturating_sub(1),
            NEXT => {
                let pages = match s.kind {
                    Extras::Gallery => omake::CG_PAGES,
                    _ => omake::SCENE_PAGES,
                };
                s.page = (s.page + 1).min(pages - 1);
            }
            _ if (PAGE..PAGE + omake::CG_PAGES as i32).contains(&id) => {
                let pages = match s.kind {
                    Extras::Gallery => omake::CG_PAGES,
                    _ => omake::SCENE_PAGES,
                };
                let p = (id - PAGE) as usize;
                if p < pages {
                    s.page = p;
                }
            }
            _ if (0..12).contains(&id) => {
                let Some(item) = omake::item(s.kind, s.page, 0, id as usize) else {
                    return Ok(());
                };
                match s.kind {
                    // The engine plays the scene without asking and
                    // remembers the page for coming back.
                    Extras::Scenes => {
                        self.rt.scene.riruka.sc_page = s.page;
                        return self.leave_extras(item as i32);
                    }
                    _ => {
                        // `CCGView` always opens on the entry's grid page.
                        s.r.view = Some(View {
                            entry: item,
                            page: 0,
                            picture: None,
                        });
                        self.ui.hover = None;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::apeiria::REPLAY_VAR;
    use crate::save::Saves;
    use crate::session::State;
    use crate::ui::{title, Button};
    use crate::{Config, Language};

    /// リルカは幾重に夜を彩る: the extras' three modes switch from the
    /// area ids, unlock-all opens the CG and scene questions of
    /// `dialog_p.akb`, and picking a scene answers `Game.5x` with its
    /// number so the script plays it. Needs the game folder in
    /// `SILKY_RIRUKA`.
    #[test]
    fn riruka_extras_modes_unlocks_and_scene_pick() {
        use crate::games::riruka::omake as ro;
        let Ok(folder) = std::env::var("SILKY_RIRUKA") else {
            return;
        };
        let dir = std::env::temp_dir().join("silky-riruka-extras-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let game = silky_format::game::Game::open(&folder).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        s.set_saves(Saves::new(&dir));
        for _ in 0..4000 {
            if s.state == State::Title {
                break;
            }
            s.tick(100).unwrap();
        }
        assert_eq!(s.state, State::Title);

        // Title -> Extras page -> music mode (`Game.28` returns 259 and
        // `omake.mes` calls `Game.52`).
        s.press(Button::Title(title::EXTRAS)).unwrap();
        s.press(Button::Title(title::MUSIC_MODE)).unwrap();
        for _ in 0..500 {
            if s.state == State::Extras {
                break;
            }
            s.tick(50).unwrap();
        }
        assert_eq!(s.state, State::Extras);
        assert!(matches!(&s.play.screen, Some(Screen::Extras(e)) if e.kind == Extras::Music));
        assert!(s.frame().is_ok());

        let click = |s: &mut Session, x: i32, y: i32| {
            s.pointer_move(x, y);
            s.pointer_down(x, y).unwrap();
            s.pointer_up(x, y).unwrap();
        };

        // Switch to the CG mode with its left-hand mode button.
        click(&mut s, 96, 256);
        assert!(matches!(&s.play.screen, Some(Screen::Extras(e)) if e.kind == Extras::Gallery));

        // Unlock all CG: row 9 of the question column, all 576 pictures.
        click(&mut s, 268, 650);
        assert!(s.play.dialog.is_some(), "CG unlock asks for confirmation");
        click(&mut s, 525, 351);
        assert!(s.play.dialog.is_none());
        assert!((0..ro::CG_PICTURES.len()).all(|p| ro::cg_seen(&s.vm.bytes, p)));
        assert_eq!(s.vm.bytes[ro::CG_ANY], 1);
        assert!(s.frame().is_ok());

        // Viewer: grid of the entry's pictures, then one picture, and
        // Esc goes back to the grid before closing the viewer.
        click(&mut s, 331, 147);
        assert!(
            matches!(&s.play.screen, Some(Screen::Extras(e)) if matches!(e.r.view, Some(v) if v.picture.is_none()))
        );
        assert!(s.frame().is_ok());
        let (vx, vy) = (112 + 60, 169 + 50);
        click(&mut s, vx, vy);
        assert!(
            matches!(&s.play.screen, Some(Screen::Extras(e)) if matches!(e.r.view, Some(v) if v.picture == Some(0)))
        );
        s.back().unwrap();
        assert!(
            matches!(&s.play.screen, Some(Screen::Extras(e)) if matches!(e.r.view, Some(v) if v.picture.is_none()))
        );
        s.back().unwrap();
        assert!(matches!(&s.play.screen, Some(Screen::Extras(e)) if e.r.view.is_none()));

        // Multi-page viewer: entry 47 has 15 pictures, on CG page 3 slot 11.
        click(&mut s, 637, 646);
        assert!(
            matches!(&s.play.screen, Some(Screen::Extras(e)) if e.kind == Extras::Gallery && e.page == 3)
        );
        click(&mut s, 1129, 499);
        assert!(
            matches!(&s.play.screen, Some(Screen::Extras(e)) if matches!(e.r.view, Some(v) if v.entry == 47 && v.page == 0 && v.picture.is_none()))
        );
        click(&mut s, 768, 672);
        assert!(
            matches!(&s.play.screen, Some(Screen::Extras(e)) if matches!(e.r.view, Some(v) if v.page == 1))
        );
        // Last cell of viewer page 1 is picture 12 of entry 47.
        // Cell 2 of viewer page 1 is picture 14, the last of entry 47.
        click(&mut s, 837, 296);
        assert!(
            matches!(&s.play.screen, Some(Screen::Extras(e)) if matches!(e.r.view, Some(v) if v.entry == 47 && v.picture == Some(14)))
        );
        // Clicking advances to the next seen picture in a later entry.
        click(&mut s, 640, 300);
        let after = match &s.play.screen {
            Some(Screen::Extras(e)) => e.r.view.as_ref().map(|v| (v.entry, v.picture)),
            _ => None,
        };
        assert!(
            matches!(after, Some((ne, Some(_))) if ne > 47),
            "walked on: {after:?}"
        );
        // Esc returns to the grid of the entry and page we are on now.
        s.back().unwrap();
        assert!(
            matches!(&s.play.screen, Some(Screen::Extras(e)) if matches!(e.r.view, Some(v) if v.picture.is_none()))
        );
        let closed_entry = match &s.play.screen {
            Some(Screen::Extras(e)) => e.r.view.map(|v| v.entry).unwrap_or(0),
            _ => 0,
        };
        s.back().unwrap();
        assert!(
            matches!(&s.play.screen, Some(Screen::Extras(e)) if e.r.view.is_none() && e.page == closed_entry / 12)
        );

        // Scene mode: hover preview over a seen scene cell.
        click(&mut s, 96, 388);
        assert!(matches!(&s.play.screen, Some(Screen::Extras(e)) if e.kind == Extras::Scenes));
        s.vm.set_var_b(ro::SCENE_FIRST, 1);
        s.pointer_move(331, 147);
        assert_eq!(s.hit(331, 147), Some(Button::Screen(0)));
        s.tick(2000).unwrap();
        let frame_a = s.frame().unwrap().rgba.clone();
        assert!(s.tick(900).unwrap(), "hovering invalidates the frame");
        let frame_b = s.frame().unwrap().rgba.clone();
        assert_ne!(frame_a, frame_b, "crossfade advances with the clock");
        assert!(s.tick(200).unwrap(), "still redrawing during the crossfade");
        s.pointer_move(640, 610);

        // Unlocking all from page 1 opens only that page's scenes and
        // goes back to page 0 (clear the flag set for the hover first).
        s.vm.set_var_b(ro::SCENE_FIRST, 0);
        click(&mut s, 681, 646);
        assert!(matches!(&s.play.screen, Some(Screen::Extras(e)) if e.page == 1));
        // Unlock from page 1 asks with row 10's text.
        click(&mut s, 268, 650);
        assert!(s.play.dialog.is_some());
        click(&mut s, 525, 351);
        assert!(s.play.dialog.is_none());
        assert!(!(0..12).any(|i| ro::scene_seen(&s.vm.bytes, i)));
        assert!((12..ro::SCENES).all(|i| ro::scene_seen(&s.vm.bytes, i)));
        assert_eq!(s.vm.bytes[ro::SCENE_ANY], 1);
        assert!(matches!(&s.play.screen, Some(Screen::Extras(e)) if e.page == 0));

        // Pick scene 12 (page 1's first cell after turning the page).
        click(&mut s, 681, 646);
        assert!(matches!(&s.play.screen, Some(Screen::Extras(e)) if e.page == 1));
        click(&mut s, 331, 147);
        assert_ne!(s.state, State::Extras);
        assert_eq!(s.vm.var_g(19).int(), 1);
        assert_eq!(s.vm.var_g(18).int(), 12);
        assert_eq!(s.rt.scene.riruka.sc_page, 1);
        for _ in 0..100 {
            s.tick(100).unwrap();
        }
        assert!(s.frame().is_ok());

        // Right-click during a scene replay asks to return to scene select;
        // confirming restarts `omake.mes` on the remembered scene page.
        for _ in 0..40 {
            if s.state == State::Text {
                break;
            }
            let _ = s.tick(200);
        }
        assert_eq!(s.state, State::Text, "replay reached text wait");
        assert_eq!(s.vm.var_h(REPLAY_VAR).int(), 1);
        s.secondary_click().unwrap();
        assert!(matches!(
            s.play.dialog.as_ref().map(|d| &d.action),
            Some(Action::ReplayReturn)
        ));
        click(&mut s, 525, 351);
        for _ in 0..40 {
            if s.play.screen.is_some() {
                break;
            }
            let _ = s.tick(200);
        }
        assert!(
            matches!(
                s.play.screen.as_ref(),
                Some(Screen::Extras(e)) if e.kind == Extras::Scenes && e.page == 1
            ),
            "after replay exit: state={:?}, screen={:?}, g19={}, h69={}, sc_page={}",
            s.state,
            s.play.screen.is_some(),
            s.vm.var_g(19).int(),
            s.vm.var_h(REPLAY_VAR).int(),
            s.rt.scene.riruka.sc_page
        );

        // Game.42's white flash and Game.210.0's band are dispatched.
        s.rt.play.pause = None;
        s.rt.scene.riruka.white = 0;
        let handled = s.rt.riruka_game(
            &mut s.vm,
            &crate::games::Call {
                command: 42,
                sub: 0,
                args: Vec::new(),
            },
        );
        assert!(handled.is_some());
        assert!(s.rt.scene.riruka.white > 0);
        s.rt.scene.riruka.white = 0;

        s.rt.play.pause = None;
        let args = vec![
            silky_vm::Value::Str("bg_07c6.akb".to_string()),
            silky_vm::Value::Int(64),
            silky_vm::Value::Int(400),
            silky_vm::Value::Int(500),
            silky_vm::Value::Int(815),
        ];
        let handled = s.rt.riruka_game(
            &mut s.vm,
            &crate::games::Call {
                command: 210,
                sub: 0,
                args,
            },
        );
        assert!(matches!(handled, Some(Ok(_))));
        assert!(s.rt.scene.riruka.beam.is_some());
        assert!(s.rt.play.pause.is_some(), "Game.210.0 holds the script");
        s.rt.scene.riruka.advance(5000);
        assert!(s.rt.scene.riruka.beam.is_none());
        s.rt.play.pause = None;
        // AKB+ diff images whose header names a `.bmp` base find the `.akb` one.
        assert!(s.rt.assets.image("ev_c10h_02.akb").is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
