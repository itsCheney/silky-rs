//! How the session runs the save and load pages and this game's rules for
//! quick, auto and last saves.

use silky_format::area::Area;
use silky_format::game::Title as Game;

use super::{fade, Anim, SaveLoad, LOOK, PASSES, PASS_MS};
use crate::canvas::Canvas;
use crate::games::apeiria::keys::Arrow;
use crate::games::apeiria::system::saveload::{
    self as family, ids, slot_name, Records, DELETE_PROMPT, MANUAL,
};
use crate::games::butterflyseeker::system::saveload;
use crate::games::shinsounoise::config::{self, ids as strip, Page};
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use crate::save::{self, Kind};
use crate::screens::{area_file, dialog_ids, Action, Mode, Screen};
use crate::session::{Session, State};
use crate::ui::{bar, Button};
use crate::Result;

/// The interface sounds, with the configuration values that replace them.
const OK: (&str, &str) = ("/Config/Sound/OK", "ses_001.ogg");
const CANCEL: (&str, &str) = ("/Config/Sound/Cancel", "ses_002.ogg");
/// The effect channel the interface sounds play on.
const UI_CHANNEL: i32 = 4;
const QUICK_SAVE: &str = "ses_003.ogg";
const QUICK_LOAD: &str = "ses_004.ogg";

impl Session {
    pub(crate) fn is_shinsou(&self) -> bool {
        self.rt.assets.game().title == Game::ShinsouNoise
    }

    fn shinsou_sound(&mut self, file: &str) {
        // A game folder without its sounds stays silent.
        let _ = self.rt.play_effect(UI_CHANNEL, file);
    }

    fn shinsou_replaceable(&mut self, (path, file): (&str, &str)) {
        if !self.is_shinsou() {
            return;
        }
        let file = match self.rt.xml_text.get(path) {
            Some(f) => f.clone(),
            None => file.to_string(),
        };
        self.shinsou_sound(&file);
    }

    /// A button was pressed.
    pub(crate) fn shinsou_ok(&mut self) {
        self.shinsou_replaceable(OK);
    }

    /// Something was cancelled or closed.
    pub(crate) fn shinsou_cancel_sound(&mut self) {
        self.shinsou_replaceable(CANCEL);
    }

    /// A press on the message window's bar. The close cross cancels; quick
    /// save and quick load sound where they are carried out.
    pub(crate) fn shinsou_press_sound(&mut self, b: Button) {
        match b {
            Button::Bar(bar::QUICK_SAVE | bar::QUICK_LOAD) => {}
            Button::Bar(bar::HIDE) => self.shinsou_cancel_sound(),
            Button::Bar(_) => self.shinsou_ok(),
            _ => {}
        }
    }

    pub(crate) fn shinsou_bar_sound(&mut self, button: i32) {
        if !self.is_shinsou() {
            return;
        }
        match button {
            bar::QUICK_SAVE => self.shinsou_sound(QUICK_SAVE),
            _ if self.ui.has_quick => self.shinsou_sound(QUICK_LOAD),
            _ => self.shinsou_cancel_sound(),
        }
    }

    /// The slot the title's quick load takes: the last one the player saved
    /// to, quick saves included. A folder without the record (older saves)
    /// has its newest such save.
    fn shinsou_last_slot(&self) -> Option<String> {
        let saves = self.saves.as_ref()?;
        let list = saves.list();
        match &self.rt.system.latest_save {
            Some(slot) => list.contains(slot).then(|| slot.clone()),
            None => list
                .into_iter()
                .find(|s| !matches!(Kind::of(s), Some((Kind::Auto, _)))),
        }
    }

    /// Reads which saves the title and the bar can load.
    pub(crate) fn shinsou_sync_saves(&mut self) {
        if !self.is_shinsou() {
            return;
        }
        let list = self.saves.as_ref().map(|s| s.list()).unwrap_or_default();
        self.ui.has_saves = !list.is_empty();
        self.ui.has_quick = list.iter().any(|s| s == save::QUICK);
        self.ui.no_quick = !self.ui.has_quick;
        self.ui.shinsou_last = self.shinsou_last_slot().is_some();
    }

    pub(crate) fn shinsou_saved(&mut self, slot: &str) {
        if !self.is_shinsou() {
            return;
        }
        match Kind::of(slot) {
            Some((Kind::Manual, _)) => {
                self.rt.system.latest_manual = Some(slot.to_string());
                self.rt.system.latest_save = Some(slot.to_string());
            }
            Some((Kind::Quick, _)) => self.rt.system.latest_save = Some(slot.to_string()),
            _ => return,
        }
        self.rt.system_changed = true;
        self.flush_system();
        self.shinsou_sync_saves();
    }

    /// A save was deleted (`None`: all of them): a record of it is reset.
    pub(crate) fn shinsou_save_deleted(&mut self, slot: Option<&str>) {
        if !self.is_shinsou() {
            return;
        }
        let system = &mut self.rt.system;
        for record in [&mut system.latest_save, &mut system.latest_manual] {
            if slot.is_none() || record.as_deref() == slot {
                *record = Some(String::new());
            }
        }
        self.rt.system_changed = true;
        self.flush_system();
    }

    /// The title's quick load.
    pub(crate) fn shinsou_load_last(&mut self) -> Result<()> {
        match self.shinsou_last_slot() {
            Some(slot) => self.load(&slot),
            None => Ok(()),
        }
    }

    fn shinsou_records(&self) -> Records {
        let Some(saves) = &self.saves else {
            return Records::default();
        };
        let mut records = Records::read(saves);
        if let Some(slot) = &self.rt.system.latest_manual {
            let at = (0..MANUAL).find(|&i| &slot_name(i) == slot);
            records.set_newest_manual(at);
        }
        records
    }

    fn shinsou_page(&self) -> Option<&SaveLoad> {
        match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::SaveLoad(p)))) => Some(p),
            _ => None,
        }
    }

    fn shinsou_page_mut(&mut self) -> Option<&mut SaveLoad> {
        match &mut self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::SaveLoad(p)))) => Some(p),
            _ => None,
        }
    }

    pub(crate) fn shinsou_save_load_up(&self) -> bool {
        self.shinsou_page().is_some()
    }

    pub(crate) fn open_shinsou_save_load(&mut self, mode: Mode) {
        let saving = mode == Mode::Save;
        let can_save = self.can_save_here() && self.saves.is_some();
        if saving && !can_save {
            return;
        }
        // The picture of a save shows the game, not an open page.
        if self.play.screen.is_none() {
            self.play.thumb = match can_save {
                true => self.scene_thumb().ok(),
                false => None,
            };
        }
        let page = SaveLoad::new(saving, self.shinsou_records(), self.ui.clock);
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(
            ShinsouScreen::SaveLoad(page),
        )));
        self.ui.auto = false;
        self.ui.skip = false;
        self.ui.hover = None;
        self.frame = None;
    }

    /// The page just opened replaces another screen with the strip.
    pub(crate) fn shinsou_strip_stays(&mut self) {
        if let Some(p) = self.shinsou_page_mut() {
            if let Some(Anim::Open { strip, .. }) = &mut p.anim {
                *strip = false;
            }
        }
    }

    pub(crate) fn close_shinsou_save_load(&mut self, then: Option<Action>) {
        let start = self.ui.clock;
        if let Some(p) = self.shinsou_page_mut() {
            p.anim = Some(Anim::Close { start, then });
            p.grip = None;
        }
        self.ui.hover = None;
        self.frame = None;
    }

    /// A secondary click or Escape: delete mode ends first, then the page.
    pub(crate) fn shinsou_save_cancel(&mut self) {
        let Some(p) = self.shinsou_page_mut() else {
            return;
        };
        if p.anim.is_some() {
            return;
        }
        let deleting = std::mem::take(&mut p.delete_mode);
        self.shinsou_cancel_sound();
        if !deleting {
            self.close_shinsou_save_load(None);
        }
        self.frame = None;
    }

    pub(crate) fn shinsou_screen_refresh(&mut self) {
        if !self.shinsou_save_load_up() {
            return;
        }
        let records = self.shinsou_records();
        if let Some(p) = self.shinsou_page_mut() {
            p.records = records;
            p.delete_mode &= super::enabled(p.view(), &p.records, ids::DELETE_MODE);
        }
    }

    /// Whether control `id` of the page does anything.
    fn shinsou_control_on(&self, p: &SaveLoad, id: i32) -> bool {
        match id {
            strip::CONFIG_TAB | strip::SOUND_TAB | strip::BACK | strip::QUIT => true,
            strip::LOG => matches!(self.state, State::Text | State::Choice) && !self.log.is_empty(),
            strip::SAVE => self.can_save_here() && self.saves.is_some(),
            strip::LOAD => self.ui.has_saves && !self.shinsou_replay(),
            strip::HOME => matches!(self.state, State::Text | State::Choice),
            _ => super::enabled(p.view(), &p.records, id),
        }
    }

    pub(crate) fn shinsou_save_hit(&self, x: i32, y: i32) -> Option<Button> {
        let p = self.shinsou_page().filter(|p| p.anim.is_none())?;
        let areas = area_file(&self.rt.assets, "saveload.area");
        let a = areas.iter().find(|a| a.contains(x, y))?;
        // The auto box says why it takes no click.
        let shown = a.id == ids::AUTO_BOX || self.shinsou_control_on(p, a.id);
        shown.then_some(Button::Screen(a.id))
    }

    pub(crate) fn press_shinsou_save(&mut self, id: i32) -> Result<()> {
        self.frame = None;
        let Some(p) = self.shinsou_page() else {
            return Ok(());
        };
        if p.anim.is_some() || !self.shinsou_control_on(p, id) {
            return Ok(());
        }
        let saving = p.saving;
        match id {
            strip::BACK => {
                self.shinsou_cancel_sound();
                self.close_shinsou_save_load(None);
                return Ok(());
            }
            // The page that is up.
            strip::SAVE if saving => {}
            strip::LOAD if !saving => {}
            strip::CONFIG_TAB..=strip::QUIT => self.shinsou_ok(),
            _ => {}
        }
        match id {
            strip::CONFIG_TAB | strip::SOUND_TAB => {
                self.finish_close();
                self.open_shinsou_config();
                if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(c)))) =
                    &mut self.play.screen
                {
                    c.page = match id {
                        strip::SOUND_TAB => Page::Sound,
                        _ => Page::Config,
                    };
                }
            }
            strip::LOG => {
                self.finish_close();
                self.open_backlog();
            }
            strip::SAVE | strip::LOAD => {
                let to = id == strip::SAVE;
                if to != saving {
                    let start = self.ui.clock;
                    if let Some(p) = self.shinsou_page_mut() {
                        p.saving = to;
                        p.delete_mode = false;
                        p.open_at();
                        p.anim = Some(Anim::Switch { start });
                    }
                    self.ui.hover = None;
                }
            }
            strip::HOME => self.close_shinsou_save_load(Some(Action::Title)),
            strip::QUIT => self.close_shinsou_save_load(Some(Action::Quit)),
            _ => self.press_shinsou_list(id)?,
        }
        Ok(())
    }

    fn press_shinsou_list(&mut self, id: i32) -> Result<()> {
        let Some(p) = self.shinsou_page_mut() else {
            return Ok(());
        };
        let mut v = p.view();
        let click = family::click(&mut v, &p.records, id);
        p.top = v.top;
        p.delete_mode = v.delete_mode;
        let boxed = matches!(id, ids::QUICK_BOX | ids::AUTO_BOX);
        match click {
            family::Click::Show => {
                if id == ids::DELETE_MODE || (ids::JUMP..ids::UP).contains(&id) {
                    self.shinsou_ok();
                }
            }
            family::Click::QuickSave => {
                self.shinsou_ok();
                self.save(save::QUICK)?;
                self.shinsou_screen_refresh();
            }
            // The quick and auto boxes load at once, without a sound.
            family::Click::Ask(action @ Action::Load(_)) if boxed => self.carry_out(action)?,
            family::Click::Ask(action) => {
                self.shinsou_ok();
                self.ask(action)?;
            }
        }
        Ok(())
    }

    /// A press on the scroll track takes the thumb.
    pub(crate) fn shinsou_save_grab(&mut self, y: i32) {
        let pressed = self.ui.pressed;
        let Some(p) = self.shinsou_page_mut().filter(|p| p.anim.is_none()) else {
            return;
        };
        if pressed == Some(Button::Screen(ids::TRACK)) {
            p.grip = Some(saveload::grip(p.view(), y));
            self.shinsou_save_drag(y);
        }
    }

    pub(crate) fn shinsou_save_drag(&mut self, y: i32) -> bool {
        let Some(p) = self.shinsou_page_mut() else {
            return false;
        };
        let Some(grip) = p.grip else {
            return false;
        };
        p.top = saveload::top_at(p.view(), y - grip);
        self.frame = None;
        true
    }

    pub(crate) fn shinsou_save_release(&mut self) -> bool {
        self.shinsou_page_mut()
            .and_then(|p| p.grip.take())
            .is_some()
    }

    pub(crate) fn wheel_shinsou_save(&mut self, up: bool) {
        if let Some(p) = self.shinsou_page_mut().filter(|p| p.anim.is_none()) {
            let max = family::max_top(p.view().grid, p.saving);
            p.top = match up {
                true => p.top.saturating_sub(1),
                false => (p.top + 1).min(max),
            };
        }
    }

    pub(crate) fn tick_shinsou_save(&mut self) -> Result<()> {
        let clock = self.ui.clock;
        let Some(p) = self.shinsou_page_mut() else {
            return Ok(());
        };
        let Some(anim) = &p.anim else {
            return Ok(());
        };
        let done = clock.saturating_sub(anim.start()) >= PASSES * PASS_MS;
        self.frame = None;
        if !done {
            return Ok(());
        }
        let anim = self.shinsou_page_mut().and_then(|p| p.anim.take());
        if let Some(Anim::Close { then, .. }) = anim {
            self.finish_close();
            if let Some(action) = then {
                self.ask(action)?;
            }
        }
        let (x, y) = self.ui.pointer;
        self.ui.hover = self.hit(x, y);
        Ok(())
    }

    pub(crate) fn shinsou_save_frame(&mut self) -> Result<Canvas> {
        let clock = self.ui.clock;
        // Opacity of the whole page over the game, and of the list and
        // cover over the base picture.
        let (mut page_alpha, mut list_alpha) = (1.0, 1.0);
        match self.shinsou_page().and_then(|p| p.anim.as_ref()) {
            Some(&Anim::Open { start, strip: true }) => page_alpha = fade(start, clock),
            Some(&Anim::Open { start, .. } | &Anim::Switch { start }) => {
                list_alpha = fade(start, clock)
            }
            Some(&Anim::Close { start, .. }) => page_alpha = 1.0 - fade(start, clock),
            None => {}
        }
        let under = match page_alpha < 1.0 {
            true => Some(self.game_frame()?),
            false => None,
        };
        let help = self.shinsou_page().and_then(|p| {
            if p.anim.is_some() {
                return None;
            }
            let idle = || p.delete_mode.then(|| DELETE_PROMPT.to_string());
            match self.ui.hover {
                Some(Button::Screen(id)) => super::help(p.view(), id).or_else(idle),
                _ => idle(),
            }
        });
        let areas: Vec<Area> = area_file(&self.rt.assets, "saveload.area");
        // Which strip buttons take a click.
        let states: Vec<(i32, bool)> = match self.shinsou_page() {
            Some(p) => (strip::CONFIG_TAB..=strip::QUIT)
                .map(|id| (id, self.shinsou_control_on(p, id)))
                .collect(),
            None => Vec::new(),
        };
        let mut canvas = self.renderer.canvas();
        let text = self.renderer.text();
        let assets = &mut self.rt.assets;
        let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::SaveLoad(p)))) =
            &self.play.screen
        else {
            return Ok(canvas);
        };
        let base = assets.image("system_base.akb")?;
        let cover = assets.image(match p.saving {
            true => "save_cover.akb",
            false => "load_cover.akb",
        })?;
        let sheet = assets.image("save_p.akb")?;
        let y = (720.0 - 51.0 * page_alpha) as i32;
        let list = saveload::Draw {
            areas: &areas,
            ui: &self.ui,
            view: p.view(),
            records: &p.records,
            button_y: y,
            look: &LOOK,
            enabled: super::enabled,
        };
        canvas.draw(&base, 0, 0, false);
        let empty = canvas.clone();
        saveload::draw(&mut canvas, &list, &base, &cover, &sheet, text);
        if list_alpha < 1.0 {
            canvas = Canvas::blend(&empty, &canvas, list_alpha, None);
        }
        let bar = config::Strip {
            areas: &areas,
            top: Some(y),
            text,
            help: help.as_deref(),
        };
        let current = match p.saving {
            true => strip::SAVE,
            false => strip::LOAD,
        };
        let ui = &self.ui;
        config::draw_strip(&mut canvas, assets, &bar, |id| {
            let b = Button::Screen(id);
            match states.iter().find(|s| s.0 == id) {
                Some((_, false)) => 3,
                _ if id == current => 2,
                _ if ui.pressed == Some(b) && ui.hover == Some(b) => 2,
                _ if ui.hover == Some(b) => 1,
                _ => 0,
            }
        })?;
        saveload::draw_buttons(&mut canvas, &list, &sheet);
        if let Some(under) = under {
            canvas = Canvas::blend(&under, &canvas, page_alpha, None);
        }
        Ok(canvas)
    }

    /// A box is up and still fading in: it takes no input.
    fn shinsou_dialog_fading(&self) -> bool {
        let clock = self.ui.clock;
        self.play
            .dialog
            .as_ref()
            .is_some_and(|d| fade(d.opened, clock) < 1.0)
    }

    /// A button of a box: sounds, and whether it acts.
    pub(crate) fn shinsou_dialog_press(&mut self, id: i32) -> bool {
        if self.shinsou_dialog_fading() {
            return false;
        }
        match id {
            dialog_ids::NO => self.shinsou_cancel_sound(),
            _ => self.shinsou_ok(),
        }
        true
    }

    /// A secondary click or a cancel key on a box; whether it closes.
    pub(crate) fn shinsou_dialog_cancel(&mut self) -> bool {
        if self.shinsou_dialog_fading() {
            return false;
        }
        self.shinsou_cancel_sound();
        true
    }

    /// Delete and keypad 0 cancel the boxes and the pages.
    pub(crate) fn shinsou_cancel_key_up(&self) -> bool {
        self.is_shinsou()
            && (self.play.dialog.is_some()
                || self.shinsou_save_load_up()
                || self.shinsou_backlog_up())
    }

    /// Enter on a box or a page presses what the pointer is on.
    pub(crate) fn shinsou_system_enter(&mut self) -> Option<Result<()>> {
        if !self.shinsou_cancel_key_up() {
            return None;
        }
        Some(match self.ui.hover {
            Some(Button::Dialog(id)) if self.play.dialog.is_some() => self.press_dialog(id),
            Some(Button::Screen(id)) if self.play.dialog.is_none() => {
                match self.shinsou_backlog_up() {
                    true => self.press_shinsou_log(id),
                    false => self.press_shinsou_save(id),
                }
            }
            _ => Ok(()),
        })
    }

    /// An arrow key on a box or a page moves the pointer.
    #[allow(clippy::option_option)]
    pub(crate) fn shinsou_system_arrow(&mut self, key: Arrow) -> Option<Option<(i32, i32)>> {
        if !self.shinsou_cancel_key_up() {
            return None;
        }
        if self.play.dialog.is_none() && self.shinsou_backlog_up() {
            return Some(self.shinsou_log_arrow(key));
        }
        let (x, y) = self.ui.pointer;
        let (areas, to) = match &self.play.dialog {
            Some(d) => {
                let areas = self.screens.dialog_areas(d).to_vec();
                let from = areas.iter().find(|a| a.contains(x, y)).map(|a| a.id);
                let to = super::dialog_arrow(d.commenting, from, key);
                (areas, to)
            }
            None => {
                let areas = area_file(&self.rt.assets, "saveload.area");
                let from = areas.iter().find(|a| a.contains(x, y)).map(|a| a.id);
                let to = super::arrow(from, key);
                (areas, to)
            }
        };
        let centre = to
            .and_then(|id| areas.iter().find(|a| a.id == id))
            .map(|a| ((a.left + a.right) / 2, (a.top + a.bottom) / 2));
        if let Some((x, y)) = centre {
            self.pointer_move(x, y);
        }
        Some(centre)
    }

    /// Slots of every list entry that holds a save (tests).
    #[cfg(test)]
    pub(crate) fn shinsou_filled(&self) -> Vec<usize> {
        let r = self.shinsou_records();
        (0..family::TOTAL).filter(|&i| r.get(i).is_some()).collect()
    }
}
