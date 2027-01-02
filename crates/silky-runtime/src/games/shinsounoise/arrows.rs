//! The arrow keys and Enter on シンソウノイズ's screens: an arrow moves the
//! pointer to another control, and Enter clicks where it is.

use crate::games::apeiria::keys::Arrow;
use crate::games::shinsounoise::arrows_data::{self as data, Nav, Table, Var};
use crate::games::shinsounoise::config::{self, ids, Config};
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use crate::screens::Screen;
use crate::session::Session;
use crate::system::Settings;
use crate::ui::Button;

/// What an arrow key does.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Walk {
    /// The CG viewer goes on (`true`) or back.
    pub step: Option<bool>,
    /// Where the pointer goes.
    pub to: Option<(i32, i32)>,
    /// The control there, if it is not a slider's knob.
    pub id: Option<i32>,
}

/// Follows `table` from the control under the pointer (`-1` for none).
/// `value` reads the screen's state, and `place` says where a control or a
/// knob is; a move to one that is not there is passed over.
pub(crate) fn walk(
    table: &Table,
    from: i32,
    key: Arrow,
    value: impl Fn(Var) -> i32,
    place: impl Fn(u16) -> Option<(i32, i32)>,
) -> Walk {
    let rows = table[match key {
        Arrow::Up => 0,
        Arrow::Down => 1,
        Arrow::Left => 2,
        Arrow::Right => 3,
    }];
    let mut walk = Walk::default();
    let Some(row) = rows.iter().find(|row| row.0 == from) else {
        return walk;
    };
    let mut nav = &row.1;
    loop {
        match nav {
            Nav::Go(moves) => {
                for &m in *moves {
                    match m {
                        data::NEXT => walk.step = Some(true),
                        data::PREVIOUS => walk.step = Some(false),
                        _ => {
                            if let Some(to) = place(m) {
                                walk.to = Some(to);
                                walk.id = (m & data::SLIDER == 0).then_some(i32::from(m));
                            }
                        }
                    }
                }
                return walk;
            }
            Nav::On(var, cases, other) => {
                let v = value(*var);
                nav = cases
                    .iter()
                    .find(|c| i32::from(c.0) == v)
                    .map_or(*other, |c| &c.1);
            }
        }
    }
}

/// The knob of a slider of the settings' config page.
fn config_knob(m: u16, st: &Settings) -> Option<(i32, i32)> {
    let (kind, n) = (i32::from(m >> 8 & 0x7f), i32::from(m & 0xff));
    let x = |v: f32, left: i32, width: f32| left + (v.clamp(0.0, 1.0) * width) as i32;
    Some(match kind {
        0..=2 => {
            let v = [st.text_speed, st.skip_speed, st.auto_speed][kind as usize];
            (x(v, 289, 202.0), 189 + 32 * kind)
        }
        8 => {
            let v = match n {
                0..=2 => st.window_color[n as usize],
                _ => 1.0 - st.window_opacity,
            };
            (x(v, 220, 246.0), 551 + 30 * n)
        }
        _ => return None,
    })
}

/// The knob of a volume bar of the sound page.
fn sound_knob(m: u16, st: &Settings) -> Option<(i32, i32)> {
    let (kind, n) = (i32::from(m >> 8 & 0x7f), i32::from(m & 0xff));
    let (channel, y) = match kind {
        0..=3 => (kind as usize, 225 + 110 * kind),
        5 => (4 + n as usize, 314 + 210 * (n / 5)),
        6 => (14, 609),
        _ => return None,
    };
    let (left, width) = config::bar_travel(channel);
    let v = config::channel_volume(st, channel).clamp(0.0, 1.0);
    Some((left + (v * width as f32) as i32, y))
}

impl Session {
    /// An arrow key on the settings, the extras, the phone or the ability
    /// list: the new place of the pointer. `None` with none of them up.
    #[allow(clippy::option_option)]
    pub(crate) fn shinsou_screen_arrow(&mut self, key: Arrow) -> Option<Option<(i32, i32)>> {
        if !self.is_shinsou() || self.play.dialog.is_some() {
            return None;
        }
        let from = match self.ui.hover {
            Some(Button::Screen(id)) => id,
            _ => match self.ui.shinsou_arrow {
                Some((at, id)) if at == self.ui.pointer => id,
                _ => -1,
            },
        };
        let walked = match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(screen))) => match screen {
                ShinsouScreen::Config(s) => self.config_walk(s, from, key),
                ShinsouScreen::Omake(s) => s.arrow(&self.vm, &self.rt.system.settings, from, key),
                ShinsouScreen::Phone(s) => s.arrow(from, key),
                ShinsouScreen::Ability(s) => s.arrow(from, key),
                _ => return None,
            },
            _ => return None,
        };
        if let Some(forward) = walked.step {
            self.step_shinsou_viewer(forward);
        }
        if let Some((x, y)) = walked.to {
            self.pointer_move(x, y);
        }
        self.ui.shinsou_arrow = walked.to.zip(walked.id);
        Some(walked.to)
    }

    fn config_walk(&self, s: &Config, from: i32, key: Arrow) -> Walk {
        let st = &self.rt.system.settings;
        let areas = s.areas(&self.rt.assets);
        let middle = |m: u16| {
            areas
                .iter()
                .find(|a| a.id == i32::from(m))
                .map(|a| ((a.left + a.right) / 2, (a.top + a.bottom) / 2))
        };
        match s.page {
            config::Page::Config => walk(
                &data::CONFIG,
                from,
                key,
                |var| match var {
                    Var::Field(0xa8) => i32::from(st.typewriter),
                    Var::Field(0xb0) => i32::from(self.ui.skip),
                    Var::Field(0xb8) => i32::from(self.ui.auto),
                    Var::Field(0xbc) => i32::from(st.auto_speed > 0.0),
                    _ => 0,
                },
                |m| {
                    if m & data::SLIDER != 0 {
                        config_knob(m, st)
                    } else {
                        middle(m)
                    }
                },
            ),
            config::Page::Sound => walk(
                &data::SOUND,
                from,
                key,
                |var| match var {
                    Var::Field(at @ 0xc4..=0xd0) => {
                        i32::from(config::channel_on(st, usize::from(at - 0xc4) / 4))
                    }
                    Var::Field(0x10c) => i32::from(config::channel_on(st, ids::HEART_CHANNEL)),
                    Var::Field(at @ 0xe4..=0x108) => {
                        i32::from(config::channel_on(st, 4 + usize::from(at - 0xe4) / 4))
                    }
                    Var::Byte(1000) => i32::from(s.hikari_unlocked),
                    _ => 0,
                },
                |m| {
                    if m & data::SLIDER != 0 {
                        sound_knob(m, st)
                    } else {
                        middle(m)
                    }
                },
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::shinsounoise::ability::{AbilityList, TAB_BASE};
    use crate::games::shinsounoise::omake::Omake;
    use crate::games::shinsounoise::phone::PhoneSelect;

    fn vm() -> silky_vm::Vm {
        let mut vm = silky_vm::Vm::new(silky_format::mes::Profile::default());
        vm.bytes.resize(4000, 0);
        vm
    }

    #[test]
    fn arrows_on_the_extras_follow_the_original() {
        let (vm, st) = (vm(), Settings::default());
        // The scene mode: two columns, and the page buttons below.
        let scene = Omake::new(1, 0);
        let go = |from, key| scene.arrow(&vm, &st, from, key).to;
        assert_eq!(go(-1, Arrow::Down), Some((564, 253)));
        assert_eq!(go(0, Arrow::Down), Some((564, 463)));
        assert_eq!(go(2, Arrow::Down), Some((619, 630)));
        // The ending list's first entry has the mode tab on its left.
        let end = Omake::new(3, 0);
        assert_eq!(end.arrow(&vm, &st, 0, Arrow::Left).to, Some((64, 214)));
    }

    #[test]
    fn arrows_on_the_phone_and_the_ability_list() {
        let phone = PhoneSelect::new();
        // Down the seven rows of the first page and round to the first.
        assert_eq!(phone.arrow(261, Arrow::Down).to, Some((640, 356)));
        assert_eq!(phone.arrow(262, Arrow::Down).to, Some((640, 158)));
        let list = AbilityList::new(0);
        assert_eq!(list.arrow(TAB_BASE + 1, Arrow::Up).to, Some((320, 20)));
        assert_eq!(list.arrow(TAB_BASE, Arrow::Up).to, None);
    }

    #[test]
    fn arrows_reach_the_slider_knobs() {
        let st = Settings {
            text_speed: 0.5,
            window_color: [1.0, 0.0, 0.0],
            ..Settings::default()
        };
        assert_eq!(config_knob(data::SLIDER | 0x300, &st), None);
        assert_eq!(config_knob(data::SLIDER, &st), Some((390, 189)));
        assert_eq!(config_knob(data::SLIDER | 0x800, &st), Some((466, 551)));
        assert_eq!(
            sound_knob(data::SLIDER | 0x600, &st).map(|p| p.1),
            Some(609)
        );
    }
}
