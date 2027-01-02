//! How the session draws this game's system screens, and the notebook
//! button. The rest is in the family's
//! ([`crate::games::apeiria::system`]).

use crate::games::apeiria::system::Screen as FamilyScreen;
use crate::games::GameScreen;
use std::sync::Arc;

use silky_format::akb::Image;

use super::{backlog, config, draw_frame, draw_help, help, page_sheets, saveload, sound};
use super::{Here, Slide, Strip, BASE, BUTTONS};
use crate::canvas::Canvas;
use crate::games::apeiria::system::config::{self as family_config, Modes};
use crate::games::apeiria::system::session::view;
use crate::games::apeiria::system::{
    menu_ids, saveload as family_save, AnimKind, LogScreen, MenuScreen, Page, PASSES, PASS_MS,
};
use crate::screens::Screen;
use crate::session::{Session, State};
use crate::ui::{Button, Ui};
use crate::Result;

fn image(canvas: &Canvas) -> Arc<Image> {
    let c = canvas.rasterize();
    Arc::new(Image {
        width: c.width,
        height: c.height,
        rgba: c.rgba,
    })
}

impl Session {
    /// The frame of a page or of the backlog.
    pub(crate) fn strip_frame(&mut self) -> Result<Canvas> {
        // Under a dialog the control that opened it stays pressed.
        let mut ui = self.ui.clone();
        if self.play.dialog.is_some() {
            ui.hover = self.play.strip_held.map(Button::Screen);
            ui.pressed = ui.hover;
        }
        match self.play.screen.take() {
            Some(Screen::Game(GameScreen::Family(FamilyScreen::Menu(m)))) => {
                let canvas = self.strip_page(&m, &ui);
                self.play.screen = Some(Screen::Game(GameScreen::Family(FamilyScreen::Menu(m))));
                canvas
            }
            Some(Screen::Game(GameScreen::Family(FamilyScreen::Log(l)))) => {
                let canvas = self.strip_log(&l, &ui);
                self.play.screen = Some(Screen::Game(GameScreen::Family(FamilyScreen::Log(l))));
                canvas
            }
            other => {
                self.play.screen = other;
                Ok(self.renderer.canvas())
            }
        }
    }

    fn strip_page(&mut self, m: &MenuScreen, ui: &Ui) -> Result<Canvas> {
        let clock = self.ui.clock;
        // How far the frame is in, and the page's opacity over the base
        // picture or, as it opens and closes, over the game.
        let (mut slide, mut content, mut over_game) = (Slide::IN, 1.0, false);
        if let Some(a) = m.anim {
            let p = a.passes(clock) as f32 / PASSES as f32;
            let all = |t| Slide {
                top: t,
                bottom: t,
                buttons: t,
            };
            match a.kind {
                AnimKind::Open => (slide, content, over_game) = (all(p), p, true),
                AnimKind::Close => (slide, content, over_game) = (all(1.0 - p), 1.0 - p, true),
                AnimKind::Switch { to } => {
                    content = if m.page == to { p - 1.0 } else { 1.0 - p };
                    // Between save and load only the page changes.
                    if m.frame_moves {
                        slide = Slide {
                            bottom: 1.0,
                            ..all(content)
                        };
                    }
                }
            }
        }
        let gate = self.family_gate(m.from_title);
        let scene = match m.page {
            Page::Config => Some(image(&self.renderer.render_scene(
                &self.rt.scene,
                &mut self.rt.assets,
                false,
            )?)),
            _ => None,
        };
        let under = match over_game {
            true => Some(self.game_frame()?),
            false => None,
        };
        let mut canvas = self.renderer.canvas();
        let Some(sys) = &self.ap_system else {
            return Ok(canvas);
        };
        let text = self.renderer.text();
        let assets = &mut self.rt.assets;
        let st = &self.rt.system.settings;
        let base = assets.image(BASE)?;
        let buttons = assets.image(BUTTONS)?;
        let (cover, sheet) = page_sheets(m.page);
        let (cover, sheet) = (assets.image(cover)?, assets.image(sheet)?);
        let areas = sys.areas(m.page, true);
        canvas.draw(&base, 0, 0, false);
        let empty = canvas.clone();
        let list = saveload::Draw {
            areas,
            ui,
            view: view(m),
            records: &m.records,
            button_y: super::button_y(slide),
            look: &saveload::LOOK,
            enabled: family_save::enabled,
        };
        match (m.page, &scene) {
            (Page::Config, Some(scene)) => {
                let draw = config::Draw {
                    areas,
                    ui,
                    st,
                    modes: Modes {
                        skip: self.ui.skip,
                        auto: self.ui.auto,
                    },
                    ms: clock.saturating_sub(m.opened),
                    scene,
                };
                config::draw(&mut canvas, &draw, &cover, &sheet);
            }
            (Page::Save | Page::Load, _) => {
                saveload::draw(&mut canvas, &list, &base, &cover, &sheet, text);
            }
            _ => {
                let draw = sound::Draw { areas, ui, st };
                sound::draw(&mut canvas, &draw, &cover, &sheet);
            }
        }
        if content < 1.0 {
            let under = under.as_ref().unwrap_or(&empty);
            canvas = Canvas::blend(under, &canvas, content.clamp(0.0, 1.0), None);
        }
        let here = Here::Page(m.page);
        let strip = Strip {
            areas,
            ui,
            gate,
            here,
            slide,
        };
        draw_frame(&mut canvas, &strip, &buttons, &sheet);
        if !m.page.settings() {
            saveload::draw_buttons(&mut canvas, &list, &sheet);
        }
        if let (Some(tr), None) = (text, m.anim) {
            let idle = || {
                m.delete_mode
                    .then(|| family_save::DELETE_PROMPT.to_string())
            };
            let line = match ui.hover {
                Some(Button::Screen(id)) if id >= menu_ids::CONFIG => {
                    help(id, here).map(str::to_string)
                }
                Some(Button::Screen(id)) => match m.page {
                    Page::Config => family_config::help(id).map(str::to_string),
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
        Ok(canvas)
    }

    /// The notebook button: the notebook opens over the message or a deduction
    /// screen, which is there again when it closes.
    pub(crate) fn family_notebook(&mut self) {
        if self.family_kimaten() {
            return self.k1_family_notebook();
        }
        if !(self.state == State::Text || self.bs_deduction_up())
            || !self.family_gate(false).notebook
        {
            return;
        }
        if self.play.screen.is_some() {
            self.family_leave_page();
            self.finish_close();
        }
        self.ui.auto = false;
        self.ui.skip = false;
        self.rt.notebook_by_hand(&self.vm);
        self.play.notebook_by_hand = true;
        self.state = State::Choice;
        self.base = None;
        self.frame = None;
    }

    fn strip_log(&mut self, l: &LogScreen, ui: &Ui) -> Result<Canvas> {
        let mut canvas = self
            .renderer
            .render_scene(&self.rt.scene, &mut self.rt.assets, false)?;
        // The window put away leaves the picture alone.
        if l.hidden {
            return Ok(canvas);
        }
        let p = (self.ui.clock.saturating_sub(l.opened) / PASS_MS).min(PASSES);
        let t = p as f32 / PASSES as f32;
        let under = if t < 1.0 {
            Some(self.game_frame()?)
        } else {
            None
        };
        let gate = self.family_gate(false);
        let voice_playing = self.rt.voice_playing();
        let Some(sys) = &self.ap_system else {
            return Ok(canvas);
        };
        let text = self.renderer.text();
        let assets = &mut self.rt.assets;
        let st = &self.rt.system.settings;
        let buttons = assets.image(BUTTONS)?;
        let areas = match l.window {
            true => &sys.window_log,
            false => &sys.backlog,
        };
        let draw = backlog::Draw {
            look: &backlog::LOOK,
            areas,
            ui,
            screen: l,
            log: &self.log,
            voice_playing,
            voice_loop: st.log_voice_loop,
            voice_auto: st.log_voice_auto,
        };
        if l.window {
            let sheet = assets.image("log_message_p.akb")?;
            let window = (st.window_color, st.window_opacity);
            backlog::draw_window(&mut canvas, &draw, &sheet, window, text);
        } else {
            let cover = assets.image("log_cover.akb")?;
            let sheet = assets.image("log_p.akb")?;
            canvas.draw(&assets.image(BASE)?, 0, 0, false);
            backlog::draw_full(&mut canvas, &draw, &cover, &sheet, text);
        }
        if let Some(under) = &under {
            canvas = Canvas::blend(under, &canvas, t, None);
        }
        let strip = Strip {
            areas,
            ui,
            gate,
            here: Here::Log,
            slide: Slide {
                top: t,
                bottom: t,
                buttons: t,
            },
        };
        draw_frame(&mut canvas, &strip, &buttons, &buttons);
        if let (Some(tr), Some(Button::Screen(id)), None) = (text, ui.hover, &under) {
            let line = match id >= menu_ids::CONFIG {
                true => help(id, Here::Log),
                false => backlog::help(l.window, id),
            };
            if let Some(line) = line {
                draw_help(tr, &mut canvas, line);
            }
        }
        Ok(canvas)
    }

    /// Syncs the message window vertical shift from `/Config/MesWnd/Pos`.
    pub(crate) fn bs_window_sync(&mut self) {
        if !self.rt.assets.game().title.is_butterfly() {
            return;
        }
        let top = super::super::window::TOP;
        let highest = super::super::window::HIGHEST_TOP;
        let shift = self
            .rt
            .system
            .settings
            .window_top
            .map_or(0, |t| t.clamp(highest, top) - top);
        if self.ui.window.shift != shift || self.renderer.kanoseka_shift != shift {
            self.ui.window.shift = shift;
            self.renderer.kanoseka_shift = shift;
            self.base = None;
            self.frame = None;
        }
    }

    /// Starts dragging the message window when `/Config/MesWnd/IsMove` is 0
    /// (`!fixed_window`).
    pub(crate) fn bs_drag_start(&mut self, x: i32, y: i32) {
        if !self.rt.assets.game().title.is_butterfly()
            || self.rt.system.settings.fixed_window
            || self.ui.window_hidden
            || self.play.screen.is_some()
            || self.play.dialog.is_some()
            || self.state != State::Text
        {
            return;
        }
        if super::super::window::on_window(&self.ui, x, y)
            && !matches!(self.hit(x, y), Some(Button::Bar(_)))
        {
            self.ui.window.drag = Some((y, self.ui.window.shift, false));
        }
    }

    /// Moves the message window while held; returns whether it is dragging.
    pub(crate) fn bs_drag(&mut self, y: i32) -> bool {
        if !self.rt.assets.game().title.is_butterfly() {
            return false;
        }
        let Some((press_y, from, moved)) = self.ui.window.drag else {
            return false;
        };
        let shift = super::super::window::dragged(press_y, from, y);
        if shift != self.ui.window.shift {
            self.ui.window.drag = Some((press_y, from, true));
            self.rt.system.settings.window_top = Some(super::super::window::TOP + shift);
            self.bs_window_sync();
            return true;
        }
        moved
    }

    /// Finishes dragging the message window and persists its position if moved.
    pub(crate) fn bs_drag_end(&mut self) -> bool {
        if !self.rt.assets.game().title.is_butterfly() {
            return false;
        }
        let Some((_, _, moved)) = self.ui.window.drag.take() else {
            return false;
        };
        if moved {
            self.rt.system_changed = true;
            self.flush_system();
        }
        moved
    }

    /// Whether a ButterflySeeker deduction screen (search select, fill-in-the-blank,
    /// or case allocation) is currently open.
    pub(crate) fn bs_deduction_up(&self) -> bool {
        self.rt.search_select_up() || self.rt.fill_blank_up() || self.rt.case_allocation_up()
    }

    /// Whether save/load are locked by the replay or system lock flags (`h[69]`, `h[71]`).
    pub(crate) fn bs_replay_locked(&self) -> bool {
        self.vm.var_h(69).int() != 0 || self.vm.var_h(71).int() != 0
    }

    /// Syncs the six system buttons' enabled flags on whichever ButterflySeeker
    /// deduction screen is up (0 config, 1 sound, 2 backlog, 3 save, 4 load,
    /// 5 notebook).
    pub(crate) fn bs_sync_deduction_system(&mut self) {
        if !self.bs_deduction_up() {
            return;
        }
        let locked = self.bs_replay_locked();
        let enabled = [
            true,
            true,
            !self.log.is_empty(),
            !locked && self.saves.is_some(),
            !locked && self.ui.has_saves,
            self.vm.var_b(800) != 0,
        ];
        if let Some(s) = &mut self.rt.scene.search_select {
            if s.system_enabled != enabled {
                s.system_enabled = enabled;
                s.notebook_on = enabled[5];
                self.base = None;
                self.frame = None;
            }
        }
        if let Some(s) = &mut self.rt.scene.fill_blank {
            if s.system_enabled != enabled {
                s.system_enabled = enabled;
                self.base = None;
                self.frame = None;
            }
        }
        if let Some(s) = &mut self.rt.scene.case_allocation {
            if s.system_enabled != enabled {
                s.system_enabled = enabled;
                self.base = None;
                self.frame = None;
            }
        }
    }

    /// Opens the system screen for button `index` (0..=5) on a deduction screen.
    pub(crate) fn bs_open_deduction_system(&mut self, index: usize) {
        match index {
            0 => self.family_open(Page::Config),
            1 => self.family_open(Page::Sound),
            2 => self.family_backlog(false),
            3 => self.family_open(Page::Save),
            4 => self.family_open(Page::Load),
            5 => self.family_notebook(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::butterflyseeker::search::SearchSelect;
    use crate::screens::LogEntry;
    use crate::{Config, Language};

    /// A session on a search select screen, over a game folder with an
    /// empty script and one message in the log.
    fn on_search_select(name: &str) -> (Session, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("silky-bs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ButterflySeeker.exe"), b"").unwrap();
        // No offset tables and one `ret`.
        let empty: &[u8] = &[0; 9];
        let scripts = silky_format::arc::build(&[("start.mes", empty)]);
        std::fs::write(dir.join("script.arc"), scripts).unwrap();
        // The window and title layouts, with no areas.
        let none: &[u8] = &[0; 4];
        let data = silky_format::arc::build(&[
            ("title.area", none),
            ("title2.area", none),
            ("mes_o.area", none),
        ]);
        std::fs::write(dir.join("data.arc"), data).unwrap();
        let game = silky_format::game::Game::open(&dir).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        s.log.push(LogEntry {
            speaker: None,
            speaker_name: None,
            speaker_hero: false,
            text: Default::default(),
            voice: None,
            state: s.rt.save_state(&s.vm),
            marked: false,
        });
        let mut select = SearchSelect::default();
        select.shown = true;
        s.rt.scene.search_select = Some(select);
        s.state = State::Choice;
        (s, dir)
    }

    #[test]
    fn backlog_opens_over_a_deduction_screen() {
        let (mut s, dir) = on_search_select("log");
        s.family_backlog(false);
        assert!(s.play.screen.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bubbles_keep_pulsing_after_the_fade_in() {
        let (mut s, dir) = on_search_select("pulse");
        s.tick(1000).unwrap();
        let before = s.rt.scene.search_select.clone();
        s.tick(160).unwrap();
        assert_ne!(s.rt.scene.search_select, before);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
