//! How the session draws this game's system screens. What the controls do is
//! in the family's ([`crate::games::apeiria::system`]).

use super::{backlog, config, draw_bar, draw_help, help, page_sheets, saveload, sound};
use super::{BarArt, BASE, SAVE_BAR, TOP_BAR};
use crate::canvas::Canvas;
use crate::games::apeiria::system::config::Modes;
use crate::games::apeiria::system::menu::{page_id, Gate};
use crate::games::apeiria::system::saveload as family_save;
use crate::games::apeiria::system::session::view;
use crate::games::apeiria::system::{
    menu_ids, AnimKind, LogScreen, MenuScreen, Page, Screen as FamilyScreen, PASSES, PASS_MS,
};
use crate::games::GameScreen;
use crate::screens::Screen;
use crate::session::{Session, State};
use crate::ui::{Button, Ui};
use crate::Result;
use silky_format::akb::Image;
use std::sync::Arc;

/// The backlog's frame, over the base picture.
const LOG_COVER: &str = "log_cover.akb";
const LOG_SHEET: &str = "log_p.akb";

impl Session {
    /// What greys the row of buttons.
    pub(crate) fn k1_gate(&self, from_title: bool) -> Gate {
        // A scene replay takes saving and loading away.
        let scene = self.ui.k1_replay || self.ui.k1_locked;
        Gate {
            can_save: !scene && self.can_save_here() && self.saves.is_some(),
            has_saves: !scene && self.ui.has_saves,
            has_log: !self.log.is_empty() && (self.state == State::Text || self.ui.k1.is_some()),
            from_title,
            notebook: self
                .vm
                .var_b(crate::games::kimaten1::commands::NOTEBOOK_UNLOCKED)
                != 0,
        }
    }

    /// The notebook button: the screen goes and the notebook opens.
    pub(crate) fn k1_family_notebook(&mut self) {
        if !self.k1_gate(false).notebook {
            return;
        }
        if self.play.screen.is_some() {
            self.family_leave_page();
            self.finish_close();
        }
        self.ui.auto = false;
        self.ui.skip = false;
        self.open_k1_notebook();
    }

    /// The frame of a page or of the backlog.
    pub(crate) fn k1_family_frame(&mut self) -> Result<Canvas> {
        // Under a dialog the control that opened it stays pressed, with its
        // help line.
        let mut ui = self.ui.clone();
        if let Some(dialog) = &self.play.dialog {
            ui.hover = dialog.opener;
            ui.pressed = dialog.opener;
        }
        match self.play.screen.take() {
            Some(Screen::Game(GameScreen::Family(FamilyScreen::Menu(m)))) => {
                let canvas = self.k1_page(&m, &ui);
                self.play.screen = Some(Screen::Game(GameScreen::Family(FamilyScreen::Menu(m))));
                canvas
            }
            Some(Screen::Game(GameScreen::Family(FamilyScreen::Log(l)))) => {
                let canvas = self.k1_log(&l, &ui);
                self.play.screen = Some(Screen::Game(GameScreen::Family(FamilyScreen::Log(l))));
                canvas
            }
            other => {
                self.play.screen = other;
                Ok(self.renderer.canvas())
            }
        }
    }

    fn k1_page(&mut self, m: &MenuScreen, ui: &Ui) -> Result<Canvas> {
        let clock = self.ui.clock;
        // The page's opacity over the base picture or, as it opens and
        // closes, that of the whole screen over the game.
        let (mut content, mut fade) = (1.0, None);
        if let Some(a) = m.anim {
            let p = a.passes(clock) as f32 / PASSES as f32;
            match a.kind {
                AnimKind::Open => fade = Some(p),
                AnimKind::Close => fade = Some(1.0 - p),
                AnimKind::Switch { to } => content = if m.page == to { p - 1.0 } else { 1.0 - p },
            }
        }
        let gate = self.k1_gate(m.from_title);
        // The message window's sample is a hole in the page: what is behind
        // the screen shows in it.
        let hole = (m.page == Page::Config).then_some(config::SAMPLE_BOX);
        let game = match fade.is_some() || hole.is_some() {
            true => Some(self.game_frame()?),
            false => None,
        };
        let under = game.as_ref().filter(|_| fade.is_some());
        let mut canvas = match (&game, hole) {
            (Some(game), Some(_)) => game.clone(),
            _ => self.renderer.canvas(),
        };
        let Some(sys) = &self.ap_system else {
            return Ok(canvas);
        };
        let text = self.renderer.text();
        let assets = &mut self.rt.assets;
        let st = &self.rt.system.settings;
        let (background, sheet) = page_sheets(m.page);
        let (background, sheet) = (assets.image(background)?, assets.image(sheet)?);
        let areas = sys.areas(m.page, true);
        draw_around(&mut canvas, &assets.image(BASE)?, hole);
        let mut full = canvas.clone();
        draw_around(&mut full, &background, hole);
        match m.page {
            Page::Config => {
                let draw = config::Draw {
                    areas,
                    ui,
                    st,
                    modes: Modes {
                        skip: self.ui.skip,
                        auto: self.ui.auto,
                    },
                    ms: clock.saturating_sub(m.opened),
                };
                config::draw(&mut full, &draw, &sheet);
            }
            Page::Sound => sound::draw(&mut full, &sound::Draw { areas, ui, st }, &sheet),
            Page::Save | Page::Load => {
                let draw = saveload::Draw {
                    areas,
                    ui,
                    view: view(m),
                    records: &m.records,
                };
                saveload::draw(&mut full, &draw, &sheet, text);
            }
            Page::Log => {}
        }
        canvas = match content < 1.0 {
            true => Canvas::blend(&canvas, &full, content.clamp(0.0, 1.0), None),
            false => full,
        };
        let art: BarArt = match m.page.settings() {
            true => TOP_BAR,
            false => SAVE_BAR,
        };
        draw_bar(&mut canvas, &sheet, art, areas, ui, gate, page_id(m.page));
        if let (Some(tr), None) = (text, m.anim) {
            let idle = || {
                m.delete_mode
                    .then(|| family_save::DELETE_PROMPT.to_string())
            };
            let line = match ui.hover {
                Some(Button::Screen(id)) if id >= menu_ids::CONFIG => {
                    help(id, m.page).map(str::to_string)
                }
                Some(Button::Screen(id)) => match m.page {
                    Page::Config => config::help(id).map(str::to_string),
                    Page::Sound => sound::help(sys.tables, id),
                    Page::Save | Page::Load => family_save::help(view(m), id).or_else(idle),
                    Page::Log => None,
                },
                _ => idle(),
            };
            if let Some(line) = line {
                draw_help(tr, &mut canvas, &line);
            }
        }
        if let (Some(t), Some(under)) = (fade, under) {
            canvas = Canvas::blend(under, &canvas, t, None);
        }
        Ok(canvas)
    }

    fn k1_log(&mut self, l: &LogScreen, ui: &Ui) -> Result<Canvas> {
        let p = self.ui.clock.saturating_sub(l.opened) / PASS_MS;
        let under = match p < PASSES {
            true => Some(self.game_frame()?),
            false => None,
        };
        let gate = self.k1_gate(false);
        let voice_playing = self.rt.voice_playing();
        let shown = LogScreen {
            playing: self.family_log_playing(l),
            ..*l
        };
        let mut canvas = self.renderer.canvas();
        let Some(sys) = &self.ap_system else {
            return Ok(canvas);
        };
        let text = self.renderer.text();
        let assets = &mut self.rt.assets;
        canvas.draw(&assets.image(BASE)?, 0, 0, false);
        canvas.draw(&assets.image(LOG_COVER)?, 0, 0, false);
        let sheet = assets.image(LOG_SHEET)?;
        let draw = backlog::Draw {
            areas: &sys.backlog,
            ui,
            screen: &shown,
            log: &self.log,
            marked_playing: self.play.playing_marked,
            voice_playing,
        };
        backlog::draw(&mut canvas, &draw, &sheet, text);
        draw_bar(
            &mut canvas,
            &sheet,
            TOP_BAR,
            &sys.backlog,
            ui,
            gate,
            menu_ids::LOG,
        );
        if let (Some(tr), Some(Button::Screen(id))) = (text, ui.hover) {
            let line = match id >= menu_ids::CONFIG {
                true => help(id, Page::Log),
                false => backlog::help(id),
            };
            if let Some(line) = line {
                draw_help(tr, &mut canvas, line);
            }
        }
        if let Some(under) = under {
            canvas = Canvas::blend(&under, &canvas, p as f32 / PASSES as f32, None);
        }
        Ok(canvas)
    }
}

/// Draws a page's picture, leaving out `hole` (left, top, width, height).
fn draw_around(canvas: &mut Canvas, image: &Arc<Image>, hole: Option<(i32, i32, u32, u32)>) {
    let Some((x, y, w, h)) = hole else {
        canvas.draw(image, 0, 0, false);
        return;
    };
    let (left, top) = (x as u32, y as u32);
    let (right, bottom) = (left + w, top + h);
    for part in [
        (0, 0, image.width, top),
        (0, top, left, h),
        (right, top, image.width.saturating_sub(right), h),
        (0, bottom, image.width, image.height.saturating_sub(bottom)),
    ] {
        canvas.draw_part(image, part, part.0 as i32, part.1 as i32, false, 255);
    }
}
