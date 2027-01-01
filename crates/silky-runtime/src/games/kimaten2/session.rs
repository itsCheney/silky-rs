//! きまぐれテンプテーション2: the session's parts that only this game uses (H mode, the sliding bar, the archive flags).

use crate::canvas::Canvas;
use crate::games::kimaten2::archive::Archive;
use crate::games::kimaten2::archive::CostumeScreen;
use crate::games::kimaten2::archive::{ArchiveAction, ArchiveScreen, Book};
use crate::games::kimaten2::Screen as K2Screen;
use crate::games::GameScreen;
use crate::screens::Screen;
use crate::session::{Session, State};
use crate::ui::{bar, Button, Flash};

use crate::games::kimaten2::archive::{self};
use crate::Result;

impl Session {
    /// Plays the voice recording on: the next part when one ends.
    /// Starts H mode (`Game.49`) over the scene.
    pub(crate) fn open_hmode(&mut self) {
        let assets = &self.rt.assets;
        let areas = crate::screens::area_file(assets, "hmode.area");
        let carea = assets.data("anne_h.carea").unwrap_or_default();
        let vm = &self.vm;
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        self.play.hmode = Some(crate::games::kimaten2::hmode::HMode::new(
            areas,
            carea,
            |i| vm.var_b(i),
            seed,
        ));
        self.ui.waiting = false;
        self.ui.skip = false;
        self.ui.auto = false;
        self.play.skip_to_choice = false;
        self.state = State::Choice;
        self.base = None;
        self.frame = None;
    }

    pub(crate) fn tick_hmode(&mut self, ms: u64) -> Result<()> {
        let voice = self.rt.voice_playing();
        #[cfg(feature = "emote")]
        // Without a model yet (not drawn), nothing is started on it.
        let main = match self.hmode_slot() {
            Some(s) => self
                .renderer
                .emote_stage(s)
                .is_none_or(|st| st.character().main_playing()),
            None => true,
        };
        #[cfg(not(feature = "emote"))]
        let main = true;
        let mut ops = Vec::new();
        let Some(h) = &mut self.play.hmode else {
            return Ok(());
        };
        h.tick(ms, voice, main, &mut ops);
        let done = h.done;
        self.apply_hmode(ops);
        self.frame = None;
        if done {
            self.play.hmode = None;
            self.base = None;
            self.state = State::Busy;
            self.run()?;
        }
        Ok(())
    }

    /// The standing slot that holds the H mode model (the first one).
    pub(crate) fn hmode_slot(&self) -> Option<i32> {
        self.rt.scene.emotes.keys().next().copied()
    }

    pub(crate) fn apply_hmode(&mut self, ops: Vec<crate::games::kimaten2::hmode::Op>) {
        use crate::games::kimaten2::hmode::Op;
        for op in ops {
            match op {
                Op::Voice(name) => {
                    if let Err(e) = self.rt.replay_voice(&format!("{name}.ogg")) {
                        self.rt.note_unhandled(format!("H mode voice {name}: {e}"));
                    }
                }
                Op::Sound(name) => {
                    if let Err(e) = self.rt.play_sound(name) {
                        self.rt.note_unhandled(format!("H mode sound {name}: {e}"));
                    }
                }
                #[cfg(feature = "emote")]
                op => {
                    let Some(slot) = self.hmode_slot() else {
                        continue;
                    };
                    let Some(stage) = self.renderer.emote_stage(slot) else {
                        continue;
                    };
                    let c = stage.character();
                    match op {
                        Op::Main { index, file, cut } => c.h_main(index, file, cut),
                        Op::StopMain => c.h_stop_main(),
                        Op::Diff { index, file } => c.h_diff(index, file),
                        Op::StopDiff(i) => c.h_stop_diff(i),
                        Op::Pass => c.h_pass(),
                        Op::Face(f) => c.h_face(f),
                        Op::Voice(_) | Op::Sound(_) => {}
                    }
                    self.base = None;
                }
                #[cfg(not(feature = "emote"))]
                _ => {}
            }
        }
        self.frame = None;
    }

    /// きまぐれテンプテーション2's bar: up while pinned or while the
    /// pointer is low enough, else it slides away (see [`crate::ui::BAR_DROP`]).
    pub(crate) fn slide_bar(&mut self, before: u64) {
        use crate::ui::{BAR_DROP, BAR_SHOW_Y, BAR_STEP_MS};
        self.ui.menu_lock = self.rt.system.settings.menu_lock;
        let target =
            if self.ui.menu_lock || self.ui.flash.is_some() || self.ui.pointer.1 >= BAR_SHOW_Y {
                0
            } else {
                BAR_DROP
            };
        let steps = (self.ui.clock / BAR_STEP_MS - before / BAR_STEP_MS) as i32;
        let d = self.ui.bar_drop;
        let to = if target > d {
            (d + 2 * steps).min(target)
        } else {
            (d - 2 * steps).max(target)
        };
        if to != d {
            self.ui.bar_drop = to;
            self.frame = None;
        }
    }

    /// Whether some notebook entry and some collection item are open, for
    /// the buttons that lead there.
    pub(crate) fn refresh_archive_flags(&mut self) {
        let any = |base: usize, n: usize| (base..base + n).any(|i| self.vm.var_b(i) != 0);
        let notebook = any(archive::NOTEBOOK_VAR, archive::NOTEBOOK_ENTRIES);
        let collection = any(archive::ITEM_VAR, archive::ITEMS);
        // The costume button is grey until the scripts set byte 700.
        let costume = self.vm.var_b(archive::COSTUME_ON) != 0;
        if (notebook, collection, costume)
            != (self.ui.notebook, self.ui.collection, self.ui.costume)
        {
            self.ui.notebook = notebook;
            self.ui.collection = collection;
            self.ui.costume = costume;
            self.frame = None;
        }
    }
}

/// The wheel over the extras of きまぐれテンプテーション2. False when the
/// wheel does nothing there.
pub(crate) fn wheel_extras(e: &mut crate::menus::ExtrasScreen, up: bool) -> bool {
    let d = if up { -1 } else { 1 };
    use crate::games::kimaten2::omake;
    use crate::Extras;
    match (&mut e.k2.view, e.kind) {
        (Some(v), _) if v.picture.is_none() => {
            let max = omake::view_pages(v.entry) as isize - 1;
            v.page = (v.page as isize + d).clamp(0, max) as usize;
        }
        (Some(_), _) | (None, Extras::Scenes) => return false,
        (None, Extras::Music) => {
            e.scroll = (e.scroll as isize + d).clamp(0, omake::MAX_SCROLL as isize) as usize;
        }
        (None, Extras::Gallery) => {
            e.page = (e.page as isize + d).clamp(0, omake::CG_PAGES as isize - 1) as usize;
        }
    }
    true
}

/// How long one half of a hint's flash lasts, and the halves there are.
const FLASH_MS: u64 = 400;
const FLASHES: u64 = 5;

/// A button hint: the button flashes, then its screen opens, and the script
/// goes on when that closes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Hint {
    button: i32,
    since: u64,
    opened: bool,
}

impl Session {
    /// Moves a button hint on: `skip` (a click) ends the flashing at once.
    /// True while the hint takes the input.
    pub(crate) fn tick_hint(&mut self, skip: bool) -> Result<bool> {
        let Some(mut hint) = self.play.hint else {
            return Ok(false);
        };
        if hint.opened {
            if self.play.screen.is_none() {
                self.play.hint = None;
                self.state = State::Busy;
                self.run()?;
            }
            return Ok(false);
        }
        let half = self.ui.clock.saturating_sub(hint.since) / FLASH_MS;
        if !skip && half < FLASHES {
            let flash = Some(Flash {
                button: hint.button,
                lit: half % 2 == 0,
            });
            if self.ui.flash != flash {
                self.ui.flash = flash;
                self.frame = None;
            }
            return Ok(true);
        }
        hint.opened = true;
        self.play.hint = Some(hint);
        self.ui.flash = None;
        self.frame = None;
        match hint.button {
            bar::COSTUME => {
                let vm = &self.vm;
                let c = CostumeScreen::new(|i| vm.var_b(i));
                self.play.screen = Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Costume(c))));
            }
            bar::NOTEBOOK => self.open_archive(Book::Notebook),
            _ => self.open_archive(Book::Items),
        }
        Ok(true)
    }

    /// A voice line that is left makes the rest of its changes at once.
    pub(crate) fn kimaten2_flush_vo(&mut self) {
        let rest = std::mem::take(&mut self.play.vo_steps);
        if rest.is_empty() {
            return;
        }
        for (_, step) in rest {
            step.apply(&mut self.rt.scene);
        }
        self.rt.register_cg(&mut self.vm);
        // A transition that follows starts from the changed picture.
        let had_base = self.base.take().is_some();
        self.frame = None;
        if had_base {
            let _ = self.frame();
        }
    }

    pub(crate) fn open_kimaten2_pause(&mut self, pause: super::Pause) {
        match pause {
            super::Pause::Actions => {
                if self.rt.system.settings.auto_save_at_choices {
                    self.auto_save();
                }
                self.ui.actions = self.rt.play.actions.clone();
                self.ui.waiting = false;
                self.ui.skip = false;
                self.ui.auto = false;
                self.play.skip_to_choice = false;
                self.state = State::Choice;
                self.base = None;
            }
            super::Pause::Map => {
                self.ui.map = self.rt.play.map.clone();
                self.ui.waiting = false;
                self.ui.skip = false;
                self.ui.auto = false;
                self.play.skip_to_choice = false;
                self.state = State::Choice;
                self.base = None;
            }
            super::Pause::HMode => self.open_hmode(),
            super::Pause::Hint(button) => {
                self.refresh_archive_flags();
                self.play.hint = Some(Hint {
                    button,
                    since: self.ui.clock,
                    opened: false,
                });
                self.ui.waiting = false;
                self.ui.skip = false;
                self.ui.auto = false;
                self.play.skip_to_choice = false;
                self.ui.hover = None;
                self.state = State::Choice;
                self.base = None;
                self.frame = None;
            }
            super::Pause::Costume(mode) => {
                let vm = &self.vm;
                let mut c = CostumeScreen::with_mode(|i| vm.var_b(i), mode);
                c.script = true;
                self.play.screen = Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Costume(c))));
                self.ui.title = None;
                self.ui.waiting = false;
                self.ui.skip = false;
                self.ui.auto = false;
                self.play.skip_to_choice = false;
                self.ui.hover = None;
                self.state = State::Choice;
                self.base = None;
                self.frame = None;
            }
        }
    }
}

impl Session {
    /// きまぐれテンプテーション2's costume screen (from the button bar).
    pub(crate) fn open_costume(&mut self) {
        if self.state != State::Text {
            return;
        }
        let vm = &self.vm;
        self.play.screen = Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Costume(
            CostumeScreen::new(|i| vm.var_b(i)),
        ))));
        self.ui.hover = None;
        self.frame = None;
    }

    pub(crate) fn open_archive(&mut self, book: Book) {
        let global = self.state == State::Title;
        let vm = &self.vm;
        self.play.screen = Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Archive(
            ArchiveScreen::new(book, |i| vm.var_b(i), global),
        ))));
        self.ui.hover = None;
        self.frame = None;
    }

    pub(crate) fn press_archive(&mut self, id: i32, x: i32, y: i32) -> Result<()> {
        let action = match &mut self.play.screen {
            Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Archive(s)))) => {
                let max = self.archive.max_scroll(&mut self.rt.assets, s);
                if id == archive::ids::TEXT_SCROLL {
                    if let Some(f) = self.archive.track_fraction(s, x, y) {
                        s.scroll = (f * max as f32).round() as i32;
                    }
                    ArchiveAction::None
                } else {
                    self.archive.press(s, id, max)
                }
            }
            Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Costume(c)))) => {
                Archive::press_costume(c, id)
            }
            _ => ArchiveAction::None,
        };
        match action {
            ArchiveAction::Close => {
                let script = match &self.play.screen {
                    Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Costume(c)))) if c.script => {
                        Some(c.script_result())
                    }
                    _ => None,
                };
                self.close_screen();
                if let Some(result) = script {
                    self.rt.answer_action(&mut self.vm, result);
                    self.state = State::Busy;
                    self.run()?;
                }
            }
            ArchiveAction::Seen(i) => self.vm.set_var_b(i, 1),
            ArchiveAction::Recording => {
                let Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Archive(s)))) =
                    &mut self.play.screen
                else {
                    return Ok(());
                };
                if s.recording.take().is_some() {
                    self.rt.stop_sound_voice();
                } else {
                    s.recording = Some(0);
                    self.play_recording(0);
                }
                self.frame = None;
            }
            ArchiveAction::None => {}
        }
        Ok(())
    }

    /// Plays a part of the voice recording. The executable names
    /// `kt_*.ogg`, which the game data seen so far does not have: a missing
    /// part is reported and skipped.
    fn play_recording(&mut self, part: usize) {
        let file = archive::RECORDING[part];
        if let Err(e) = self.rt.replay_voice(file) {
            self.rt.note_unhandled(format!("recording voice: {e}"));
        }
    }

    pub(crate) fn advance_recording(&mut self) {
        let Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Archive(s)))) = &mut self.play.screen
        else {
            return;
        };
        let Some(part) = s.recording else {
            return;
        };
        if !s.recording_shown() {
            s.recording = None;
            self.rt.stop_sound_voice();
            self.frame = None;
        } else if !self.rt.voice_playing() {
            if part + 1 < archive::RECORDING.len() {
                s.recording = Some(part + 1);
                self.play_recording(part + 1);
            } else {
                s.recording = None;
                self.frame = None;
            }
        }
    }
}

impl Session {
    pub(crate) fn kimaten2_screen_back(&mut self) -> Result<()> {
        match &self.play.screen {
            // From アンネの部屋 a secondary click is もどる.
            Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Costume(c)))) if c.script => {
                self.press_archive(archive::costume_ids::BACK, 0, 0)?
            }
            _ => self.close_screen(),
        }
        Ok(())
    }

    /// Returns whether the wheel did anything that shows.
    pub(crate) fn kimaten2_screen_wheel(&mut self, up: bool) -> bool {
        match &mut self.play.screen {
            Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Archive(s)))) => {
                let max = self.archive.max_scroll(&mut self.rt.assets, s);
                Archive::wheel(s, up, max);
                true
            }
            _ => false,
        }
    }

    pub(crate) fn kimaten2_screen_closing(&mut self) {
        match &self.play.screen {
            Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Archive(s))))
                if s.recording.is_some() =>
            {
                self.rt.stop_sound_voice()
            }
            // The costume screen writes its choice back when it closes.
            Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Costume(c)))) => {
                for (i, v) in c.result() {
                    self.vm.set_var_b(i, v);
                }
                self.base = None;
            }
            _ => {}
        }
    }

    pub(crate) fn kimaten2_screen_hit(&self, x: i32, y: i32) -> Option<Button> {
        match &self.play.screen {
            Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Archive(s)))) => {
                self.archive.hit(s, x, y)
            }
            Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Costume(c)))) => {
                self.archive.hit_costume(c, x, y)
            }
            _ => None,
        }
    }

    pub(crate) fn kimaten2_screen_frame(&mut self) -> Result<Canvas> {
        let mut c = self.renderer.canvas();
        let assets = &mut self.rt.assets;
        match &self.play.screen {
            Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Archive(s)))) => {
                self.archive.draw(&mut c, assets, &self.ui, s)?
            }
            Some(Screen::Game(GameScreen::Kimaten2(K2Screen::Costume(k)))) => {
                self.archive.draw_costume(&mut c, assets, &self.ui, k)?
            }
            _ => {}
        }
        Ok(c)
    }
}
