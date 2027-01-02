//! シンソウノイズ's backlogs, a full screen of four messages and a window
//! over the game picture with one. The layout is バタフライシーカー's
//! ([`crate::games::butterflyseeker::system::backlog`]) with cells and
//! places of its own; what the controls do is the family's
//! ([`crate::games::apeiria::system::backlog`]). Unlike that game's, the
//! screens scroll no further than the log goes.

use silky_format::area::Area;

use super::Anim;
use crate::canvas::Canvas;
use crate::games::apeiria::system::backlog::{ids, window_ids};
use crate::games::apeiria::system::{menu_ids, LogScreen, STRIP_LOG};
use crate::games::butterflyseeker::system::backlog::Look;
use crate::games::butterflyseeker::window::wrap;
use crate::screens::LogEntry;
use crate::text::TextRenderer;

/// Messages the screens reach: the bar moves 68 of them past the four.
pub(crate) const REACH: usize = STRIP_LOG + 4;

/// The log's text: 27 cells of 30 pixels, in the message's font.
const TEXT_WIDTH: f32 = 27.0 * 30.0;
const CELL: f32 = 30.0;
const SIZE: f32 = 28.0;

pub(crate) const LOOK: Look = Look {
    check_x: 660,
    arrow_x: 596,
    thumb_x: 564,
    name_at: (123.0, 78.0),
    text_at: (123.0, 108.0),
    w_states: 393,
    w_voice_x: 316,
    w_voice_at: Some((52, 520)),
    w_hide: (1308, 230),
    w_arrow_x: 220,
    w_thumb_x: 284,
    w_track: (1280, 50),
    w_name_at: (205.0, 569.0),
    w_text_at: (205.0, 599.0),
    message,
};

/// A message's lines as the log breaks them.
pub(crate) fn lines(text: &str, advance: impl Fn(char) -> f32) -> Vec<String> {
    let (text, _) = silky_vm::split_ruby(text);
    text.split('\n')
        .flat_map(|para| wrap(para, TEXT_WIDTH, &advance))
        .collect()
}

fn message(
    canvas: &mut Canvas,
    tr: &TextRenderer,
    e: &LogEntry,
    name: (f32, f32),
    at: (f32, f32),
    colour: [u8; 4],
) {
    tr.with_fixed_cells(CELL / SIZE, |tr| {
        if let Some(who) = &e.speaker_name {
            tr.draw_dropped(canvas, who, name.0, name.1, SIZE, colour);
        }
        let lines = lines(&e.text, |c| tr.advance(c, SIZE));
        for (k, line) in lines.iter().take(3).enumerate() {
            let y = at.1 + CELL * k as f32;
            tr.draw_dropped(canvas, line, at.0, y, SIZE, colour);
        }
    });
}

/// The layouts, with the window's ids (`backlog01.area`) turned into the
/// family's and the strip's buttons left as they are.
pub(crate) fn window_areas(mut areas: Vec<Area>) -> Vec<Area> {
    use window_ids::*;
    for a in &mut areas {
        a.id = match a.id {
            0 => HIDE,
            256..=258 => a.id,
            512 => TO_FULL,
            768 => LOOP,
            1024 => AUTO_PLAY,
            1280 => VOICE,
            id => id,
        };
    }
    areas
}

/// Whether `id` is one of the strip's buttons rather than the log's.
pub(crate) fn in_strip(id: i32) -> bool {
    id >= menu_ids::CONFIG
}

/// Whether `id` of the full screen is a message's row.
pub(crate) fn is_row(id: i32) -> bool {
    (ids::ROW..ids::CHECK).contains(&id)
}

/// The backlog screen that is up.
pub struct Log {
    pub screen: LogScreen,
    pub anim: Option<Anim>,
}

impl Log {
    pub fn new(window: bool, clock: u64) -> Self {
        let mut screen = LogScreen::new(window, false, clock);
        if !window {
            screen.rows = 4;
        }
        Self {
            screen,
            anim: Some(Anim::Open {
                start: clock,
                strip: true,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_holds_twenty_seven_cells() {
        let text = "あ".repeat(60);
        let lines = lines(&text, |_| CELL);
        let lens: Vec<usize> = lines.iter().map(|l| l.chars().count()).collect();
        assert_eq!(lens, [27, 27, 6]);
    }

    #[test]
    fn the_windows_ids_become_the_familys() {
        let a = |id| Area {
            id,
            left: 0,
            top: 0,
            right: 1,
            bottom: 1,
        };
        let ids: Vec<i32> = window_areas([0, 256, 512, 768, 1024, 1280, 3847].map(a).to_vec())
            .iter()
            .map(|a| a.id)
            .collect();
        use window_ids::*;
        assert_eq!(ids, [HIDE, UP, TO_FULL, LOOP, AUTO_PLAY, VOICE, 3847]);
    }
}
