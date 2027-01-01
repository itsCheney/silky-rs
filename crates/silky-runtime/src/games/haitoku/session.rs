//! Session integration for 背徳と欲望の間で's own pauses and screens
//! (Extras and Staff Roll).

use super::omake::{Action, Omake};
use super::staff::Staff;
use super::{Pause, Screen};
use crate::canvas::Canvas;
use crate::games::GameScreen;
use crate::screens::Screen as TopScreen;
use crate::session::Session;
use crate::ui::Button;
use crate::Result;

impl Session {
    fn finish_haitoku_pause(&mut self, value: i32) -> Result<()> {
        if let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) = &self.play.screen
        {
            self.vm.set_g(19, omake.tab as i32);
        }
        self.play.screen = None;
        self.ui.hover = None;
        self.frame = None;
        self.rt.answer_extras(&mut self.vm, value);
        self.advance()
    }

    pub(crate) fn open_haitoku_pause(&mut self, pause: Pause) {
        match pause {
            Pause::Omake(mode) => {
                let vm = &self.vm;
                if let Ok(omake) = Omake::open(&self.rt.assets, mode, |i| vm.var_b(i)) {
                    self.play.screen =
                        Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake))));
                    self.frame = None;
                } else {
                    let _ = self.finish_haitoku_pause(-1);
                }
            }
            Pause::Staff => {
                let staff = Staff::open(self.ui.clock);
                self.play.screen = Some(TopScreen::Game(GameScreen::Haitoku(Screen::Staff(staff))));
                self.frame = None;
            }
        }
    }

    pub(crate) fn haitoku_screen_back(&mut self) -> Result<()> {
        let action = {
            let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &mut self.play.screen else {
                return Ok(());
            };
            match screen {
                Screen::Omake(omake) => omake.back(),
                Screen::Staff(_) => Action::Return(1),
            }
        };
        match action {
            Action::Stay => {
                self.frame = None;
            }
            Action::Return(v) => self.finish_haitoku_pause(v)?,
            Action::PlayMusic(_) | Action::StopMusic => {}
        }
        Ok(())
    }

    pub(crate) fn haitoku_screen_wheel(&mut self, up: bool) -> bool {
        let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) =
            &mut self.play.screen
        else {
            return false;
        };
        let changed = omake.wheel(up);
        if changed {
            self.frame = None;
        }
        changed
    }

    pub(crate) fn haitoku_screen_press(&mut self, id: i32) -> Result<()> {
        let action = {
            let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &mut self.play.screen else {
                return Ok(());
            };
            match screen {
                Screen::Omake(omake) => omake.press(&self.rt.assets, id),
                Screen::Staff(_) => Action::Stay,
            }
        };
        match action {
            Action::Stay => {
                self.frame = None;
            }
            Action::PlayMusic(file) => {
                let _ = self.rt.play_music_once(&file);
                self.frame = None;
            }
            Action::StopMusic => {
                self.rt.stop_music();
                self.frame = None;
            }
            Action::Return(v) => self.finish_haitoku_pause(v)?,
        }
        Ok(())
    }

    pub(crate) fn haitoku_screen_hit(&self, x: i32, y: i32) -> Option<Button> {
        let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &self.play.screen else {
            return None;
        };
        match screen {
            Screen::Omake(omake) => omake.hit(x, y),
            Screen::Staff(_) => None,
        }
    }

    pub(crate) fn haitoku_screen_tick(&mut self) -> Result<()> {
        let done = match &mut self.play.screen {
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Staff(staff)))) => {
                self.frame = None;
                staff.tick(self.ui.clock)
            }
            _ => false,
        };
        if done {
            self.finish_haitoku_pause(0)?;
        }
        Ok(())
    }

    pub(crate) fn haitoku_screen_frame(&mut self) -> Result<Canvas> {
        let mut canvas = self.renderer.canvas();
        if let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &self.play.screen {
            match screen {
                Screen::Omake(omake) => omake.draw(&mut canvas, &mut self.rt.assets)?,
                Screen::Staff(staff) => staff.draw(&mut canvas, &mut self.rt.assets)?,
            }
        }
        Ok(canvas)
    }
}
