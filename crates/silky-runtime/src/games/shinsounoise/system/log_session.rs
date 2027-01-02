//! How the session runs the backlogs.

use silky_format::area::Area;

use super::backlog::{self, Log, REACH};
use super::{fade, Anim, PASSES, PASS_MS};
use crate::canvas::Canvas;
use crate::games::apeiria::keys::Arrow;
use crate::games::apeiria::system::backlog::{self as family, ids, window_ids};
use crate::games::apeiria::system::LogScreen;
use crate::games::butterflyseeker::system::backlog as layout;
use crate::games::shinsounoise::config::{self, ids as strip, Page};
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use crate::screens::{area_file, Action, Mode, Screen};
use crate::session::{Session, State};
use crate::ui::Button;
use crate::Result;

const OK: &str = "ses_001.ogg";
const CANCEL: &str = "ses_002.ogg";

impl Session {
    fn shinsou_log(&self) -> Option<&Log> {
        match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Backlog(l)))) => Some(l),
            _ => None,
        }
    }

    fn shinsou_log_mut(&mut self) -> Option<&mut Log> {
        match &mut self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Backlog(l)))) => Some(l),
            _ => None,
        }
    }

    pub(crate) fn shinsou_backlog_up(&self) -> bool {
        self.shinsou_log().is_some()
    }

    /// The first message of the log the screens reach.
    fn shinsou_log_base(&self) -> usize {
        self.log.len().saturating_sub(REACH)
    }

    fn shinsou_log_len(&self) -> usize {
        self.log.len() - self.shinsou_log_base()
    }

    /// Opens the backlog as the view it was left in, at the newest message.
    pub(crate) fn open_shinsou_backlog(&mut self) {
        if self.log.is_empty() || !matches!(self.state, State::Text | State::Choice) {
            return;
        }
        for e in &mut self.log {
            e.marked = false;
        }
        let window = self.rt.system.settings.window_log;
        let log = Log::new(window, self.ui.clock);
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(
            ShinsouScreen::Backlog(log),
        )));
        self.play.thumb = None;
        self.ui.window_hidden = false;
        self.ui.auto = false;
        self.ui.skip = false;
        self.ui.hover = None;
        self.base = None;
        self.frame = None;
    }

    fn shinsou_log_areas(&self, window: bool) -> Vec<Area> {
        match window {
            true => backlog::window_areas(area_file(&self.rt.assets, "backlog01.area")),
            false => area_file(&self.rt.assets, "backlog00.area"),
        }
    }

    /// Whether control `id` does anything.
    fn shinsou_log_on(&self, l: &LogScreen, id: i32) -> bool {
        match id {
            strip::CONFIG_TAB | strip::SOUND_TAB | strip::LOG | strip::BACK | strip::QUIT => true,
            strip::SAVE => self.can_save_here() && self.saves.is_some(),
            strip::LOAD => self.ui.has_saves && !self.shinsou_replay(),
            strip::HOME => matches!(self.state, State::Text | State::Choice),
            _ if backlog::in_strip(id) => false,
            _ => family::enabled(l, &self.log[self.shinsou_log_base()..], id),
        }
    }

    pub(crate) fn shinsou_log_hit(&self, x: i32, y: i32) -> Option<Button> {
        let l = self.shinsou_log().filter(|l| l.anim.is_none())?;
        if l.screen.hidden {
            return None;
        }
        let areas = self.shinsou_log_areas(l.screen.window);
        let a = areas
            .iter()
            .find(|a| a.contains(x, y) && self.shinsou_log_on(&l.screen, a.id))?;
        Some(Button::Screen(a.id))
    }

    fn close_shinsou_log(&mut self, then: Option<Action>) {
        let start = self.ui.clock;
        if let Some(l) = self.shinsou_log_mut() {
            l.anim = Some(Anim::Close { start, then });
            l.screen.dragging = false;
        }
        self.play.voice_queue.clear();
        self.play.playing_marked = false;
        self.ui.hover = None;
        self.frame = None;
    }

    /// Stops the checked messages playing in turn; whether they were.
    fn stop_marked(&mut self) -> bool {
        if !std::mem::take(&mut self.play.playing_marked) {
            return false;
        }
        self.play.voice_queue.clear();
        self.rt.stop_sound_voice();
        self.frame = None;
        true
    }

    /// A secondary click or a cancel key.
    pub(crate) fn shinsou_log_cancel(&mut self) {
        let Some(l) = self.shinsou_log_mut().filter(|l| l.anim.is_none()) else {
            return;
        };
        if std::mem::take(&mut l.screen.hidden) {
            self.frame = None;
            return;
        }
        if !self.stop_marked() {
            let _ = self.rt.play_sound(CANCEL);
            self.close_shinsou_log(None);
        }
    }

    /// Plays message `i` of those the screens reach.
    fn shinsou_log_voice(&mut self, i: usize) -> Result<()> {
        let at = self.shinsou_log_base() + i;
        let Some(file) = self.log.get(at).and_then(|e| e.voice.clone()) else {
            return Ok(());
        };
        if let Some(l) = self.shinsou_log_mut() {
            l.screen.playing = Some(i);
        }
        self.frame = None;
        self.rt.replay_voice(&file)
    }

    /// The window moved to another message: auto play reads it out.
    fn shinsou_log_shown(&mut self) -> Result<()> {
        let len = self.shinsou_log_len();
        let Some(l) = self.shinsou_log() else {
            return Ok(());
        };
        if !l.screen.window {
            return Ok(());
        }
        let shown = family::entry(1, l.screen.back, len, 0);
        if self.rt.system.settings.cut_voice {
            self.rt.stop_sound_voice();
        }
        match shown {
            Some(i) if self.rt.system.settings.log_voice_auto => self.shinsou_log_voice(i),
            _ => Ok(()),
        }
    }

    /// Moves `d` messages towards the newest.
    fn shinsou_log_scroll(&mut self, d: isize) -> Result<()> {
        let len = self.shinsou_log_len();
        let Some(l) = self.shinsou_log_mut() else {
            return Ok(());
        };
        let before = l.screen.back;
        family::scroll(&mut l.screen, d, len);
        self.frame = None;
        match self.shinsou_log().is_some_and(|l| l.screen.back != before) {
            true => self.shinsou_log_shown(),
            false => Ok(()),
        }
    }

    /// The window view at the message `back` from the newest.
    fn shinsou_log_view(&mut self, window: bool, back: usize) -> Result<()> {
        let len = self.shinsou_log_len();
        let Some(l) = self.shinsou_log_mut() else {
            return Ok(());
        };
        l.screen.window = window;
        l.screen.rows = if window { 1 } else { 4 };
        l.screen.back = back.min(l.screen.max_back(len));
        l.screen.playing = None;
        self.rt.system.settings.window_log = window;
        self.rt.system_changed = true;
        self.ui.hover = None;
        self.frame = None;
        self.shinsou_log_shown()
    }

    pub(crate) fn press_shinsou_log(&mut self, id: i32) -> Result<()> {
        self.frame = None;
        let Some(l) = self.shinsou_log().filter(|l| l.anim.is_none()) else {
            return Ok(());
        };
        if !self.shinsou_log_on(&l.screen, id) {
            return Ok(());
        }
        let (window, rows, back) = (l.screen.window, l.screen.rows, l.screen.back);
        if self.stop_marked() {
            return Ok(());
        }
        if backlog::in_strip(id) {
            return self.press_shinsou_log_strip(id);
        }
        let len = self.shinsou_log_len();
        let at = |row: i32| family::entry(rows, back, len, row as usize);
        let base = self.shinsou_log_base();
        let _ = self.rt.play_sound(if window && id == window_ids::HIDE {
            CANCEL
        } else {
            OK
        });
        if window {
            use window_ids::*;
            match id {
                VOICE => {
                    if let Some(i) = at(0) {
                        self.shinsou_log_voice(i)?;
                    }
                }
                TO_FULL => self.shinsou_log_view(false, back)?,
                LOOP => {
                    self.rt.system.settings.log_voice_loop ^= true;
                    self.rt.system_changed = true;
                }
                AUTO_PLAY => {
                    self.rt.system.settings.log_voice_auto ^= true;
                    self.rt.system_changed = true;
                }
                HIDE => {
                    if let Some(l) = self.shinsou_log_mut() {
                        l.screen.hidden = true;
                    }
                    self.ui.hover = None;
                }
                UP => self.shinsou_log_scroll(-1)?,
                DOWN => self.shinsou_log_scroll(1)?,
                _ => {}
            }
        } else {
            use ids::*;
            match id {
                _ if backlog::is_row(id) => {
                    if let Some(i) = at(id - ROW) {
                        self.shinsou_log_voice(i)?;
                    }
                }
                512..=767 => {
                    if let Some(e) = at(id - CHECK).and_then(|i| self.log.get_mut(base + i)) {
                        e.marked = !e.marked;
                    }
                }
                768..=1023 => {
                    if let Some(i) = at(id - TO_WINDOW) {
                        self.shinsou_log_view(true, len - 1 - i)?;
                    }
                }
                UP => self.shinsou_log_scroll(-1)?,
                DOWN => self.shinsou_log_scroll(1)?,
                PAGE_UP => self.shinsou_log_scroll(-(rows as isize))?,
                PAGE_DOWN => self.shinsou_log_scroll(rows as isize)?,
                PLAY_MARKED => {
                    if let Some(l) = self.shinsou_log_mut() {
                        l.screen.playing = None;
                    }
                    self.play.voice_queue = self.log[base..]
                        .iter()
                        .filter(|e| e.marked)
                        .filter_map(|e| e.voice.clone())
                        .collect();
                    self.play.playing_marked = true;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn press_shinsou_log_strip(&mut self, id: i32) -> Result<()> {
        match id {
            strip::BACK => {
                let _ = self.rt.play_sound(CANCEL);
                self.close_shinsou_log(None);
                return Ok(());
            }
            // The page that is up.
            strip::LOG => return Ok(()),
            _ => {
                let _ = self.rt.play_sound(OK);
            }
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
            strip::SAVE | strip::LOAD => {
                self.finish_close();
                self.open_shinsou_save_load(match id {
                    strip::SAVE => Mode::Save,
                    _ => Mode::Load,
                });
                self.shinsou_strip_stays();
            }
            strip::HOME => self.close_shinsou_log(Some(Action::Title)),
            strip::QUIT => self.close_shinsou_log(Some(Action::Quit)),
            _ => {}
        }
        Ok(())
    }

    /// A press on the scroll track takes the thumb.
    pub(crate) fn shinsou_log_grab(&mut self, y: i32) {
        let pressed = self.ui.pressed;
        let Some(l) = self.shinsou_log_mut().filter(|l| l.anim.is_none()) else {
            return;
        };
        let track = match l.screen.window {
            true => window_ids::TRACK,
            false => ids::TRACK,
        };
        if pressed == Some(Button::Screen(track)) {
            l.screen.dragging = true;
            self.shinsou_log_drag(y);
        }
    }

    pub(crate) fn shinsou_log_drag(&mut self, y: i32) -> bool {
        let Some(l) = self.shinsou_log().filter(|l| l.screen.dragging) else {
            return false;
        };
        let back = l.screen.back as isize;
        let to = layout::back_at(y) as isize;
        let _ = self.shinsou_log_scroll(back - to);
        true
    }

    pub(crate) fn shinsou_log_release(&mut self) -> bool {
        let Some(l) = self.shinsou_log_mut() else {
            return false;
        };
        if std::mem::take(&mut l.screen.hidden) {
            self.frame = None;
            return true;
        }
        std::mem::take(&mut l.screen.dragging)
    }

    /// A notch of the wheel is a message; down at the newest closes.
    pub(crate) fn wheel_shinsou_log(&mut self, up: bool) {
        let Some(l) = self.shinsou_log().filter(|l| l.anim.is_none()) else {
            return;
        };
        if !up && l.screen.back == 0 {
            self.close_shinsou_log(None);
        } else if !l.screen.hidden {
            let _ = self.shinsou_log_scroll(if up { -1 } else { 1 });
        }
    }

    pub(crate) fn tick_shinsou_log(&mut self) -> Result<()> {
        let clock = self.ui.clock;
        let voice_changed = self.ui.voice_since == clock;
        let voice = self.rt.voice_playing();
        let (base, len) = (self.shinsou_log_base(), self.shinsou_log_len());
        let waiting = self.play.voice_queue.len();
        let marked_playing = self.play.playing_marked;
        let heard: Option<usize> = marked_playing
            .then(|| {
                let marked: Vec<usize> = (0..len)
                    .filter(|&i| self.log[base + i].marked && self.log[base + i].voice.is_some())
                    .collect();
                marked.len().checked_sub(waiting + 1).map(|k| marked[k])
            })
            .flatten();
        let Some(l) = self.shinsou_log_mut() else {
            return Ok(());
        };
        if let Some(anim) = &l.anim {
            let done = clock.saturating_sub(anim.start()) >= PASSES * PASS_MS;
            self.frame = None;
            if !done {
                return Ok(());
            }
            match self.shinsou_log_mut().and_then(|l| l.anim.take()) {
                Some(Anim::Close { then, .. }) => {
                    self.finish_close();
                    self.base = None;
                    if let Some(action) = then {
                        self.ask(action)?;
                    }
                }
                _ => self.shinsou_log_shown()?,
            }
            let (x, y) = self.ui.pointer;
            self.ui.hover = self.hit(x, y);
            return Ok(());
        }
        // The checked message being played is kept on screen.
        let mut moved = false;
        if let Some(i) = heard.filter(|&i| l.screen.playing != Some(i)) {
            l.screen.playing = Some(i);
            let at = len - 1 - i;
            let rows = l.screen.rows;
            if at < l.screen.back || at >= l.screen.back + rows {
                l.screen.back = at.saturating_sub(rows - 1).min(l.screen.max_back(len));
            }
            moved = true;
        }
        let again = l.screen.window && !voice && !marked_playing && l.screen.playing.is_some();
        let playing = l.screen.playing;
        if moved || voice_changed {
            self.frame = None;
        }
        if again && self.rt.system.settings.log_voice_loop {
            if let Some(i) = playing {
                self.shinsou_log_voice(i)?;
            }
        }
        Ok(())
    }

    pub(crate) fn shinsou_log_frame(&mut self) -> Result<Canvas> {
        let clock = self.ui.clock;
        let Some(l) = self.shinsou_log() else {
            return Ok(self.renderer.canvas());
        };
        let (window, hidden) = (l.screen.window, l.screen.hidden);
        let alpha = match &l.anim {
            Some(Anim::Open { start, .. } | Anim::Switch { start }) => fade(*start, clock),
            Some(Anim::Close { start, .. }) => 1.0 - fade(*start, clock),
            None => 1.0,
        };
        let idle = l.anim.is_none();
        let states: Vec<(i32, bool)> = (strip::CONFIG_TAB..=strip::QUIT)
            .map(|id| (id, self.shinsou_log_on(&l.screen, id)))
            .collect();
        let areas = self.shinsou_log_areas(window);
        let under = match alpha < 1.0 {
            true => Some(self.game_frame()?),
            false => None,
        };
        let mut canvas = match window {
            true => self
                .renderer
                .render_scene(&self.rt.scene, &mut self.rt.assets, false)?,
            false => self.renderer.canvas(),
        };
        if hidden {
            return Ok(canvas);
        }
        let voice_playing = self.rt.voice_playing();
        let base = self.shinsou_log_base();
        let text = self.renderer.text();
        let assets = &mut self.rt.assets;
        let st = &self.rt.system.settings;
        let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Backlog(l)))) =
            &self.play.screen
        else {
            return Ok(canvas);
        };
        let draw = layout::Draw {
            look: &backlog::LOOK,
            areas: &areas,
            ui: &self.ui,
            screen: &l.screen,
            log: &self.log[base..],
            voice_playing,
            voice_loop: st.log_voice_loop,
            voice_auto: st.log_voice_auto,
        };
        if window {
            let sheet = assets.image("log_message_p.akb")?;
            let colour = (st.window_color, st.window_opacity);
            layout::draw_window(&mut canvas, &draw, &sheet, colour, text);
        } else {
            canvas.draw(&assets.image("system_base.akb")?, 0, 0, false);
            let cover = assets.image("log_cover.akb")?;
            let sheet = assets.image("log_p.akb")?;
            layout::draw_full(&mut canvas, &draw, &cover, &sheet, text);
        }
        let hover = match self.ui.hover {
            Some(Button::Screen(id)) if idle => Some(id),
            _ => None,
        };
        let help = hover.and_then(|id| match id {
            strip::CONFIG_TAB => Some("環境設定を開きます"),
            strip::SOUND_TAB => Some("サウンド設定を開きます"),
            strip::LOG => Some("履歴画面を開きます"),
            strip::SAVE => Some("セーブ画面を開きます"),
            strip::LOAD => Some("ロード画面を開きます"),
            strip::BACK => Some("履歴画面から抜けます"),
            strip::HOME => Some("タイトル画面に戻ります"),
            strip::QUIT => Some("ゲームを終了します"),
            _ => layout::help(window, id),
        });
        let bar = config::Strip {
            areas: &areas,
            top: None,
            text,
            help,
        };
        let ui = &self.ui;
        config::draw_strip(&mut canvas, assets, &bar, |id| {
            let b = Button::Screen(id);
            match states.iter().find(|s| s.0 == id) {
                Some((_, false)) => 3,
                _ if id == strip::LOG => 2,
                _ if ui.pressed == Some(b) && ui.hover == Some(b) => 2,
                _ if ui.hover == Some(b) => 1,
                _ => 0,
            }
        })?;
        if let Some(under) = under {
            canvas = Canvas::blend(&under, &canvas, alpha, None);
        }
        Ok(canvas)
    }

    /// An arrow key takes the pointer to the nearest control that way.
    pub(crate) fn shinsou_log_arrow(&mut self, key: Arrow) -> Option<(i32, i32)> {
        let l = self.shinsou_log().filter(|l| l.anim.is_none())?;
        let (x, y) = self.ui.pointer;
        let centres = self
            .shinsou_log_areas(l.screen.window)
            .iter()
            .filter(|a| self.shinsou_log_on(&l.screen, a.id))
            .map(|a| ((a.left + a.right) / 2, (a.top + a.bottom) / 2))
            .collect::<Vec<_>>();
        let to = centres
            .into_iter()
            .filter_map(|(cx, cy)| {
                let (dx, dy) = (cx - x, cy - y);
                let (along, across) = match key {
                    Arrow::Up => (-dy, dx),
                    Arrow::Down => (dy, dx),
                    Arrow::Left => (-dx, dy),
                    Arrow::Right => (dx, dy),
                };
                (along > 0).then_some((along + 2 * across.abs(), (cx, cy)))
            })
            .min_by_key(|c| c.0)?
            .1;
        self.pointer_move(to.0, to.1);
        Some(to)
    }
}
