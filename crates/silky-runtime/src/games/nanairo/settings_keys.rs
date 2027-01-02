//! Where an arrow key takes the pointer on the two settings pages, as the
//! program's four handlers for each page have it. The pointer goes to the
//! middle of an area, or onto the knob of a slider that is on.

use super::keys::Arrow;
use super::saveload;
use super::settings::{ids, Page, Screen, View};

/// An area, or the knob of the slider `.0` at the value `.1`.
enum To {
    Area(i32),
    Knob(i32, i32),
}

use To::{Area, Knob};

/// The id of `sub` in group `g`.
fn at(g: i32, sub: i32) -> i32 {
    (g << 8) | sub
}

const TABS: i32 = 0xf;

impl Screen {
    /// The point the arrow takes the pointer to from `from`.
    pub fn arrow(&self, from: Option<i32>, key: Arrow, v: &View) -> Option<(i32, i32)> {
        let to = match self.page {
            Page::Load | Page::Save => saveload::arrow(from, key).map(Area),
            Page::System => system(self, from, key, v),
            Page::Sound => sound(self, from, key, v),
        }?;
        match to {
            Area(id) => self.rect(id).map(|(l, t, r, b)| ((l + r) / 2, (t + b) / 2)),
            Knob(id, value) => self.rect(id).map(|(l, t, _, _)| (l + 14 + value, t + 14)),
        }
    }
}

fn system(page: &Screen, from: Option<i32>, key: Arrow, v: &View) -> Option<To> {
    let (text, auto, skip) = (v.st.typewriter, v.auto, v.skip);
    // The knobs of the text, auto and skip sliders, and of the colours.
    let speed = |id: i32| Knob(id, page.shown_value(id, v.st));
    let colour = |i: i32| speed(ids::COLOUR + i);
    // The value of one speed under the slider of another: the program's.
    let under = |id: i32, of: i32| Knob(id, page.shown_value(of, v.st));
    let first = Area(ids::TAB_SYSTEM);
    let Some(from) = from else {
        return Some(match key {
            Arrow::Up | Arrow::Left => first,
            Arrow::Down => Area(at(1, 0)),
            Arrow::Right => Area(at(7, 0)),
        });
    };
    let (g, s) = (from >> 8, from & 0xff);
    Some(match key {
        Arrow::Up => match g {
            TABS => match s {
                4 | 5 => Area(at(9, 2)),
                6 => Area(at(9, 5)),
                7 => Area(at(9, 5)),
                _ => return None,
            },
            0 => first,
            1 => Area(0),
            2 => Area(at(1, 0)),
            10 => Area(at(2, 0)),
            3 if s == 0 || text => Area(at(10, 0)),
            3 => first,
            4 if s == 0 => Area(at(3, 0)),
            4 if auto => under(ids::TEXT + 1, ids::AUTO + 1),
            5 if s == 0 => Area(at(4, 0)),
            5 if skip => under(ids::AUTO + 1, ids::SKIP + 1),
            4 | 5 => first,
            6 if s == 0 => Area(at(5, 0)),
            6 => colour(s - 1),
            8 if s == 0 || s == 4 => Area(at(7, 0)),
            8 => Area(at(8, s - 1)),
            9 if s == 0 => Area(at(8, 3)),
            9 if s == 3 => Area(at(8, 7)),
            9 => Area(at(9, s - 1)),
            _ => return None,
        },
        Arrow::Down => match g {
            TABS if s < 4 => Area(0),
            0 => Area(at(1, 0)),
            1 => Area(at(2, 0)),
            2 => Area(at(10, 0)),
            10 => Area(at(3, 0)),
            3 if s == 0 => Area(at(4, 0)),
            3 if text => under(ids::AUTO + 1, ids::SKIP + 1),
            4 if s == 0 => Area(at(5, 0)),
            4 if auto => under(ids::SKIP + 1, ids::AUTO + 1),
            3 | 4 => first,
            5 => colour(0),
            6 if s != 3 => colour(s + 1),
            7 => Area(at(8, 4)),
            8 if s == 3 => Area(at(9, 0)),
            8 if s == 7 => Area(at(9, 4)),
            8 => Area(at(8, s + 1)),
            9 if s == 2 => Area(at(TABS, 4)),
            9 if s == 5 => Area(at(TABS, 6)),
            9 => Area(at(9, s + 1)),
            _ => return None,
        },
        Arrow::Left => match g {
            TABS if s == 4 => colour(3),
            TABS if s != 0 => Area(at(TABS, s - 1)),
            3 if s == 1 && text => Area(at(3, 0)),
            4 if s == 1 && auto => Area(at(4, 0)),
            3 | 4 if s == 1 => first,
            5 if s == 1 && skip => Area(at(5, 0)),
            5 if s == 1 => first,
            7 if s == 0 => Area(0),
            7 => Area(at(7, s - 1)),
            8 if s == 0 => Area(at(10, 0)),
            8 if s == 1 && auto => under(ids::TEXT + 1, ids::AUTO + 1),
            8 if s == 1 => Area(at(3, 0)),
            8 if s == 2 && skip => under(ids::AUTO + 1, ids::SKIP + 1),
            8 if s == 2 => Area(at(4, 0)),
            8 if s == 3 && skip => speed(ids::SKIP + 1),
            8 if s == 3 => Area(at(5, 0)),
            8 => Area(at(8, s - 4)),
            9 if s < 3 => colour(0),
            9 => Area(at(9, s - 3)),
            _ => return None,
        },
        Arrow::Right => match g {
            TABS if s != 3 && s != 7 => Area(at(TABS, s + 1)),
            0..=2 => Area(at(7, 0)),
            10 => Area(at(8, 0)),
            3 if s == 0 && text => speed(ids::TEXT + 1),
            3 if s == 0 => Area(at(8, 1)),
            4 if s == 0 && auto => speed(ids::AUTO + 1),
            4 if s == 0 => Area(at(8, 2)),
            5 if s == 0 && skip => speed(ids::SKIP + 1),
            5 if s == 0 => Area(at(8, 3)),
            3 if s == 1 && text => Area(at(8, 1)),
            4 if s == 1 && auto => Area(at(8, 2)),
            5 if s == 1 && skip => Area(at(8, 3)),
            3..=5 if s == 1 => first,
            6 if s < 3 => Area(at(9, 2)),
            6 => Area(at(TABS, 4)),
            7 if s != 2 => Area(at(7, s + 1)),
            8 if s < 4 => Area(at(8, s + 4)),
            9 if s < 3 => Area(at(9, s + 3)),
            _ => return None,
        },
    })
}

fn sound(page: &Screen, from: Option<i32>, key: Arrow, v: &View) -> Option<To> {
    let st = v.st;
    // Whether row `g` is on: the four volumes, then the speakers.
    let on = |g: i32| match g {
        0 => st.master_on,
        1 => st.music_on,
        2 => st.effects_on,
        3 => st.voice_on,
        4..=13 => st.voice_group_on[(g - 4) as usize],
        _ => false,
    };
    let knob = |g: i32| Knob(at(g, 1), page.shown_value(at(g, 1), st));
    // A row's slider if it is on, else its switch.
    let row = |g: i32| if on(g) { knob(g) } else { Area(at(g, 0)) };
    let first = Area(ids::TAB_SYSTEM);
    // The switch of "a click ends the voice".
    const CLICK: i32 = ids::CLICK_ENDS_VOICE >> 8;
    let Some(from) = from else {
        return Some(match key {
            Arrow::Down => Area(ids::CLICK_ENDS_VOICE),
            _ => first,
        });
    };
    let (g, s) = (from >> 8, from & 0xff);
    // The program also tests two volumes where it means switches (Up from
    // a bottom button, Down from the click switch); at their full value
    // that sends the pointer somewhere odd, which is not copied.
    Some(match key {
        Arrow::Up => match g {
            TABS if s > 3 => Area(at(13, 0)),
            0 if s == 0 => first,
            0 if on(0) => Area(0),
            1..=3 if s == 0 => row(g - 1),
            1..=3 if on(g) => Area(at(g, 0)),
            0..=3 if s == 1 => first,
            CLICK => row(3),
            4 | 5 if s == 1 && on(g) => Area(at(g, 0)),
            4 | 5 if s == 1 => first,
            6..=13 if s != 1 => row(g - 2),
            6..=13 if on(g) => Area(at(g, 0)),
            6..=13 => first,
            _ => return None,
        },
        Arrow::Down => match g {
            TABS if s < 4 => Area(0),
            0..=2 if s == 0 && on(g) => knob(g),
            0..=2 if s == 0 => Area(at(g + 1, 0)),
            0..=2 if on(g) => Area(at(g + 1, 0)),
            3 if s == 0 && on(3) => knob(3),
            3 if s == 0 => Area(ids::CLICK_ENDS_VOICE),
            3 if on(3) => Area(ids::CLICK_ENDS_VOICE),
            0..=3 => first,
            12 | 13 if s == 0 && on(g) => knob(g),
            12 | 13 if s == 0 => Area(at(TABS, 4)),
            12 | 13 if on(g) => Area(at(TABS, 4)),
            12 | 13 => first,
            4..=11 if s == 0 => {
                if on(g) {
                    knob(g)
                } else {
                    Area(at(g + 2, 0))
                }
            }
            4..=11 if on(g) => Area(at(g + 2, 0)),
            4..=11 => first,
            _ => return None,
        },
        Arrow::Left => match g {
            TABS if s == 4 => Area(ids::CLICK_ENDS_VOICE),
            TABS if s != 0 => Area(at(TABS, s - 1)),
            0..=3 if s == 1 && !on(g) => first,
            4 | 6 | 8 | 10 | 12 if s == 1 && !on(g) => first,
            4 | 6 => Area(0),
            8 => Area(at(1, 0)),
            10 => Area(at(2, 0)),
            12 => Area(at(3, 0)),
            5 | 7 | 9 | 11 | 13 if s == 1 && !on(g) => first,
            5 | 7 | 9 | 11 | 13 if s == 1 => row(g - 1),
            5 | 7 | 9 | 11 | 13 => Area(at(g - 1, 0)),
            _ => return None,
        },
        Arrow::Right => match g {
            TABS if s != 3 && s != 7 => Area(at(TABS, s + 1)),
            0..=3 if s == 1 && !on(g) => first,
            0 => Area(at(6, 0)),
            1 => Area(at(8, 0)),
            2 => Area(at(10, 0)),
            3 => Area(at(12, 0)),
            CLICK => Area(at(TABS, 4)),
            4 | 6 | 8 | 10 | 12 if s == 1 && !on(g) => first,
            4 | 6 | 8 | 10 | 12 if s == 1 => row(g + 1),
            4 | 6 | 8 | 10 | 12 => Area(at(g + 1, 0)),
            5 | 7 | 9 | 11 | 13 if s == 1 && !on(g) => first,
            _ => return None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::Settings;

    #[test]
    fn arrows_walk_the_pages() {
        let st = Settings::default();
        let v = View {
            st: &st,
            auto: false,
            skip: false,
            can_load: true,
            can_save: true,
            can_title: true,
            hover: None,
            pressed: None,
            clock: 0,
            text: None,
            program: None,
            records: None,
        };
        let system = Screen::new(Page::System);
        // From nowhere up is the first tab; down from it the first switch.
        assert_eq!(system.arrow(None, Arrow::Up, &v), Some((55, 66)));
        assert_eq!(
            system.arrow(Some(ids::TAB_SYSTEM), Arrow::Down, &v),
            Some((570, 213))
        );
        // Right from the text switch goes onto its slider's knob.
        let knob = system.shown_value(ids::TEXT + 1, &st);
        assert_eq!(
            system.arrow(Some(ids::TEXT), Arrow::Right, &v),
            Some((420 + 14 + knob, 350))
        );
        let sound = Screen::new(Page::Sound);
        assert_eq!(sound.arrow(Some(0), Arrow::Right, &v), Some((811, 269)));
    }
}
