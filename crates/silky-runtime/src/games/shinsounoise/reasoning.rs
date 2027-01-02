//! Deduction / reasoning board (`Game.111`) for シンソウノイズ ～受信探偵の事件簿～.
//!
//! Implements the shared board layout and all ten chapters (`chapter` 0–9),
//! including the question-collection IME/word-slot boards in chapters 5 and 6.
//! Active selection is stored in VM globals `g[17]` (group: `0` = question
//! nodes, `1` = right-side reference buttons) and `g[21]` (item index within
//! that group). Picks are returned through `g[13]` (picked item or `-1`),
//! `g[15]` (`0` = シロ, `1` = 保留), `g[16]` (answer result in chapters 5/6),
//! and per-chapter byte flags (plus `b[99]` for list scroll offset).

use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use silky_vm::Vm;

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::screens::Screen;
use crate::text::TextRenderer;
use crate::ui::{Button, Ui};
use crate::Session;

use super::reasoning_data::{
    ANSWER_RECT, CH10_Q3_0, CH10_Q3_1, CH10_Q4_0, CH10_Q4_1, CH10_Q4_2, CH10_Q4_3, CH10_Q5,
    CH1_FLASHBACKS, CH1_HEARTS, CH1_Q1, CH1_Q2A, CH1_Q2B, CH1_Q3, CH2_FLASHBACKS, CH2_HEARTS,
    CH2_Q0, CH2_Q1, CH2_Q2A, CH2_Q2B, CH2_Q3, CH3_EVIDENCE, CH3_FLASHBACKS, CH3_HEARTS, CH3_Q0,
    CH3_Q1, CH3_Q2, CH3_Q3, CH3_Q4, CH3_Q5, CH3_TESTIMONIES, CH4_FLASHBACKS, CH4_HEARTS, CH4_NOTES,
    CH4_Q0, CH4_Q1, CH4_Q2, CH4_Q3A, CH4_Q3B, CH4_Q4_REASONS, CH4_Q4_SUSPECTS, CH5_CRIMES,
    CH5_FLASHBACKS, CH5_HEARTS, CH5_Q0, CH5_Q1, CH5_Q2, CH5_Q3, CH5_Q4, CH6_ANSWER_RECT,
    CH6_ANS_Q2, CH6_ANS_Q3, CH6_ANS_Q4, CH6_ANS_Q5, CH6_ANS_Q6, CH6_CLEAR_RECT, CH6_FLIP_RECT,
    CH6_GIVEUP_RECT, CH6_HINT_RECT, CH6_MODE0_NODES, CH6_MODE1_NODES, CH6_MODE_SWITCH_RECT,
    CH6_NODE_H, CH6_NODE_W, CH6_TEXT_RECT, CH6_WORDS, CH6_WORD_RECTS, CH6_WORD_SEP, CH7_ANS_Q2,
    CH7_ANS_Q3, CH7_ANS_Q4, CH7_ANS_Q7, CH7_NODE7_RECT, CH7_PHONE_CARDS, CH7_PHONE_RECT,
    CH7_PREFILL_Q7, CH7_Q2_HINTS, CH7_SMS_HINT, CH8_FLASHBACKS, CH8_HEARTS, CH8_Q0, CH8_Q1, CH8_Q2,
    CH9_EVIDENCE, CH9_FLASHBACKS, CH9_HEARTS, CH9_Q0, CH9_Q1A, CH9_Q1B, CH9_Q2, GRID_A, GRID_B,
    GRID_C, GRID_ORIGIN_X, GRID_ORIGIN_Y,
};

const NODE_W: u32 = 84;
const NODE_H: u32 = 44;
const NODE_SY0: u32 = 193;

const RIGHT_BTN_X: i32 = 1038;
const RIGHT_BTN_W: u32 = 212;
const RIGHT_BTN_H: u32 = 48;

/// `(control_id, sprite_col, top_y, exits_to_script)`
const RIGHT_BTNS_CH1: [(i32, u32, i32, bool); 3] = [
    (0x100, 0, 117, false),
    (0x101, 1, 167, false),
    (0x103, 3, 217, false),
];
const RIGHT_BTNS_CH2: [(i32, u32, i32, bool); 3] = RIGHT_BTNS_CH1;
const RIGHT_BTNS_CH3: [(i32, u32, i32, bool); 5] = [
    (0x100, 0, 117, false),
    (0x101, 1, 167, false),
    (0x102, 2, 217, false),
    (0x104, 4, 267, false),
    (0x103, 3, 317, false),
];
const RIGHT_BTNS_CH4: [(i32, u32, i32, bool); 6] = [
    (0x100, 0, 117, false),
    (0x101, 1, 167, true),
    (0x102, 2, 217, true),
    (0x103, 3, 267, false),
    (0x104, 4, 317, false),
    (0x105, 5, 367, false),
];

const RIGHT_BTNS_CH5: [(i32, u32, i32, bool); 3] = [
    (0x100, 0, 117, false),
    (0x101, 1, 167, false),
    (0x102, 2, 217, false),
];
const RIGHT_BTNS_CH8: [(i32, u32, i32, bool); 3] = [
    (0x100, 0, 117, false),
    (0x101, 1, 167, false),
    (0x102, 2, 217, true),
];
const RIGHT_BTNS_CH9: [(i32, u32, i32, bool); 4] = [
    (0x100, 0, 117, false),
    (0x101, 1, 167, false),
    (0x102, 2, 217, false),
    (0x103, 3, 267, true),
];

const CH1_NODES: [usize; 4] = [0, 1, 3, 8];
const CH2_NODES: [usize; 4] = [0, 1, 5, 8];
const CH3_NODES: [usize; 6] = [0, 3, 6, 1, 11, 14];
const CH4_NODES: [usize; 5] = [0, 3, 6, 1, 11];
const CH5_NODES: [usize; 5] = [0, 2, 1, 5, 8];
const CH8_NODES: [usize; 3] = [2, 5, 8];
const CH9_NODES: [usize; 6] = [2, 5, 8, 9, 10, 14];

const CHOICE_VISIBLE: usize = 5;
const CARD_VISIBLE: usize = 2;

/// Frames the first board's parts take to fade in (`Game.111.11` to `13`).
const FADE_FRAMES: u64 = 32;
const FRAME_MS: u64 = 16;
pub(crate) const FADE_MS: u32 = (FADE_FRAMES * FRAME_MS) as u32;

/// The first board's connector lines: length along, left, top and the 8 by 8
/// tile of the sheet they are laid from, in the line layer.
const LINE_LAYER: (i32, i32) = (37, 174);
const LINES: [((i32, i32), (u32, u32), (u32, u32)); 7] = [
    ((59, 65), (8, 50), (520, 557)),
    ((186, 65), (8, 156), (580, 557)),
    ((167, 221), (19, 8), (528, 598)),
    ((186, 221), (8, 8), (580, 598)),
    ((59, 155), (8, 66), (520, 557)),
    ((59, 221), (28, 8), (528, 598)),
    ((59, 221), (8, 8), (520, 598)),
];

/// A part of the first board that a script brings in on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The nodes and the lines between them (`Game.111.13`).
    Tree,
    /// What the first node asks (`Game.111.11`).
    Choices,
    /// The buttons on the right (`Game.111.12`).
    Buttons,
}

/// The variables a board draws from, as it was last drawn.
#[derive(Clone, Debug)]
pub struct Shown {
    bytes: Vec<u8>,
    g: Vec<silky_vm::Value>,
}

/// Persistent state of the active `Game.111` reasoning board.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ReasoningState {
    pub chapter: i32,
    pub visible: bool,
    pub scroll: usize,
    #[serde(skip)]
    pub preedit: String,
    /// Parts of the first board not brought in yet.
    #[serde(default)]
    pub hidden_tree: bool,
    #[serde(default)]
    pub hidden_choices: bool,
    #[serde(default)]
    pub hidden_buttons: bool,
    /// The first board shows what `Game.111.11` to `13` put up, without
    /// the selection, until it is drawn again.
    #[serde(default)]
    pub preview: bool,
    /// The variables the board was last drawn from: under the messages it
    /// stays as it was, whatever the script has changed since.
    #[serde(skip)]
    pub shown: Option<Shown>,
    /// The control whose press ended the input: it stays lit until the
    /// input starts again.
    #[serde(skip)]
    pub pressed: Option<i32>,
    /// The blinking nodes of `Game.111.10` and how long they have.
    #[serde(skip)]
    pub pulse: Option<(i32, u64)>,
    /// The part fading in and how long it has.
    #[serde(skip)]
    pub fade: Option<(Part, u64)>,
    /// Time of the node markers' loop.
    #[serde(skip)]
    pub marker_ms: u64,
}

impl ReasoningState {
    pub fn new(chapter: i32) -> Self {
        Self {
            chapter,
            visible: true,
            scroll: 0,
            preedit: String::new(),
            hidden_tree: chapter == 0,
            hidden_choices: chapter == 0,
            hidden_buttons: chapter == 0,
            preview: false,
            shown: None,
            pressed: None,
            pulse: None,
            fade: None,
            marker_ms: 0,
        }
    }

    /// Notes what the board is drawn from: when it comes up, when its
    /// input ends and when a question turns solved.
    pub fn keep(&mut self, vm: &Vm) {
        self.pressed = None;
        self.shown = Some(Shown {
            bytes: vm.bytes.clone(),
            g: vm.g.clone(),
        });
    }

    /// [`ReasoningState::press`] from the input, noting what stays on the
    /// screen when it ends.
    fn press_input(&mut self, vm: &mut Vm, id: i32) -> bool {
        let open = vm.var_g(21);
        let exit = self.press(vm, id);
        if exit {
            self.keep(vm);
            self.pressed = Some(id);
            // Giving up on the seventh board leaves the open question up,
            // though the script is told 9.
            if let (6, 0x700, Some(shown)) = (self.chapter, id, &mut self.shown) {
                if let Some(v) = shown.g.get_mut(21) {
                    *v = open;
                }
            }
        }
        exit
    }

    /// Those variables as a machine to draw from; `None` for a board not
    /// drawn since it was loaded.
    pub fn shown_vm(&self) -> Option<Vm> {
        let shown = self.shown.as_ref()?;
        let mut vm = Vm::new(silky_format::mes::Profile::default());
        vm.bytes = shown.bytes.clone();
        vm.g = shown.g.clone();
        Some(vm)
    }

    /// Brings in a part of the first board.
    pub fn reveal(&mut self, part: Part) {
        match part {
            Part::Tree => self.hidden_tree = false,
            Part::Choices => {
                self.hidden_choices = false;
                self.pulse = None;
            }
            Part::Buttons => self.hidden_buttons = false,
        }
        self.preview = true;
        self.fade = Some((part, 0));
    }

    /// Shows the whole board as its selection has it.
    pub fn reveal_all(&mut self) {
        (self.hidden_tree, self.hidden_choices, self.hidden_buttons) = (false, false, false);
        self.preview = false;
        self.fade = None;
    }

    /// Steps the first board's fades, blinking and markers; true when it
    /// has to be drawn again.
    pub fn advance(&mut self, ms: u64) -> bool {
        if self.chapter != 0 || !self.visible {
            return false;
        }
        let before = (self.marker_ms / 160, self.pulse.map(|(_, t)| t / 320));
        self.marker_ms += ms;
        if let Some((_, t)) = &mut self.pulse {
            *t += ms;
        }
        let fading = self.fade.is_some();
        if let Some((_, t)) = &mut self.fade {
            *t += ms;
            if *t >= FADE_MS as u64 {
                self.fade = None;
            }
        }
        let after = (self.marker_ms / 160, self.pulse.map(|(_, t)| t / 320));
        fading || before.1 != after.1 || (!self.hidden_tree && before.0 != after.0)
    }

    /// The row of a node's picture while `Game.111.10` blinks it.
    fn pulse_row(&self, node: usize) -> Option<u32> {
        let (which, ms) = self.pulse?;
        let (blinks, start) = match which {
            0 => (node < 2, 0),
            1 => (node >= 2, 3),
            _ => (node == 0, 0),
        };
        let f = (ms / FRAME_MS) % 40;
        blinks.then_some(((f / 20 + start) & 3) as u32)
    }

    /// Mixes what was just drawn in at the strength of the fade of `part`.
    fn fade_in(&self, canvas: &mut Canvas, before: Option<Canvas>, part: Part) {
        let Some((fading, ms)) = self.fade else {
            return;
        };
        if let Some(before) = before.filter(|_| fading == part) {
            let t = (ms / FRAME_MS) as f32 / FADE_FRAMES as f32;
            *canvas = Canvas::blend_edge(&before, canvas, t, None, 255.0);
        }
    }

    fn before_fade(&self, canvas: &Canvas, part: Part) -> Option<Canvas> {
        self.fade
            .filter(|&(p, _)| p == part)
            .map(|_| canvas.clone())
    }

    pub fn supported(&self) -> bool {
        matches!(self.chapter, 0..=9)
    }

    /// Whether the active board currently accepts IME / keyboard text input.
    pub fn wants_text(&self, vm: &Vm) -> bool {
        if vm.var_b(10) != 0 {
            return false;
        }
        let n = vm.var_g(21).int();
        match self.chapter {
            5 => (2..=6).contains(&n) && !ch6_is_solved(vm, n),
            6 => (2..=7).contains(&n),
            _ => false,
        }
    }

    /// Applies typed/committed text (or Backspace `\u{8}`) to the active
    /// question-collection text field, capped at 20 Shift-JIS byte columns.
    pub fn type_text(&mut self, vm: &mut Vm, text: &str) -> bool {
        if !self.wants_text(vm) {
            return false;
        }
        let slot = (vm.var_g(21).int() - 2) as usize;
        let orig = vm_str(vm, slot);
        let mut cur = orig.to_string();
        for c in text.chars() {
            if c == '\u{8}' {
                cur.pop();
            } else if c.is_control() {
                continue;
            } else if sjis_byte_len(&cur) + sjis_char_len(c) <= 20 {
                cur.push(c);
            }
        }
        if cur != orig {
            vm.set_g(slot, cur.as_str());
            true
        } else {
            false
        }
    }

    /// Updates the live IME composition string drawn after the committed text.
    pub fn set_preedit(&mut self, text: &str) -> bool {
        if self.preedit != text {
            self.preedit = text.to_string();
            true
        } else {
            false
        }
    }

    fn node_count(&self) -> usize {
        match self.chapter {
            0 | 1 => 4,
            2 | 8 | 9 => 6,
            3 | 4 => 5,
            7 => 3,
            _ => 0,
        }
    }

    fn node_pos(&self, i: usize) -> (i32, i32) {
        let (dx, dy) = match self.chapter {
            0 => GRID_A[CH1_NODES[i]],
            1 => GRID_A[CH2_NODES[i]],
            2 => GRID_B[CH3_NODES[i]],
            3 => GRID_C[CH4_NODES[i]],
            4 => GRID_B[CH5_NODES[i]],
            7 => GRID_B[CH8_NODES[i]],
            8 | 9 => GRID_B[CH9_NODES[i]],
            _ => (0, 0),
        };
        (GRID_ORIGIN_X + dx, GRID_ORIGIN_Y + dy)
    }

    fn right_buttons(&self) -> &[(i32, u32, i32, bool)] {
        match self.chapter {
            0 => &RIGHT_BTNS_CH1,
            1 => &RIGHT_BTNS_CH2,
            2 => &RIGHT_BTNS_CH3,
            3 => &RIGHT_BTNS_CH4,
            4 => &RIGHT_BTNS_CH5,
            7 => &RIGHT_BTNS_CH8,
            8 | 9 => &RIGHT_BTNS_CH9,
            _ => &[],
        }
    }

    fn node_unlocked(&self, vm: &Vm, i: usize) -> bool {
        match self.chapter {
            0 => match i {
                0 | 1 => true,
                2 => vm.var_b(29) != 0,
                3 => vm.var_b(39) != 0 && vm.var_b(49) != 0,
                _ => false,
            },
            1 => match i {
                0 | 1 => true,
                2 => vm.var_b(11) == 4 && vm.var_b(31) == 3,
                3 => vm.var_b(51) == 1,
                _ => false,
            },
            2 => match i {
                0 | 3 => true,
                1 => vm.var_b(11) != 0,
                2 => vm.var_b(21) != 0,
                4 => vm.var_b(31) == 1 && vm.var_b(41) == 1,
                5 => vm.var_b(51) == 1,
                _ => false,
            },
            3 => match i {
                0 | 3 => true,
                1 => vm.var_b(11) == 1,
                2 => vm.var_b(21) == 1,
                4 => vm.var_b(31) == 1 && vm.var_b(41) == 1,
                _ => false,
            },
            4 => match i {
                0..=2 => true,
                3 => vm.var_b(12) != 0 && vm.var_b(32) != 0 && vm.var_b(62) != 0,
                4 => vm.var_b(14) != 0,
                _ => false,
            },
            7 => match i {
                0 => true,
                1 => vm.var_b(11) != 0,
                2 => vm.var_b(21) != 0,
                _ => false,
            },
            8 | 9 => match i {
                0 | 3 | 4 => true,
                1 => vm.var_b(10) == 1,
                2 => vm.var_b(11) == 1,
                5 => vm.var_b(13) == 1 && vm.var_b(14) == 1,
                _ => false,
            },
            _ => false,
        }
    }

    fn node_solved(&self, vm: &Vm, i: usize) -> bool {
        match self.chapter {
            0 => match i {
                0 => vm.var_b(29) != 0,
                1 => vm.var_b(39) != 0,
                2 => vm.var_b(49) != 0,
                _ => false,
            },
            1 => match i {
                0 => vm.var_b(11) == 4,
                1 => vm.var_b(31) == 3,
                2 => vm.var_b(51) == 1,
                _ => false,
            },
            2 => match i {
                0 => vm.var_b(11) == 1,
                1 => vm.var_b(21) == 1,
                2 => vm.var_b(31) == 1,
                3 => vm.var_b(41) == 1,
                4 => vm.var_b(51) == 1,
                _ => false,
            },
            3 => match i {
                0 => vm.var_b(11) == 1,
                1 => vm.var_b(21) == 1,
                2 => vm.var_b(31) == 1,
                3 => vm.var_b(41) == 1,
                _ => false,
            },
            4 => match i {
                0 => vm.var_b(12) != 0,
                1 => vm.var_b(32) != 0,
                2 => vm.var_b(62) != 0,
                3 => vm.var_b(14) != 0,
                _ => false,
            },
            7 => match i {
                0 => vm.var_b(11) == 1,
                1 => vm.var_b(21) == 1,
                _ => false,
            },
            8 | 9 => match i {
                0 => vm.var_b(10) == 1,
                1 => vm.var_b(11) == 1,
                2 => vm.var_b(12) == 1,
                3 => vm.var_b(13) == 1,
                4 => vm.var_b(14) == 1,
                _ => false,
            },
            _ => false,
        }
    }

    /// Returns `(total_items, visible_count, is_card_list)` for the active panel.
    fn scroll_info(&self, vm: &Vm) -> (usize, usize, bool) {
        let group = vm.var_g(17).int();
        let item = vm.var_g(21).int();
        match (self.chapter, group, item) {
            // Card lists (2 visible per page).
            (0, 1, 1) => (CH1_HEARTS.len(), CARD_VISIBLE, true),
            (0, 1, 3) => (CH1_FLASHBACKS.len(), CARD_VISIBLE, true),
            (1, 1, 1) => (CH2_HEARTS.len(), CARD_VISIBLE, true),
            (1, 1, 3) => (CH2_FLASHBACKS.len(), CARD_VISIBLE, true),
            (2, 1, 1) => (CH3_HEARTS.len(), CARD_VISIBLE, true),
            (2, 1, 2) => (CH3_TESTIMONIES.len(), CARD_VISIBLE, true),
            (2, 1, 3) => (CH3_FLASHBACKS.len(), CARD_VISIBLE, true),
            (2, 1, 4) => (CH3_EVIDENCE.len(), CARD_VISIBLE, true),
            (3, 1, 3) => (CH4_HEARTS.len(), CARD_VISIBLE, true),
            (3, 1, 4) => (CH4_FLASHBACKS.len(), CARD_VISIBLE, true),
            (3, 1, 5) => (CH4_NOTES.len(), CARD_VISIBLE, true),
            (4, 1, 0) => (CH5_HEARTS.len(), CARD_VISIBLE, true),
            (4, 1, 1) => (CH5_CRIMES.len(), CARD_VISIBLE, true),
            (4, 1, 2) => (CH5_FLASHBACKS.len(), CARD_VISIBLE, true),
            (7, 1, 0) => (CH8_HEARTS.len(), CARD_VISIBLE, true),
            (7, 1, 1) => (CH8_FLASHBACKS.len(), CARD_VISIBLE, true),
            (8 | 9, 1, 0) => (CH9_HEARTS.len(), CARD_VISIBLE, true),
            (8 | 9, 1, 1) => (CH9_EVIDENCE.len(), CARD_VISIBLE, true),
            (8 | 9, 1, 2) => (CH9_FLASHBACKS.len(), CARD_VISIBLE, true),
            // Scrollable choice lists (5 visible per page).
            (2, 0, 5) => (CH3_Q5.len(), CHOICE_VISIBLE, false),
            (3, 0, 3) if vm.var_b(42) == 0 => (CH4_Q3A.len(), CHOICE_VISIBLE, false),
            (4, 0, 4) => (CH5_Q4.len(), CHOICE_VISIBLE, false),
            (4, 0, 0) if vm.var_b(10) == 1 => (CH5_Q0[1].len(), CHOICE_VISIBLE, false),
            (4, 0, 1) if vm.var_b(30) == 1 => (CH5_Q1[1].len(), CHOICE_VISIBLE, false),
            (4, 0, 2) => (CH5_Q2.len(), CHOICE_VISIBLE, false),
            (7, 0, 0) => (CH8_Q0.len(), CHOICE_VISIBLE, false),
            (7, 0, 1) => (CH8_Q1.len(), CHOICE_VISIBLE, false),
            (7, 0, 2) => (CH8_Q2.len(), CHOICE_VISIBLE, false),
            (9, 0, 3) => (Self::ch10_opts(vm, 3).0.len(), CHOICE_VISIBLE, false),
            (9, 0, 4) => (Self::ch10_opts(vm, 4).0.len(), CHOICE_VISIBLE, false),
            (9, 0, 5) => (CH10_Q5.len(), CHOICE_VISIBLE, false),
            _ => (0, 0, false),
        }
    }

    fn q2_selected_count(vm: &Vm) -> usize {
        (0..5).filter(|&k| vm.var_b(30 + k) == 2).count()
    }

    fn ch3_q5_count(vm: &Vm) -> usize {
        (0..CH3_Q5.len()).filter(|&k| vm.var_b(80 + k) == 1).count()
    }

    fn ch4_q4_selected(vm: &Vm) -> Option<usize> {
        (0..CH4_Q4_REASONS.len()).find(|&k| vm.var_b(75 + k) == 2)
    }

    /// Single-choice slice and flag base for ch1 (chapter 1) nodes 0, 1, 3.
    fn ch2_single(vm: &Vm, item: i32) -> Option<(&'static [&'static str], usize, usize)> {
        match item {
            0 => {
                let s = vm.var_b(11) as usize;
                CH2_Q0.get(s).map(|&opts| (opts, 20, s))
            }
            1 => {
                let s = vm.var_b(31) as usize;
                CH2_Q1.get(s).map(|&opts| (opts, 40, s + 4))
            }
            3 => {
                let s = vm.var_b(61) as usize;
                CH2_Q3.get(s).map(|&opts| (opts, 70, s + 10))
            }
            _ => None,
        }
    }

    /// Single-choice slice and flag base for ch2 (chapter 2) nodes 0..=4.
    fn ch3_single(item: i32) -> Option<(&'static [&'static str], usize)> {
        match item {
            0 => Some((&CH3_Q0, 15)),
            1 => Some((&CH3_Q1, 25)),
            2 => Some((&CH3_Q2, 35)),
            3 => Some((&CH3_Q3, 45)),
            4 => Some((&CH3_Q4, 55)),
            _ => None,
        }
    }

    /// Single-choice slice and flag base for ch3 (chapter 3) nodes 0..=3.
    fn ch4_single(vm: &Vm, item: i32) -> Option<(&'static [&'static str], usize, usize)> {
        match item {
            0 => Some((&CH4_Q0, 15, 0)),
            1 => Some((&CH4_Q1, 25, 1)),
            2 => Some((&CH4_Q2, 35, 2)),
            3 if vm.var_b(42) == 0 => Some((&CH4_Q3A, 50, 3)),
            3 => Some((&CH4_Q3B, 60, 4)),
            _ => None,
        }
    }

    fn ch5_single(vm: &Vm, item: i32) -> Option<(&'static [&'static str], usize)> {
        match item {
            0 if vm.var_b(10) == 0 => Some((CH5_Q0[0], 20)),
            1 if vm.var_b(30) == 0 => Some((CH5_Q1[0], 40)),
            3 => Some((&CH5_Q3, 17)),
            4 => Some((&CH5_Q4, 85)),
            _ => None,
        }
    }

    fn ch5_multi(vm: &Vm, item: i32) -> Option<(&'static [&'static str], usize)> {
        match item {
            0 if vm.var_b(10) == 1 => Some((CH5_Q0[1], 20)),
            1 if vm.var_b(30) == 1 => Some((CH5_Q1[1], 40)),
            2 => Some((&CH5_Q2, 70)),
            _ => None,
        }
    }

    fn ch8_single(item: i32) -> Option<(&'static [&'static str], usize)> {
        match item {
            0 => Some((&CH8_Q0, 12)),
            1 => Some((&CH8_Q1, 30)),
            2 => Some((&CH8_Q2, 42)),
            _ => None,
        }
    }

    fn ch10_opts(vm: &Vm, item: i32) -> (&'static [&'static str], usize, usize) {
        match item {
            3 => match vm.var_b(21) {
                0 => (&CH10_Q3_0, 30, 4),
                _ => (&CH10_Q3_1, 30, 10),
            },
            4 => match vm.var_b(23) {
                0 => (&CH10_Q4_0, 50, 5),
                1 => (&CH10_Q4_1, 50, 6),
                2 => (&CH10_Q4_2, 50, 7),
                _ => (&CH10_Q4_3, 50, 8),
            },
            _ => (&CH10_Q5, 70, 9),
        }
    }

    fn ch9_q1_count(vm: &Vm) -> usize {
        (0..9).filter(|&k| vm.var_b(40 + k) == 1).count()
    }

    fn answer_hit(x: i32, y: i32) -> bool {
        let (l, t, r, b) = ANSWER_RECT;
        (l..r).contains(&x) && (t..b).contains(&y)
    }

    /// Hit-tests `(x, y)` against the active reasoning board.
    pub fn hit(&self, vm: &Vm, x: i32, y: i32) -> Option<i32> {
        if !self.supported() {
            return None;
        }
        if matches!(self.chapter, 5 | 6) {
            return self.hit_ch67(vm, x, y);
        }
        // Left question nodes.
        for i in 0..self.node_count() {
            if !self.node_unlocked(vm, i) {
                continue;
            }
            let (nx, ny) = self.node_pos(i);
            if x >= nx && x < nx + NODE_W as i32 && y >= ny && y < ny + NODE_H as i32 {
                return Some(i as i32);
            }
        }
        // Right reference buttons.
        for &(id, _, top, _) in self.right_buttons() {
            if (1062..1250).contains(&x) && (top..top + RIGHT_BTN_H as i32).contains(&y) {
                return Some(id);
            }
        }
        let group = vm.var_g(17).int();
        let item = vm.var_g(21).int();
        // Scrollable card lists.
        let (len, vis, is_card) = self.scroll_info(vm);
        if is_card && len > 0 {
            if self.scroll > 0 && (996..1020).contains(&x) && (114..138).contains(&y) {
                return Some(0x400);
            }
            if self.scroll + vis < len && (996..1020).contains(&x) && (440..464).contains(&y) {
                return Some(0x401);
            }
            let base = match (self.chapter, item) {
                (0 | 1, 1) => 0x500,
                (0 | 1, 3) => 0x700,
                (2, 1) => 0x500,
                (2, 2) => 0x600,
                (2, 3) => 0x700,
                (2, 4) => 0x800,
                (3, 3) => 0x500,
                (3, 4) => 0x600,
                (3, 5) => 0x700,
                (4, 0) | (7, 0) | (8 | 9, 0) => 0x500,
                (4, 1) | (7, 1) | (8 | 9, 1) => 0x600,
                (4, 2) | (8 | 9, 2) => 0x700,
                _ => return None,
            };
            let count = len.saturating_sub(self.scroll).min(vis);
            for k in 0..count {
                let top = 152 + k as i32 * 146;
                if (354..967).contains(&x) && (top..top + 136).contains(&y) {
                    return Some(base + k as i32);
                }
            }
            return None;
        }
        if group != 0 {
            return None;
        }
        match self.chapter {
            0 => match item {
                0 => {
                    for i in 0..CH1_Q1.len() {
                        if vm.var_b(20 + i) == 3 {
                            continue;
                        }
                        let top = 176 + i as i32 * 50;
                        if (348..994).contains(&x) && (top..top + 44).contains(&y) {
                            return Some(0xa00 + i as i32);
                        }
                    }
                }
                1 => {
                    for i in 0..CH1_Q2A.len() {
                        if vm.var_b(30 + i) == 3 {
                            continue;
                        }
                        let top = 156 + i as i32 * 50;
                        if (369..1015).contains(&x) && (top..top + 44).contains(&y) {
                            return Some(0xf00 + i as i32);
                        }
                    }
                    for j in 0..CH1_Q2B.len() {
                        if vm.var_b(32 + j) == 3 {
                            continue;
                        }
                        let top = 255 + j as i32 * 46;
                        if (369..1015).contains(&x) && (top..top + 44).contains(&y) {
                            return Some(0xf02 + j as i32);
                        }
                    }
                    if Self::q2_selected_count(vm) == 2
                        && (912..1019).contains(&x)
                        && (389..500).contains(&y)
                    {
                        return Some(0x1000);
                    }
                }
                2 => {
                    for i in 0..CH1_Q3.len() {
                        let v = vm.var_b(40 + i);
                        let s_state = v % 10;
                        let h_state = v / 10;
                        if s_state == 1 || h_state == 1 {
                            continue;
                        }
                        let ry = 139 + i as i32 * 50;
                        if (ry..ry + 43).contains(&y) {
                            if s_state != 3 && (830..910).contains(&x) {
                                return Some(0xb00 + i as i32);
                            }
                            if h_state != 3 && (910..990).contains(&x) {
                                return Some(0xc00 + i as i32);
                            }
                        }
                    }
                }
                3 => {
                    if vm.var_b(50) != 3 && (416..626).contains(&x) && (170..380).contains(&y) {
                        return Some(0xe00);
                    }
                    if vm.var_b(51) != 3 && (726..936).contains(&x) && (170..380).contains(&y) {
                        return Some(0xe01);
                    }
                }
                _ => {}
            },
            1 => match item {
                0 | 1 | 3 => {
                    if let Some((opts, base, _)) = Self::ch2_single(vm, item) {
                        for i in 0..opts.len() {
                            if vm.var_b(base + i) == 3 {
                                continue;
                            }
                            let top = 176 + i as i32 * 50;
                            if (348..994).contains(&x) && (top..top + 44).contains(&y) {
                                return Some(0xa00 + i as i32);
                            }
                        }
                    }
                }
                2 => {
                    if vm.var_b(52) != 255 && vm.var_b(53) != 255 && Self::answer_hit(x, y) {
                        return Some(0x1000);
                    }
                    // Two radio groups: 0xf01..=0xf03 (b[52]) and 0xf05..=0xf08 (b[53]).
                    for i in 0..CH2_Q2A.len() {
                        let top = 156 + i as i32 * 44;
                        if (348..994).contains(&x) && (top..top + 40).contains(&y) {
                            return Some(0xf01 + i as i32);
                        }
                    }
                    for j in 0..CH2_Q2B.len() {
                        let top = 300 + j as i32 * 44;
                        let right = if top + 40 > ANSWER_RECT.1 {
                            ANSWER_RECT.0
                        } else {
                            994
                        };
                        if (348..right).contains(&x) && (top..top + 40).contains(&y) {
                            return Some(0xf05 + j as i32);
                        }
                    }
                }
                _ => {}
            },
            2 => match item {
                0..=4 => {
                    if let Some((opts, base)) = Self::ch3_single(item) {
                        for i in 0..opts.len() {
                            if vm.var_b(base + i) == 3 {
                                continue;
                            }
                            let top = 176 + i as i32 * 50;
                            if (348..994).contains(&x) && (top..top + 44).contains(&y) {
                                return Some(0xa00 + i as i32);
                            }
                        }
                    }
                }
                5 => {
                    if self.scroll > 0 && (996..1020).contains(&x) && (114..138).contains(&y) {
                        return Some(0x400);
                    }
                    if self.scroll + CHOICE_VISIBLE < CH3_Q5.len()
                        && (996..1020).contains(&x)
                        && (440..464).contains(&y)
                    {
                        return Some(0x401);
                    }
                    let count = CH3_Q5.len().saturating_sub(self.scroll).min(CHOICE_VISIBLE);
                    for k in 0..count {
                        let top = 156 + k as i32 * 48;
                        if (348..994).contains(&x) && (top..top + 44).contains(&y) {
                            return Some(0xf00 + (self.scroll + k) as i32);
                        }
                    }
                    if Self::ch3_q5_count(vm) == 3 && Self::answer_hit(x, y) {
                        return Some(0x1000);
                    }
                }
                _ => {}
            },
            3 => match item {
                0..=3 => {
                    if let Some((opts, base, _)) = Self::ch4_single(vm, item) {
                        let scrollable = item == 3 && vm.var_b(42) == 0;
                        if scrollable {
                            if self.scroll > 0
                                && (996..1020).contains(&x)
                                && (114..138).contains(&y)
                            {
                                return Some(0x400);
                            }
                            if self.scroll + CHOICE_VISIBLE < opts.len()
                                && (996..1020).contains(&x)
                                && (440..464).contains(&y)
                            {
                                return Some(0x401);
                            }
                        }
                        let start = if scrollable { self.scroll } else { 0 };
                        let vis = if scrollable {
                            CHOICE_VISIBLE
                        } else {
                            opts.len()
                        };
                        let count = opts.len().saturating_sub(start).min(vis);
                        for k in 0..count {
                            let idx = start + k;
                            if vm.var_b(base + idx) == 3 {
                                continue;
                            }
                            let top = 176 + k as i32 * 50;
                            if (348..994).contains(&x) && (top..top + 44).contains(&y) {
                                return Some(0xa00 + idx as i32);
                            }
                        }
                    }
                }
                4 => {
                    if vm.var_b(72) == 0 {
                        let ry = 144;
                        if (ry..ry + 43).contains(&y) {
                            if vm.var_b(73) != 3 && (830..910).contains(&x) {
                                return Some(0xb00);
                            }
                            if vm.var_b(74) != 3 && (910..990).contains(&x) {
                                return Some(0xc00);
                            }
                        }
                        if (vm.var_b(73) == 2 || vm.var_b(74) == 2) && Self::answer_hit(x, y) {
                            return Some(0x1000);
                        }
                    } else {
                        for k in 0..CH4_Q4_REASONS.len() {
                            let top = 244 + k as i32 * 50;
                            if (348..994).contains(&x) && (top..top + 44).contains(&y) {
                                return Some(0x1102 + k as i32);
                            }
                        }
                        if Self::ch4_q4_selected(vm).is_some() && Self::answer_hit(x, y) {
                            return Some(0x1000);
                        }
                    }
                }
                _ => {}
            },
            4 => {
                if let Some((opts, base)) = Self::ch5_single(vm, item) {
                    let scrollable = item == 4;
                    if scrollable {
                        if self.scroll > 0 && (996..1020).contains(&x) && (114..138).contains(&y) {
                            return Some(0x400);
                        }
                        if self.scroll + CHOICE_VISIBLE < opts.len()
                            && (996..1020).contains(&x)
                            && (440..464).contains(&y)
                        {
                            return Some(0x401);
                        }
                    }
                    let start = if scrollable { self.scroll } else { 0 };
                    let vis = if scrollable {
                        CHOICE_VISIBLE
                    } else {
                        opts.len()
                    };
                    let count = opts.len().saturating_sub(start).min(vis);
                    for k in 0..count {
                        let idx = start + k;
                        if vm.var_b(base + idx) == 3 {
                            continue;
                        }
                        let top = 176 + k as i32 * 50;
                        if (348..994).contains(&x) && (top..top + 44).contains(&y) {
                            return Some(0xa00 + idx as i32);
                        }
                    }
                } else if let Some((opts, _)) = Self::ch5_multi(vm, item) {
                    if Self::answer_hit(x, y) {
                        return Some(0x1000);
                    }
                    if self.scroll > 0 && (996..1020).contains(&x) && (114..138).contains(&y) {
                        return Some(0x400);
                    }
                    if self.scroll + CHOICE_VISIBLE < opts.len()
                        && (996..1020).contains(&x)
                        && (440..464).contains(&y)
                    {
                        return Some(0x401);
                    }
                    let count = opts.len().saturating_sub(self.scroll).min(CHOICE_VISIBLE);
                    for k in 0..count {
                        let idx = self.scroll + k;
                        let top = 156 + k as i32 * 48;
                        let right = if top + 44 > ANSWER_RECT.1 {
                            ANSWER_RECT.0
                        } else {
                            994
                        };
                        if (348..right).contains(&x) && (top..top + 44).contains(&y) {
                            return Some(0xf00 + idx as i32);
                        }
                    }
                }
            }
            7 => {
                if let Some((opts, base)) = Self::ch8_single(item) {
                    if self.scroll > 0 && (996..1020).contains(&x) && (114..138).contains(&y) {
                        return Some(0x400);
                    }
                    if self.scroll + CHOICE_VISIBLE < opts.len()
                        && (996..1020).contains(&x)
                        && (440..464).contains(&y)
                    {
                        return Some(0x401);
                    }
                    let count = opts.len().saturating_sub(self.scroll).min(CHOICE_VISIBLE);
                    for k in 0..count {
                        let idx = self.scroll + k;
                        if vm.var_b(base + idx) == 3 {
                            continue;
                        }
                        let top = 176 + k as i32 * 50;
                        if (348..994).contains(&x) && (top..top + 44).contains(&y) {
                            return Some(0xa00 + idx as i32);
                        }
                    }
                }
            }
            8 => match item {
                0 | 2 => {
                    let (opts, base): (&[&str], usize) = if item == 0 {
                        (&CH9_Q0, 30)
                    } else {
                        (&CH9_Q2, 50)
                    };
                    for i in 0..opts.len() {
                        if vm.var_b(base + i) == 3 {
                            continue;
                        }
                        let top = 176 + i as i32 * 50;
                        if (348..994).contains(&x) && (top..top + 44).contains(&y) {
                            return Some(0xa00 + i as i32);
                        }
                    }
                }
                1 => {
                    if Self::ch9_q1_count(vm) == 2 && Self::answer_hit(x, y) {
                        return Some(0x1000);
                    }
                    for i in 0..CH9_Q1A.len() {
                        let top = 156 + i as i32 * 40;
                        if (348..994).contains(&x) && (top..top + 36).contains(&y) {
                            return Some(0xf01 + i as i32);
                        }
                    }
                    for j in 0..CH9_Q1B.len() {
                        let top = 368 + j as i32 * 36;
                        let right = if top + 34 > ANSWER_RECT.1 {
                            ANSWER_RECT.0
                        } else {
                            994
                        };
                        if (348..right).contains(&x) && (top..top + 34).contains(&y) {
                            return Some(0xf07 + j as i32);
                        }
                    }
                }
                _ => {}
            },
            9 => {
                if (3..=5).contains(&item) {
                    let (opts, base, _) = Self::ch10_opts(vm, item);
                    if (0..opts.len()).any(|k| vm.var_b(base + k) == 1) && Self::answer_hit(x, y) {
                        return Some(0x1000);
                    }
                    if self.scroll > 0 && (996..1020).contains(&x) && (114..138).contains(&y) {
                        return Some(0x400);
                    }
                    if self.scroll + CHOICE_VISIBLE < opts.len()
                        && (996..1020).contains(&x)
                        && (440..464).contains(&y)
                    {
                        return Some(0x401);
                    }
                    let count = opts.len().saturating_sub(self.scroll).min(CHOICE_VISIBLE);
                    for k in 0..count {
                        let idx = self.scroll + k;
                        let top = 156 + k as i32 * 48;
                        let right = if top + 44 > ANSWER_RECT.1 {
                            ANSWER_RECT.0
                        } else {
                            994
                        };
                        if (348..right).contains(&x) && (top..top + 44).contains(&y) {
                            return Some(0xf00 + idx as i32);
                        }
                    }
                }
            }
            _ => {}
        }
        None
    }

    /// Handles a click on control `id`. Returns `true` when `Game.111.4`
    /// should exit back to the script, `false` to stay inside the modal board.
    pub fn press(&mut self, vm: &mut Vm, id: i32) -> bool {
        if !self.supported() {
            return false;
        }
        if matches!(self.chapter, 5 | 6) {
            return self.press_ch67(vm, id);
        }
        let n = self.node_count() as i32;
        if (0..n).contains(&id) {
            if !self.node_unlocked(vm, id as usize) {
                return false;
            }
            if vm.var_g(17).int() == 0 && vm.var_g(21).int() == id {
                return false;
            }
            vm.set_g(17, 0);
            vm.set_g(21, id);
            vm.set_g(13, -1);
            self.scroll = 0;
            return true;
        }
        if (0x100..=0x10f).contains(&id) {
            if let Some(&(_, _, _, exits)) = self.right_buttons().iter().find(|b| b.0 == id) {
                vm.set_g(17, 1);
                vm.set_g(21, id & 0xff);
                self.scroll = 0;
                return exits;
            }
            return false;
        }
        match id {
            0x400 => {
                self.scroll = self.scroll.saturating_sub(1);
                false
            }
            0x401 => {
                let (len, vis, _) = self.scroll_info(vm);
                if self.scroll + vis < len {
                    self.scroll += 1;
                }
                false
            }
            0x500..=0x8ff => {
                vm.set_var_b(99, self.scroll as u8);
                vm.set_g(13, (self.scroll + (id & 0xff) as usize) as i32);
                true
            }
            0xa00..=0xaff => {
                let idx = (id & 0xff) as usize;
                let item = vm.var_g(21).int();
                match self.chapter {
                    0 => {
                        if idx < CH1_Q1.len() && vm.var_b(20 + idx) != 3 {
                            vm.set_g(13, idx as i32);
                            return true;
                        }
                    }
                    1 => {
                        if let Some((opts, base, _)) = Self::ch2_single(vm, item) {
                            if idx < opts.len() && vm.var_b(base + idx) != 3 {
                                vm.set_g(13, idx as i32);
                                return true;
                            }
                        }
                    }
                    2 => {
                        if let Some((opts, base)) = Self::ch3_single(item) {
                            if idx < opts.len() && vm.var_b(base + idx) != 3 {
                                vm.set_g(13, idx as i32);
                                return true;
                            }
                        }
                    }
                    3 => {
                        if let Some((opts, base, _)) = Self::ch4_single(vm, item) {
                            if idx < opts.len() && vm.var_b(base + idx) != 3 {
                                if item == 3 && vm.var_b(42) == 0 {
                                    vm.set_var_b(99, self.scroll as u8);
                                }
                                vm.set_g(13, idx as i32);
                                return true;
                            }
                        }
                    }
                    4 => {
                        if let Some((opts, base)) = Self::ch5_single(vm, item) {
                            if idx < opts.len() && vm.var_b(base + idx) != 3 {
                                if item == 4 {
                                    vm.set_var_b(99, self.scroll as u8);
                                }
                                vm.set_g(13, idx as i32);
                                return true;
                            }
                        }
                    }
                    7 => {
                        if let Some((opts, base)) = Self::ch8_single(item) {
                            if idx < opts.len() && vm.var_b(base + idx) != 3 {
                                vm.set_var_b(99, self.scroll as u8);
                                vm.set_g(13, idx as i32);
                                return true;
                            }
                        }
                    }
                    8 => {
                        let (opts, base): (&[&str], usize) = if item == 0 {
                            (&CH9_Q0, 30)
                        } else {
                            (&CH9_Q2, 50)
                        };
                        if idx < opts.len() && vm.var_b(base + idx) != 3 {
                            vm.set_var_b(99, self.scroll as u8);
                            vm.set_g(13, idx as i32);
                            return true;
                        }
                    }
                    _ => {}
                }
                false
            }
            0xb00..=0xbff => {
                if self.chapter == 3 {
                    if vm.var_b(73) == 3 {
                        return false;
                    }
                    vm.set_var_b(73, 2);
                    if vm.var_b(74) != 3 {
                        vm.set_var_b(74, 0);
                    }
                    return false;
                }
                vm.set_g(13, id & 0xff);
                vm.set_g(15, 0);
                true
            }
            0xc00..=0xcff => {
                if self.chapter == 3 {
                    if vm.var_b(74) == 3 {
                        return false;
                    }
                    if vm.var_b(73) != 3 {
                        vm.set_var_b(73, 0);
                    }
                    vm.set_var_b(74, 2);
                    return false;
                }
                vm.set_g(13, id & 0xff);
                vm.set_g(15, 1);
                true
            }
            0xe00..=0xeff => {
                vm.set_g(13, id & 0xff);
                true
            }
            0xf00..=0xf0f => {
                let idx = (id & 0xff) as usize;
                match self.chapter {
                    0 if idx <= 4 => {
                        if vm.var_b(30 + idx) == 3 {
                            return false;
                        }
                        let range = if idx < 2 { 0..2 } else { 2..5 };
                        for k in range {
                            if vm.var_b(30 + k) == 2 {
                                vm.set_var_b(30 + k, 0);
                            }
                        }
                        vm.set_var_b(30 + idx, 2);
                    }
                    1 => {
                        if (1..=3).contains(&idx) {
                            vm.set_var_b(52, (idx - 1) as u8);
                        } else if (5..=8).contains(&idx) {
                            vm.set_var_b(53, (idx - 5) as u8);
                        }
                    }
                    2 if idx < CH3_Q5.len() => {
                        let flag = 80 + idx;
                        if vm.var_b(flag) == 1 {
                            vm.set_var_b(flag, 0);
                        } else if Self::ch3_q5_count(vm) < 3 {
                            vm.set_var_b(flag, 1);
                        }
                    }
                    4 => {
                        let item = vm.var_g(21).int();
                        if let Some((opts, base)) = Self::ch5_multi(vm, item) {
                            if idx < opts.len() && vm.var_b(base + idx) != 3 {
                                let cur = vm.var_b(base + idx);
                                vm.set_var_b(base + idx, if cur == 1 { 0 } else { 1 });
                            }
                        }
                    }
                    8 => {
                        if (1..=5).contains(&idx) {
                            for k in 0..5 {
                                vm.set_var_b(40 + k, 0);
                            }
                            vm.set_var_b(40 + idx - 1, 1);
                        } else if (7..=10).contains(&idx) {
                            for k in 0..4 {
                                vm.set_var_b(45 + k, 0);
                            }
                            vm.set_var_b(45 + idx - 7, 1);
                        }
                    }
                    9 => {
                        let item = vm.var_g(21).int();
                        let (opts, base, _) = Self::ch10_opts(vm, item);
                        if idx < opts.len() {
                            for k in 0..opts.len() {
                                vm.set_var_b(base + k, 0);
                            }
                            vm.set_var_b(base + idx, 1);
                        }
                    }
                    _ => {}
                }
                false
            }
            0x1102..=0x1106 if self.chapter == 3 => {
                let idx = (id - 0x1102) as usize;
                for k in 0..CH4_Q4_REASONS.len() {
                    vm.set_var_b(75 + k, 0);
                }
                vm.set_var_b(75 + idx, 2);
                false
            }
            0x1000 => match self.chapter {
                0 if Self::q2_selected_count(vm) == 2 => {
                    vm.set_g(13, 0);
                    true
                }
                1 if vm.var_b(52) != 255 && vm.var_b(53) != 255 => {
                    vm.set_g(13, 0);
                    true
                }
                2 if Self::ch3_q5_count(vm) == 3 => {
                    vm.set_g(13, 0);
                    true
                }
                3 => {
                    if vm.var_b(72) == 0 {
                        if vm.var_b(73) == 2 || vm.var_b(74) == 2 {
                            vm.set_g(13, (vm.var_b(73) != 2) as i32);
                            return true;
                        }
                    } else if let Some(idx) = Self::ch4_q4_selected(vm) {
                        vm.set_g(13, idx as i32);
                        return true;
                    }
                    false
                }
                4 => {
                    let item = vm.var_g(21).int();
                    if Self::ch5_multi(vm, item).is_some() {
                        vm.set_g(13, 0);
                        vm.set_var_b(99, self.scroll as u8);
                        return true;
                    }
                    false
                }
                8 if Self::ch9_q1_count(vm) == 2 => {
                    vm.set_g(13, 0);
                    vm.set_var_b(99, self.scroll as u8);
                    true
                }
                9 => {
                    let item = vm.var_g(21).int();
                    let (opts, base, _) = Self::ch10_opts(vm, item);
                    if let Some(sel) = (0..opts.len()).find(|&k| vm.var_b(base + k) == 1) {
                        vm.set_g(13, sel as i32);
                        vm.set_var_b(99, self.scroll as u8);
                        return true;
                    }
                    false
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// Scrolls the active list up or down.
    pub fn wheel(&mut self, vm: &Vm, up: bool) -> bool {
        let (len, vis, _) = self.scroll_info(vm);
        if len <= vis {
            return false;
        }
        if up {
            if self.scroll > 0 {
                self.scroll -= 1;
                return true;
            }
        } else if self.scroll + vis < len {
            self.scroll += 1;
            return true;
        }
        false
    }
}

/// Deterministically advances supported reasoning boards in headless runs.
pub fn headless_step(st: &mut ReasoningState, vm: &mut Vm) {
    if !st.supported() {
        return;
    }
    if st.chapter == 5 {
        if vm.var_b(10) != 0 {
            st.press(vm, 0x300);
            return;
        }
        let target = [0, 2, 3, 5, 6, 4]
            .into_iter()
            .find(|&n| !ch6_is_solved(vm, n));
        let Some(n) = target else {
            return;
        };
        if vm.var_g(21).int() != n {
            st.press(vm, n);
            return;
        }
        match n {
            0 => {
                vm.set_var_b(20, 3);
                vm.set_var_b(21, 2);
                vm.set_var_b(22, 1);
                vm.set_var_b(23, 4);
            }
            2 => vm.set_g(0, CH6_ANS_Q2),
            3 => vm.set_g(1, CH6_ANS_Q3[0]),
            4 => vm.set_g(2, CH6_ANS_Q4),
            5 => vm.set_g(3, CH6_ANS_Q5),
            6 => vm.set_g(4, CH6_ANS_Q6),
            _ => {}
        }
        st.press(vm, 0x500);
        return;
    }
    if st.chapter == 6 {
        if vm.var_b(10) != 0 {
            st.press(vm, 0x400);
            return;
        }
        let target = [(0, 85), (2, 86), (3, 87), (4, 88), (7, 82)]
            .into_iter()
            .find(|&(_, flag)| vm.var_b(flag) == 0);
        let Some((n, _)) = target else {
            return;
        };
        if vm.var_g(21).int() != n {
            st.press(vm, n);
            return;
        }
        match n {
            0 => {
                vm.set_var_b(20, 1);
                vm.set_var_b(21, 2);
                vm.set_var_b(22, 3);
                vm.set_var_b(23, 4);
            }
            2 => vm.set_g(0, CH7_ANS_Q2),
            3 => vm.set_g(1, CH7_ANS_Q3),
            4 => vm.set_g(2, CH7_ANS_Q4),
            7 => vm.set_g(5, CH7_ANS_Q7),
            _ => {}
        }
        st.press(vm, 0x500);
        return;
    }
    let group = vm.var_g(17).int();
    let item = vm.var_g(21).int();
    if group == 0 && item >= 0 && !st.node_solved(vm, item as usize) {
        match st.chapter {
            0 => match item {
                0 if vm.var_b(29) == 0 => {
                    if let Some(i) = (0..CH1_Q1.len()).find(|&i| vm.var_b(20 + i) != 3) {
                        st.press(vm, 0xa00 + i as i32);
                        return;
                    }
                }
                1 if vm.var_b(39) == 0 => {
                    st.press(vm, 0xf01);
                    st.press(vm, 0xf04);
                    if st.press(vm, 0x1000) {
                        return;
                    }
                }
                2 if vm.var_b(49) == 0 => {
                    for i in 0..CH1_Q3.len() {
                        let v = vm.var_b(40 + i);
                        let s_state = v % 10;
                        let h_state = v / 10;
                        if s_state != 1 && h_state != 1 {
                            if s_state != 3 {
                                st.press(vm, 0xb00 + i as i32);
                                return;
                            }
                            if h_state != 3 {
                                st.press(vm, 0xc00 + i as i32);
                                return;
                            }
                        }
                    }
                }
                3 => {
                    if vm.var_b(50) != 3 {
                        st.press(vm, 0xe00);
                        return;
                    }
                    if vm.var_b(51) != 3 {
                        st.press(vm, 0xe01);
                        return;
                    }
                }
                _ => {}
            },
            1 => match item {
                0 | 1 | 3 => {
                    if let Some((opts, base, _)) = ReasoningState::ch2_single(vm, item) {
                        if let Some(i) = (0..opts.len()).find(|&i| vm.var_b(base + i) != 3) {
                            st.press(vm, 0xa00 + i as i32);
                            return;
                        }
                    }
                }
                2 if vm.var_b(51) == 0 => {
                    st.press(vm, 0xf01);
                    st.press(vm, 0xf07);
                    if st.press(vm, 0x1000) {
                        return;
                    }
                }
                _ => {}
            },
            2 => match item {
                0..=4 => {
                    if let Some((opts, base)) = ReasoningState::ch3_single(item) {
                        if let Some(i) = (0..opts.len()).find(|&i| vm.var_b(base + i) != 3) {
                            st.press(vm, 0xa00 + i as i32);
                            return;
                        }
                    }
                }
                5 => {
                    for k in 0..CH3_Q5.len() {
                        vm.set_var_b(80 + k, 0);
                    }
                    st.press(vm, 0xf03);
                    st.press(vm, 0xf05);
                    st.press(vm, 0xf06);
                    if st.press(vm, 0x1000) {
                        return;
                    }
                }
                _ => {}
            },
            3 => match item {
                3 => {
                    let pick = if vm.var_b(42) == 0 { 5 } else { 3 };
                    st.press(vm, 0xa00 + pick);
                    return;
                }
                0..=2 => {
                    if let Some((opts, base, _)) = ReasoningState::ch4_single(vm, item) {
                        if let Some(i) = (0..opts.len()).find(|&i| vm.var_b(base + i) != 3) {
                            st.press(vm, 0xa00 + i as i32);
                            return;
                        }
                    }
                }
                4 => {
                    if vm.var_b(72) == 0 {
                        let pick = if vm.var_b(71) < 3 { 0xb00 } else { 0xc00 };
                        st.press(vm, pick);
                        if st.press(vm, 0x1000) {
                            return;
                        }
                    } else {
                        let reason = match vm.var_b(71) {
                            0 => 1,
                            1 => 2,
                            _ => 4,
                        };
                        st.press(vm, 0x1102 + reason);
                        if st.press(vm, 0x1000) {
                            return;
                        }
                    }
                }
                _ => {}
            },
            4 => {
                if let Some((opts, base)) = ReasoningState::ch5_single(vm, item) {
                    if let Some(i) = (0..opts.len()).find(|&i| vm.var_b(base + i) != 3) {
                        st.press(vm, 0xa00 + i as i32);
                        return;
                    }
                } else if let Some((opts, base)) = ReasoningState::ch5_multi(vm, item) {
                    for k in 0..opts.len() {
                        if vm.var_b(base + k) == 1 {
                            vm.set_var_b(base + k, 0);
                        }
                    }
                    let picks: &[usize] = match item {
                        0 => &[0, 3],
                        1 => {
                            if vm.var_b(base) != 3 {
                                &[0]
                            } else if vm.var_b(base + 7) != 3 {
                                &[7]
                            } else {
                                &[2, 5]
                            }
                        }
                        2 => &[0, 2],
                        _ => &[],
                    };
                    for &p in picks {
                        vm.set_var_b(base + p, 1);
                    }
                    if st.press(vm, 0x1000) {
                        return;
                    }
                }
            }
            7 => {
                if let Some((opts, base)) = ReasoningState::ch8_single(item) {
                    if let Some(i) = (0..opts.len()).find(|&i| vm.var_b(base + i) != 3) {
                        st.press(vm, 0xa00 + i as i32);
                        return;
                    }
                }
            }
            8 => match item {
                0 | 2 => {
                    let (opts, base): (&[&str], usize) = if item == 0 {
                        (&CH9_Q0, 30)
                    } else {
                        (&CH9_Q2, 50)
                    };
                    if let Some(i) = (0..opts.len()).find(|&i| vm.var_b(base + i) != 3) {
                        st.press(vm, 0xa00 + i as i32);
                        return;
                    }
                }
                1 => {
                    st.press(vm, 0xf03);
                    st.press(vm, 0xf08);
                    if st.press(vm, 0x1000) {
                        return;
                    }
                }
                _ => {}
            },
            9 => {
                if (3..=5).contains(&item) {
                    st.press(vm, 0xf00);
                    if st.press(vm, 0x1000) {
                        return;
                    }
                }
            }
            _ => {}
        }
    }
    for i in 0..st.node_count() {
        if st.node_unlocked(vm, i) && !st.node_solved(vm, i) && st.press(vm, i as i32) {
            return;
        }
    }
}

fn draw_scroll_arrows(
    canvas: &mut Canvas,
    parts: &std::sync::Arc<silky_format::akb::Image>,
    scroll: usize,
    len: usize,
    vis: usize,
    hover: i32,
) {
    let up_state: u32 = if scroll == 0 {
        3
    } else if hover == 0x400 {
        1
    } else {
        0
    };
    let dn_state: u32 = if scroll + vis >= len {
        3
    } else if hover == 0x401 {
        1
    } else {
        0
    };
    canvas.draw_part(
        parts,
        (232, 661 + up_state * 24, 24, 24),
        996,
        114,
        false,
        255,
    );
    canvas.draw_part(
        parts,
        (256, 661 + dn_state * 24, 24, 24),
        996,
        440,
        false,
        255,
    );
}

fn draw_single_choices(
    canvas: &mut Canvas,
    parts: &std::sync::Arc<silky_format::akb::Image>,
    vm: &Vm,
    text: Option<&TextRenderer>,
    opts: &[&str],
    base_flag: usize,
    scroll: usize,
    vis: usize,
    hover: i32,
) {
    let count = opts.len().saturating_sub(scroll).min(vis);
    for k in 0..count {
        let idx = scroll + k;
        let state: u32 = if vm.var_b(base_flag + idx) == 3 {
            3
        } else {
            lit(hover, 0xa00 + idx as i32)
        };
        let y = 176 + k as i32 * 50;
        canvas.draw_part(parts, (630, 369 + state * 44, 646, 44), 348, y, false, 255);
        if let Some(tr) = text {
            let color = if state == 3 {
                [128, 128, 128, 255]
            } else {
                [255, 255, 255, 255]
            };
            tr.draw_line(canvas, opts[idx], 372.0, (y + 30) as f32, 22.0, color);
        }
    }
}

fn draw_cards(
    canvas: &mut Canvas,
    parts: &std::sync::Arc<silky_format::akb::Image>,
    text: Option<&TextRenderer>,
    list: &[&str],
    scroll: usize,
    hover: i32,
    id_base: i32,
) {
    let visible = list.len().saturating_sub(scroll).min(CARD_VISIBLE);
    for k in 0..visible {
        let id = id_base + k as i32;
        let state = lit(hover, id);
        let y = 152 + k as i32 * 146;
        canvas.draw_part(parts, (0, 1019 + state * 136, 613, 136), 354, y, false, 255);
        if let Some(tr) = text {
            tr.draw_line(
                canvas,
                list[scroll + k],
                390.0,
                (y + 72) as f32,
                20.0,
                [40, 40, 40, 255],
            );
        }
    }
    draw_scroll_arrows(canvas, parts, scroll, list.len(), CARD_VISIBLE, hover);
}

/// Marks the hovered id as the one pressed.
const PRESSED: i32 = 0x1_0000;

/// A control's look: 0 plain, 1 under the pointer, 2 pressed.
fn lit(hover: i32, id: i32) -> u32 {
    if hover == id {
        1
    } else if hover == id | PRESSED {
        2
    } else {
        0
    }
}

fn ch6_solved_flag(node: i32) -> Option<usize> {
    match node {
        0 => Some(25),
        2 => Some(35),
        3 => Some(45),
        4 => Some(55),
        5 => Some(65),
        6 => Some(75),
        _ => None,
    }
}

fn ch6_is_solved(vm: &Vm, node: i32) -> bool {
    ch6_solved_flag(node).is_some_and(|f| vm.var_b(f) == 1)
}

fn vm_str(vm: &Vm, idx: usize) -> String {
    vm.var_g(idx).as_str().unwrap_or("").to_string()
}

fn in_rect(r: (i32, i32, i32, i32), x: i32, y: i32) -> bool {
    x >= r.0 && x < r.2 && y >= r.1 && y < r.3
}

fn sjis_char_len(c: char) -> usize {
    if c.is_ascii() || ('\u{ff61}'..='\u{ff9f}').contains(&c) {
        1
    } else {
        2
    }
}

fn sjis_byte_len(s: &str) -> usize {
    s.chars().map(sjis_char_len).sum()
}

fn normalize_answer(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32('０' as u32 + (c as u32 - '0' as u32)).unwrap_or(c),
            'a'..='z' => char::from_u32('Ａ' as u32 + (c as u32 - 'a' as u32)).unwrap_or(c),
            'A'..='Z' => char::from_u32('Ａ' as u32 + (c as u32 - 'A' as u32)).unwrap_or(c),
            _ => c,
        })
        .collect()
}

fn ch6_word_text(vm: &Vm) -> String {
    let mut ordered = [""; 4];
    for (slot, &word) in CH6_WORDS.iter().enumerate() {
        let ord = vm.var_b(20 + slot) as usize;
        if (1..=4).contains(&ord) {
            ordered[ord - 1] = word;
        }
    }
    ordered
        .into_iter()
        .take_while(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(CH6_WORD_SEP)
}

fn ch5_check_answer(vm: &Vm, node: i32) -> bool {
    match node {
        0 => vm.var_b(20) == 3 && vm.var_b(21) == 2 && vm.var_b(22) == 1 && vm.var_b(23) == 4,
        2 => normalize_answer(&vm_str(vm, 0)) == CH6_ANS_Q2,
        3 => {
            let a = normalize_answer(&vm_str(vm, 1));
            CH6_ANS_Q3.contains(&a.as_str())
        }
        4 => normalize_answer(&vm_str(vm, 2)) == CH6_ANS_Q4,
        5 => normalize_answer(&vm_str(vm, 3)) == CH6_ANS_Q5,
        6 => normalize_answer(&vm_str(vm, 4)) == CH6_ANS_Q6,
        _ => true,
    }
}

fn ch6_check_answer(vm: &Vm, node: i32) -> i32 {
    match node {
        0 => {
            let order = [vm.var_b(20), vm.var_b(21), vm.var_b(22), vm.var_b(23)];
            if vm.var_b(85) == 0 && order == [3, 2, 1, 4] {
                1
            } else if order == [1, 2, 3, 4] {
                2
            } else {
                0
            }
        }
        2 => {
            let a = normalize_answer(&vm_str(vm, 0));
            if vm.var_b(86) == 0 && a == CH6_ANS_Q2 {
                1
            } else if a == CH7_ANS_Q2 {
                2
            } else {
                0
            }
        }
        3 => {
            let a = normalize_answer(&vm_str(vm, 1));
            if vm.var_b(87) == 0 && CH6_ANS_Q3.contains(&a.as_str()) {
                1
            } else if a == CH7_ANS_Q3 {
                2
            } else {
                0
            }
        }
        4 => {
            let a = normalize_answer(&vm_str(vm, 2));
            if vm.var_b(88) == 0 && a == CH6_ANS_Q4 {
                1
            } else if a == CH7_ANS_Q4 {
                2
            } else {
                0
            }
        }
        5 => i32::from(normalize_answer(&vm_str(vm, 3)) == CH6_ANS_Q5),
        6 => i32::from(normalize_answer(&vm_str(vm, 4)) == CH6_ANS_Q6),
        7 => i32::from(normalize_answer(&vm_str(vm, 5)) == CH7_ANS_Q7),
        _ => 1,
    }
}

fn ch6_prefill_node(vm: &mut Vm, node: i32) {
    match node {
        0 => {
            let order = if vm.var_b(85) == 0 {
                [3, 2, 1, 4]
            } else {
                [1, 2, 3, 4]
            };
            for (k, v) in order.into_iter().enumerate() {
                vm.set_var_b(20 + k, v);
            }
        }
        2 => vm.set_g(
            0,
            if vm.var_b(86) == 0 {
                CH6_ANS_Q2
            } else {
                CH7_ANS_Q2
            },
        ),
        3 => vm.set_g(
            1,
            if vm.var_b(87) == 0 {
                CH6_ANS_Q3[0]
            } else {
                CH7_ANS_Q3
            },
        ),
        4 => vm.set_g(
            2,
            if vm.var_b(88) == 0 {
                CH6_ANS_Q4
            } else {
                CH7_ANS_Q4
            },
        ),
        5 => vm.set_g(3, CH6_ANS_Q5),
        6 => vm.set_g(4, CH6_ANS_Q6),
        7 => vm.set_g(
            5,
            if vm.var_b(82) == 0 {
                ""
            } else {
                CH7_PREFILL_Q7
            },
        ),
        _ => {}
    }
}

impl ReasoningState {
    fn hit_ch67(&self, vm: &Vm, x: i32, y: i32) -> Option<i32> {
        let ch6 = self.chapter == 6;
        if vm.var_b(10) != 0 {
            for (k, &(nx, ny)) in CH6_MODE1_NODES.iter().enumerate() {
                if x >= nx && x < nx + CH6_NODE_W as i32 && y >= ny && y < ny + CH6_NODE_H as i32 {
                    return Some(0x100 + k as i32);
                }
            }
            if in_rect(CH6_MODE_SWITCH_RECT, x, y) {
                return Some(if ch6 { 0x400 } else { 0x300 });
            }
            if ch6 {
                if vm.var_b(1010) == 1 && in_rect(CH6_HINT_RECT, x, y) {
                    return Some(0x600);
                }
                if in_rect(CH6_GIVEUP_RECT, x, y) {
                    return Some(0x700);
                }
            }
            return None;
        }
        // Mode 0.
        for &(id, nx, ny) in &CH6_MODE0_NODES {
            if x >= nx && x < nx + CH6_NODE_W as i32 && y >= ny && y < ny + CH6_NODE_H as i32 {
                return Some(id);
            }
        }
        if ch6 {
            if in_rect(CH7_NODE7_RECT, x, y) {
                return Some(7);
            }
            if in_rect(CH7_PHONE_RECT, x, y) {
                return Some(0x200);
            }
            if in_rect(CH6_MODE_SWITCH_RECT, x, y) {
                return Some(0x300);
            }
            if vm.var_b(1010) == 1 && in_rect(CH6_HINT_RECT, x, y) {
                return Some(0x600);
            }
            if in_rect(CH6_GIVEUP_RECT, x, y) {
                return Some(0x700);
            }
        } else if in_rect(CH6_MODE_SWITCH_RECT, x, y) {
            return Some(0x200);
        }

        let sel = vm.var_g(21).int();
        if sel == 0 || (2..=6).contains(&sel) || (ch6 && sel == 7) {
            let editable = ch6 || !ch6_is_solved(vm, sel);
            if editable {
                if sel == 0 {
                    for (k, &rect) in CH6_WORD_RECTS.iter().enumerate() {
                        if vm.var_b(20 + k) == 0 && in_rect(rect, x, y) {
                            return Some(0xa00 + k as i32);
                        }
                    }
                    let any = (0..4).any(|k| vm.var_b(20 + k) != 0);
                    let all = (0..4).all(|k| vm.var_b(20 + k) != 0);
                    if any && in_rect(CH6_CLEAR_RECT, x, y) {
                        return Some(0xb00);
                    }
                    if all && in_rect(CH6_ANSWER_RECT, x, y) {
                        return Some(0x500);
                    }
                } else {
                    let has_text = !vm_str(vm, (sel - 2) as usize).is_empty();
                    if has_text && in_rect(CH6_CLEAR_RECT, x, y) {
                        return Some(0x800);
                    }
                    if has_text && in_rect(CH6_ANSWER_RECT, x, y) {
                        return Some(0x500);
                    }
                }
                if sel == 4 && in_rect(CH6_FLIP_RECT, x, y) {
                    return Some(0xc00);
                }
                if !ch6 {
                    if in_rect(CH6_HINT_RECT, x, y) {
                        return Some(0x600);
                    }
                    if in_rect(CH6_GIVEUP_RECT, x, y) {
                        return Some(0x700);
                    }
                }
            }
        }
        if ch6 && sel == 8 {
            for k in 0..2 {
                let y0 = 118 + k * 160;
                if in_rect((476, y0, 1089, y0 + 136), x, y) {
                    return Some(0xe00 + k);
                }
            }
        }
        if ch6 && sel == 10 {
            for k in 0..2 {
                let y0 = 118 + k * 160;
                if in_rect((460, y0, 1104, y0 + 136), x, y) {
                    return Some(0xd00 + k);
                }
            }
        }
        None
    }

    /// Returns the active bounding rect `(left, top, right, bottom)` for a
    /// control ID on Chapters 6–7 reasoning boards, matching `hit_ch67`.
    fn ch67_control_rect(&self, vm: &Vm, id: i32) -> Option<(i32, i32, i32, i32)> {
        let ch6 = self.chapter == 6;
        if vm.var_b(10) != 0 {
            if (0x100..=0x106).contains(&id) {
                let &(nx, ny) = CH6_MODE1_NODES.get((id & 0xff) as usize)?;
                return Some((nx, ny, nx + CH6_NODE_W as i32, ny + CH6_NODE_H as i32));
            }
            if id == if ch6 { 0x400 } else { 0x300 } {
                return Some(CH6_MODE_SWITCH_RECT);
            }
            if ch6 {
                if id == 0x600 && vm.var_b(1010) == 1 {
                    return Some(CH6_HINT_RECT);
                }
                if id == 0x700 {
                    return Some(CH6_GIVEUP_RECT);
                }
            }
            return None;
        }
        // Mode 0.
        if let Some(&(_, nx, ny)) = CH6_MODE0_NODES.iter().find(|&&(nid, _, _)| nid == id) {
            return Some((nx, ny, nx + CH6_NODE_W as i32, ny + CH6_NODE_H as i32));
        }
        if ch6 {
            match id {
                7 => return Some(CH7_NODE7_RECT),
                0x200 => return Some(CH7_PHONE_RECT),
                0x300 => return Some(CH6_MODE_SWITCH_RECT),
                0x600 if vm.var_b(1010) == 1 => return Some(CH6_HINT_RECT),
                0x700 => return Some(CH6_GIVEUP_RECT),
                _ => {}
            }
        } else if id == 0x200 {
            return Some(CH6_MODE_SWITCH_RECT);
        }

        let sel = vm.var_g(21).int();
        if sel == 0 || (2..=6).contains(&sel) || (ch6 && sel == 7) {
            let editable = ch6 || !ch6_is_solved(vm, sel);
            if editable {
                if sel == 0 {
                    if (0xa00..=0xa03).contains(&id) {
                        let k = (id & 0xff) as usize;
                        if vm.var_b(20 + k) == 0 {
                            return Some(CH6_WORD_RECTS[k]);
                        }
                    }
                    let any = (0..4).any(|k| vm.var_b(20 + k) != 0);
                    let all = (0..4).all(|k| vm.var_b(20 + k) != 0);
                    if id == 0xb00 && any {
                        return Some(CH6_CLEAR_RECT);
                    }
                    if id == 0x500 && all {
                        return Some(CH6_ANSWER_RECT);
                    }
                } else {
                    let has_text = !vm_str(vm, (sel - 2) as usize).is_empty();
                    if id == 0x800 && has_text {
                        return Some(CH6_CLEAR_RECT);
                    }
                    if id == 0x500 && has_text {
                        return Some(CH6_ANSWER_RECT);
                    }
                }
                if id == 0xc00 && sel == 4 {
                    return Some(CH6_FLIP_RECT);
                }
                if !ch6 {
                    if id == 0x600 {
                        return Some(CH6_HINT_RECT);
                    }
                    if id == 0x700 {
                        return Some(CH6_GIVEUP_RECT);
                    }
                }
            }
        }
        if ch6 && sel == 8 && (0xe00..=0xe01).contains(&id) {
            let k = id & 0xff;
            let y0 = 118 + k * 160;
            return Some((476, y0, 1089, y0 + 136));
        }
        if ch6 && sel == 10 && (0xd00..=0xd01).contains(&id) {
            let k = id & 0xff;
            let y0 = 118 + k * 160;
            return Some((460, y0, 1104, y0 + 136));
        }
        None
    }

    /// Keyboard arrow-key focus navigation for Chapters 6–7 reasoning boards.
    /// Returns the center `(x, y)` of the newly focused control when active.
    /// The rows of the question's list, as the arrow tables count them.
    fn list_len(&self, vm: &Vm) -> usize {
        let item = vm.var_g(21).int();
        let len = |opts: Option<&[&str]>| opts.map_or(0, <[_]>::len);
        match (self.chapter, item) {
            (0, 0) => CH1_Q1.len(),
            (0, 2) => CH1_Q3.len(),
            (0, 3) => 2,
            (1, _) => len(Self::ch2_single(vm, item).map(|o| o.0)),
            (2, 5) => CH3_Q5.len(),
            (2, _) => len(Self::ch3_single(item).map(|o| o.0)),
            (3, 4) if vm.var_b(72) == 0 => 1,
            (3, 4) => CH4_Q4_REASONS.len(),
            (3, _) => len(Self::ch4_single(vm, item).map(|o| o.0)),
            (4, _) => len(Self::ch5_single(vm, item)
                .map(|o| o.0)
                .or_else(|| Self::ch5_multi(vm, item).map(|o| o.0))),
            (7, _) => len(Self::ch8_single(item).map(|o| o.0)),
            (8, 0) => CH9_Q0.len(),
            (8, 2) => CH9_Q2.len(),
            (9, 3..=5) => Self::ch10_opts(vm, item).0.len(),
            _ => 0,
        }
    }

    /// Where each control of the board is: the middle of the points that
    /// press it.
    fn controls(&self, vm: &Vm) -> std::collections::BTreeMap<i32, (i32, i32)> {
        let mut bounds = std::collections::BTreeMap::new();
        for y in (0..crate::SCREEN_HEIGHT as i32).step_by(4) {
            for x in (0..crate::SCREEN_WIDTH as i32).step_by(4) {
                if let Some(id) = self.hit(vm, x, y) {
                    let b = bounds.entry(id).or_insert((x, y, x, y));
                    *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
                }
            }
        }
        bounds
            .into_iter()
            .map(|(id, (l, t, r, b))| (id, ((l + r) / 2, (t + b) / 2)))
            .collect()
    }

    /// An arrow key on the boards of chapters other than 5 and 6.
    fn table_arrow(
        &self,
        vm: &Vm,
        hover: Option<i32>,
        key: crate::games::apeiria::keys::Arrow,
    ) -> Option<(i32, i32)> {
        use super::arrows_data::{tables, Nav, Var};
        use crate::games::apeiria::keys::Arrow;
        let table = tables(self.chapter)?[match key {
            Arrow::Up => 0,
            Arrow::Down => 1,
            Arrow::Left => 2,
            Arrow::Right => 3,
        }];
        let from = hover.unwrap_or(-1);
        let mut nav = &table.iter().find(|row| row.0 == from)?.1;
        let controls = self.controls(vm);
        let (len, vis, _) = self.scroll_info(vm);
        loop {
            match nav {
                Nav::Go(to) => {
                    return to
                        .iter()
                        .rev()
                        .find_map(|&id| controls.get(&i32::from(id)).copied());
                }
                Nav::On(var, cases, other) => {
                    let value = match *var {
                        Var::Group => vm.var_g(17).int(),
                        Var::Item => vm.var_g(21).int(),
                        Var::Len => self.list_len(vm) as i32,
                        Var::Scroll => self.scroll as i32,
                        Var::Visible => vis as i32,
                        Var::Scrollable => i32::from(len > vis),
                        Var::Has(id) => i32::from(controls.contains_key(&i32::from(id))),
                    };
                    nav = cases
                        .iter()
                        .find(|c| i32::from(c.0) == value)
                        .map_or(*other, |c| &c.1);
                }
            }
        }
    }

    pub fn arrow(
        &self,
        vm: &Vm,
        hover: Option<i32>,
        key: crate::games::apeiria::keys::Arrow,
    ) -> Option<(i32, i32)> {
        use crate::games::apeiria::keys::Arrow;
        if !matches!(self.chapter, 5 | 6) {
            return self.table_arrow(vm, hover, key);
        }
        let ch6 = self.chapter == 6;
        let mode = vm.var_b(10);
        let sel = vm.var_g(21).int();
        let editable = (sel == 0 || (2..=6).contains(&sel) || (ch6 && sel == 7))
            && (ch6 || !ch6_is_solved(vm, sel));
        let hint_unlocked = vm.var_b(1010) == 1;
        let default_node = if mode == 0 { 0 } else { 0x100 };

        let target = match hover {
            None => default_node,
            Some(id) => {
                let hi = id >> 8;
                let lo = id & 0xff;
                if !ch6 {
                    // Chapter 6 (chapter index 5) transition graph.
                    match key {
                        Arrow::Up => match hi {
                            0 => match lo {
                                5 => 0,
                                1 => return None,
                                _ => lo - 1,
                            },
                            1 => match lo {
                                5 => 0x100,
                                1 => return None,
                                _ => 0x100 | (lo - 1),
                            },
                            2 => 6,
                            3 => 0x104,
                            5 => 0x700,
                            6 | 7 if sel == 0 => 0xa00,
                            8 | 0xb => {
                                if !editable {
                                    default_node
                                } else {
                                    0x600
                                }
                            }
                            _ => return None,
                        },
                        Arrow::Down => match hi {
                            0 => match lo {
                                0 => 5,
                                4 | 6 => 0x200,
                                _ => lo + 1,
                            },
                            1 => match lo {
                                0 => 0x105,
                                4 | 6 => 0x300,
                                _ => 0x100 | (lo + 1),
                            },
                            2 | 3 | 5 => 0,
                            6 | 7 => 0x500,
                            10 => 0x600,
                            8 | 0xb => {
                                if !editable {
                                    default_node
                                } else {
                                    0
                                }
                            }
                            _ => return None,
                        },
                        Arrow::Left => match hi {
                            0 => {
                                if lo == 0 {
                                    2
                                } else {
                                    lo.wrapping_sub(2) & 0xff
                                }
                            }
                            1 => {
                                if lo == 0 {
                                    0x101
                                } else {
                                    0x100 | (lo.wrapping_sub(3) & 0xff)
                                }
                            }
                            5 => {
                                if editable && self.ch67_control_rect(vm, 0x800).is_some() {
                                    0x800
                                } else if editable && self.ch67_control_rect(vm, 0xb00).is_some() {
                                    0xb00
                                } else {
                                    0x200
                                }
                            }
                            6 => 0x200,
                            7 => 0x600,
                            10 => {
                                if lo != 0 {
                                    0xa00 | (lo - 1)
                                } else {
                                    0x200
                                }
                            }
                            8 | 0xb => {
                                if !editable {
                                    default_node
                                } else {
                                    0x200
                                }
                            }
                            _ => return None,
                        },
                        Arrow::Right => match hi {
                            0 => match lo {
                                2 => 0,
                                0 => {
                                    if sel == 0 {
                                        0xa00
                                    } else {
                                        0x600
                                    }
                                }
                                1..=4 => lo + 2,
                                _ => {
                                    if sel == 0 {
                                        0xa00
                                    } else {
                                        0x600
                                    }
                                }
                            },
                            1 => match lo {
                                1 => 0x100,
                                0 | 2..=4 => 0x100 | (lo + 3),
                                _ => return None,
                            },
                            2 => 0x600,
                            6 => 0x700,
                            10 if lo != 3 => 0xa00 | (lo + 1),
                            8 | 0xb => {
                                if !editable {
                                    default_node
                                } else {
                                    0x500
                                }
                            }
                            _ => return None,
                        },
                    }
                } else {
                    // Chapter 7 (chapter index 6) transition graph.
                    let right_panel = if sel == 0 {
                        0xa00
                    } else if sel == 8 {
                        0xe00
                    } else if sel == 10 {
                        0xd00
                    } else if hint_unlocked {
                        0x600
                    } else {
                        0x700
                    };
                    match key {
                        Arrow::Up => match hi {
                            0 => match lo {
                                5 => 0,
                                7 => 4,
                                1 => return None,
                                _ => lo - 1,
                            },
                            1 => match lo {
                                5 => 0x100,
                                1 => return None,
                                _ => 0x100 | (lo - 1),
                            },
                            2 => 7,
                            3 => 0x200,
                            4 => 0x104,
                            5 => 0x700,
                            6 | 7 => {
                                if sel == 0 {
                                    0xa00
                                } else if sel == 8 {
                                    0xe01
                                } else if sel == 10 {
                                    0xd01
                                } else {
                                    return None;
                                }
                            }
                            8 | 0xb => {
                                if !editable {
                                    default_node
                                } else if hint_unlocked {
                                    0x600
                                } else {
                                    0x700
                                }
                            }
                            0xe => 0xe00,
                            0xd => 0xd00,
                            _ => return None,
                        },
                        Arrow::Down => match hi {
                            0 => match lo {
                                0 => 5,
                                4 | 6 => 7,
                                7 => 0x200,
                                _ => lo + 1,
                            },
                            1 => match lo {
                                0 => 0x105,
                                4 | 6 => 0x400,
                                _ => 0x100 | (lo + 1),
                            },
                            2 => 0x300,
                            3 | 4 | 5 => 0,
                            6 | 7 => 0x500,
                            10 => {
                                if hint_unlocked {
                                    0x600
                                } else {
                                    0x700
                                }
                            }
                            8 | 0xb => {
                                if !editable {
                                    default_node
                                } else {
                                    0
                                }
                            }
                            0xd => {
                                if lo == 0 {
                                    0xd01
                                } else {
                                    0x700
                                }
                            }
                            0xe => {
                                if lo == 0 {
                                    0xe01
                                } else {
                                    0x700
                                }
                            }
                            _ => return None,
                        },
                        Arrow::Left => match hi {
                            0 => {
                                if lo == 0 {
                                    2
                                } else {
                                    lo.wrapping_sub(2) & 0xff
                                }
                            }
                            1 => {
                                if lo == 0 {
                                    0x101
                                } else {
                                    0x100 | (lo.wrapping_sub(3) & 0xff)
                                }
                            }
                            5 => {
                                if editable && self.ch67_control_rect(vm, 0x800).is_some() {
                                    0x800
                                } else if editable && self.ch67_control_rect(vm, 0xb00).is_some() {
                                    0xb00
                                } else {
                                    0x200
                                }
                            }
                            6 => {
                                if mode == 0 {
                                    0x200
                                } else {
                                    0x400
                                }
                            }
                            7 => {
                                if hint_unlocked {
                                    0x600
                                } else if mode == 0 {
                                    0x200
                                } else {
                                    0x400
                                }
                            }
                            10 => {
                                if lo != 0 {
                                    0xa00 | (lo - 1)
                                } else {
                                    0x200
                                }
                            }
                            8 | 0xb => {
                                if !editable {
                                    default_node
                                } else {
                                    0x200
                                }
                            }
                            0xd | 0xe => 0,
                            _ => return None,
                        },
                        Arrow::Right => match hi {
                            0 => match lo {
                                2 => 0,
                                0 => right_panel,
                                1..=4 => lo + 2,
                                _ => right_panel,
                            },
                            1 => match lo {
                                1 => 0x100,
                                0 => 0x700,
                                2..=4 => 0x100 | (lo + 3),
                                _ => 0x700,
                            },
                            2 | 3 | 4 => {
                                if hint_unlocked {
                                    0x600
                                } else {
                                    0x700
                                }
                            }
                            6 => 0x700,
                            10 if lo != 3 => 0xa00 | (lo + 1),
                            8 | 0xb => {
                                if !editable {
                                    default_node
                                } else {
                                    0x500
                                }
                            }
                            _ => return None,
                        },
                    }
                }
            }
        };

        let (l, t, r, b) = self.ch67_control_rect(vm, target)?;
        Some(((l + r) / 2, (t + b) / 2))
    }

    fn press_ch67(&mut self, vm: &mut Vm, id: i32) -> bool {
        self.preedit.clear();
        let ch6 = self.chapter == 6;
        let group = id >> 8;
        let item = id & 0xff;
        match group {
            0 => {
                let valid = item == 0 || (2..=6).contains(&item) || (ch6 && item == 7);
                if !valid || vm.var_g(21).int() == item {
                    return false;
                }
                if ch6 {
                    ch6_prefill_node(vm, item);
                }
                vm.set_g(21, item);
                vm.set_g(13, -1);
                ch6 || !ch6_is_solved(vm, item)
            }
            1 => {
                if !(0..=6).contains(&item) {
                    return false;
                }
                vm.set_g(21, item);
                vm.set_g(13, if ch6 { 1 } else { -1 });
                false
            }
            2 => {
                if ch6 {
                    vm.set_g(21, 8);
                    false
                } else {
                    vm.set_var_b(10, 1);
                    vm.set_g(21, -1);
                    vm.set_g(13, -1);
                    true
                }
            }
            3 => {
                vm.set_var_b(10, if ch6 { 1 } else { 0 });
                vm.set_g(21, -1);
                vm.set_g(13, -1);
                true
            }
            4 if ch6 => {
                vm.set_var_b(10, 0);
                vm.set_g(21, -1);
                vm.set_g(13, -1);
                true
            }
            5 => {
                let sel = vm.var_g(21).int();
                let res = if ch6 {
                    ch6_check_answer(vm, sel)
                } else {
                    i32::from(ch5_check_answer(vm, sel))
                };
                vm.set_g(16, res);
                vm.set_g(13, 0);
                true
            }
            6 => {
                if ch6 {
                    vm.set_g(21, 10);
                    false
                } else {
                    vm.set_g(13, 1);
                    true
                }
            }
            7 => {
                vm.set_g(13, 2);
                if ch6 {
                    vm.set_g(21, 9);
                }
                true
            }
            8 => {
                let sel = vm.var_g(21).int();
                if sel >= 2 {
                    vm.set_g((sel - 2) as usize, "");
                }
                false
            }
            10 => {
                if (0..4).contains(&item) && vm.var_b(20 + item as usize) == 0 {
                    let cnt = (0..4).filter(|&k| vm.var_b(20 + k) != 0).count();
                    vm.set_var_b(20 + item as usize, (cnt + 1) as u8);
                }
                false
            }
            11 => {
                for k in 0..4 {
                    vm.set_var_b(20 + k, 0);
                }
                false
            }
            12 => {
                let cur = vm.var_b(50);
                vm.set_var_b(50, u8::from(cur == 0));
                false
            }
            13 | 14 if ch6 => {
                vm.set_g(13, item);
                true
            }
            _ => false,
        }
    }
}

fn draw_ch67(
    canvas: &mut Canvas,
    assets: &mut Assets,
    vm: &Vm,
    st: &ReasoningState,
    ui: &Ui,
    text: Option<&TextRenderer>,
) -> crate::Result<()> {
    let ch6 = st.chapter == 6;
    let mode = vm.var_b(10) != 0;
    let sel = vm.var_g(21).int();
    let hover = match ui.hover {
        Some(Button::Screen(id)) => id,
        _ => st.pressed.map_or(-1, |id| id | PRESSED),
    };
    let bg = assets.image("question_collection_b.akb")?;
    canvas.draw_part(&bg, (0, 0, bg.width, bg.height), 0, 0, false, 255);
    let parts = assets.image("reasoning_p_B06.akb")?;
    let tq2 = assets.image("reasoning_p_B06_tq2.akb")?;

    // Active full-screen question page overlay.
    let page = if mode {
        (0..=6)
            .contains(&sel)
            .then(|| format!("question_collectionQ10{sel}.akb"))
    } else {
        let solved = ch6_is_solved(vm, sel);
        match sel {
            0 => Some("question_collectionQ200.akb".to_string()),
            2 => Some(
                if !ch6 && solved {
                    "question_collectionQ202a.akb"
                } else {
                    "question_collectionQ202.akb"
                }
                .to_string(),
            ),
            3 => Some("question_collectionQ203.akb".to_string()),
            4 => Some(
                if !ch6 && solved {
                    "question_collectionQ204a.akb"
                } else if vm.var_b(50) == 1 {
                    "question_collectionQ204b.akb"
                } else {
                    "question_collectionQ204.akb"
                }
                .to_string(),
            ),
            5 => Some(
                if !ch6 && solved {
                    "question_collectionQ205a.akb"
                } else {
                    "question_collectionQ205.akb"
                }
                .to_string(),
            ),
            6 => Some(
                if ch6 || solved {
                    "question_collectionQ206a.akb"
                } else {
                    "question_collectionQ206.akb"
                }
                .to_string(),
            ),
            7 if ch6 => Some("question_collectionQ207.akb".to_string()),
            _ => None,
        }
    };
    if let Some(name) = page {
        if let Ok(img) = assets.image(&name) {
            canvas.draw_part(&img, (0, 0, img.width, img.height), 0, 0, false, 255);
        }
    }

    // Header banner at (48, 48).
    let header_sy = if mode { 0 } else { 0xb0 };
    canvas.draw_part(&parts, (0x2ed, header_sy, 194, 44), 48, 48, false, 255);

    // Left sidebar nodes and mode switch.
    if mode {
        for (k, &(nx, ny)) in CH6_MODE1_NODES.iter().enumerate() {
            let id = 0x100 + k as i32;
            let state: u32 = if sel == k as i32 { 2 } else { lit(hover, id) };
            canvas.draw_part(
                &parts,
                (
                    k as u32 * CH6_NODE_W,
                    state * CH6_NODE_H,
                    CH6_NODE_W,
                    CH6_NODE_H,
                ),
                nx,
                ny,
                false,
                255,
            );
        }
        let sw_id = if ch6 { 0x400 } else { 0x300 };
        let sw_state: u32 = lit(hover, sw_id);
        canvas.draw_part(
            &parts,
            (0x2ed, (sw_state + 4) * 44, 194, 44),
            CH6_MODE_SWITCH_RECT.0,
            CH6_MODE_SWITCH_RECT.1,
            false,
            255,
        );
    } else {
        for &(id, nx, ny) in &CH6_MODE0_NODES {
            let state: u32 = if sel == id { 2 } else { lit(hover, id) };
            canvas.draw_part(
                &parts,
                (
                    id as u32 * CH6_NODE_W,
                    (state + 4) * CH6_NODE_H,
                    CH6_NODE_W,
                    CH6_NODE_H,
                ),
                nx,
                ny,
                false,
                255,
            );
            if !ch6 && ch6_is_solved(vm, id) {
                canvas.draw_part(&parts, (0x86, 0x1b0, 22, 21), nx, ny + 32, false, 255);
            }
        }
        if ch6 {
            let n7_state: u32 = if sel == 7 { 2 } else { lit(hover, 7) };
            canvas.draw_part(
                &parts,
                (0x3af, n7_state * 44, 194, 44),
                CH7_NODE7_RECT.0,
                CH7_NODE7_RECT.1,
                false,
                255,
            );
            let ph_state: u32 = if sel == 8 { 2 } else { lit(hover, 0x200) };
            canvas.draw_part(
                &parts,
                (0x3af, (ph_state + 4) * 44, 194, 44),
                CH7_PHONE_RECT.0,
                CH7_PHONE_RECT.1,
                false,
                255,
            );
        }
        let sw_id = if ch6 { 0x300 } else { 0x200 };
        let sw_state: u32 = lit(hover, sw_id);
        canvas.draw_part(
            &parts,
            (0x2ed, sw_state * 44, 194, 44),
            CH6_MODE_SWITCH_RECT.0,
            CH6_MODE_SWITCH_RECT.1,
            false,
            255,
        );
    }

    // Mode 0 active question widgets.
    if !mode && (sel == 0 || (2..=6).contains(&sel) || (ch6 && sel == 7)) {
        let editable = ch6 || !ch6_is_solved(vm, sel);
        let display = if sel == 0 {
            ch6_word_text(vm)
        } else {
            let mut s = vm_str(vm, (sel - 2) as usize);
            if !st.preedit.is_empty() {
                s.push_str(&st.preedit);
            }
            s
        };
        if let Some(tr) = text {
            tr.draw_line(
                canvas,
                &display,
                (CH6_TEXT_RECT.0 + 2) as f32,
                (CH6_TEXT_RECT.1 + 30) as f32,
                26.0,
                [255, 255, 255, 255],
            );
        }
        if st.wants_text(vm) {
            let cols = sjis_byte_len(&display);
            if cols < 20 {
                let cx = CH6_TEXT_RECT.0 + (cols as i32) * 17 + 2;
                canvas.fill(cx, CH6_TEXT_RECT.1 + 35, 24, 2, [255, 255, 255, 255]);
            }
        }
        // The flip button stays on a question that is solved.
        if sel == 4 {
            let state: u32 = lit(hover, 0xc00);
            canvas.draw_part(
                &parts,
                (0x471, state * 152, 152, 152),
                CH6_FLIP_RECT.0,
                CH6_FLIP_RECT.1,
                false,
                255,
            );
        }
        if editable {
            if sel == 0 {
                for (k, &rect) in CH6_WORD_RECTS.iter().enumerate() {
                    let id = 0xa00 + k as i32;
                    let state: u32 = if vm.var_b(20 + k) != 0 {
                        3
                    } else {
                        lit(hover, id)
                    };
                    canvas.draw_part(
                        &tq2,
                        (k as u32 * 129, state * 44, 129, 44),
                        rect.0,
                        rect.1,
                        false,
                        255,
                    );
                }
            }
            let (ans_enabled, clr_enabled) = if sel == 0 {
                (
                    (0..4).all(|k| vm.var_b(20 + k) != 0),
                    (0..4).any(|k| vm.var_b(20 + k) != 0),
                )
            } else {
                let has = !vm_str(vm, (sel - 2) as usize).is_empty();
                (has, has)
            };
            let ans_state: u32 = if !ans_enabled { 3 } else { lit(hover, 0x500) };
            canvas.draw_part(
                &parts,
                (0x245, ans_state * 75 + 0x88, 107, 75),
                CH6_ANSWER_RECT.0,
                CH6_ANSWER_RECT.1,
                false,
                255,
            );
            let clr_id = if sel == 0 { 0xb00 } else { 0x800 };
            let clr_state: u32 = if !clr_enabled { 3 } else { lit(hover, clr_id) };
            canvas.draw_part(
                &tq2,
                (0x3e9, clr_state * 30, 30, 30),
                CH6_CLEAR_RECT.0,
                CH6_CLEAR_RECT.1,
                false,
                255,
            );
            if !ch6 {
                let h_state: u32 = lit(hover, 0x600);
                canvas.draw_part(
                    &parts,
                    (0x245, h_state * 34, 62, 34),
                    CH6_HINT_RECT.0,
                    CH6_HINT_RECT.1,
                    false,
                    255,
                );
                let g_state: u32 = lit(hover, 0x700);
                canvas.draw_part(
                    &parts,
                    (0x283, g_state * 34, 106, 34),
                    CH6_GIVEUP_RECT.0,
                    CH6_GIVEUP_RECT.1,
                    false,
                    255,
                );
            }
        }
    }

    // Chapter 6 persistent hint/give-up buttons.
    if ch6 {
        if vm.var_b(1010) == 1 {
            let h_state: u32 = lit(hover, 0x600);
            canvas.draw_part(
                &parts,
                (0x245, h_state * 34, 62, 34),
                CH6_HINT_RECT.0,
                CH6_HINT_RECT.1,
                false,
                255,
            );
        }
        let g_state: u32 = lit(hover, 0x700);
        canvas.draw_part(
            &parts,
            (0x283, g_state * 34, 106, 34),
            CH6_GIVEUP_RECT.0,
            CH6_GIVEUP_RECT.1,
            false,
            255,
        );
    }

    // Chapter 6 phone-call and hint card overlays.
    if ch6 && !mode && sel == 8 {
        for (k, &label) in CH7_PHONE_CARDS.iter().enumerate() {
            let id = 0xe00 + k as i32;
            let state: u32 = lit(hover, id);
            let y = 118 + k as i32 * 160;
            canvas.draw_part(&tq2, (0, state * 136 + 0xb0, 613, 136), 476, y, false, 255);
            if let Some(tr) = text {
                tr.draw_line(
                    canvas,
                    label,
                    540.0,
                    (y + 78) as f32,
                    26.0,
                    [40, 40, 40, 255],
                );
            }
        }
    }
    if ch6 && !mode && sel == 10 {
        canvas.draw_part(&tq2, (0x265, 0xd8, 600, 39), 483, 37, false, 255);
        let q2_hint = CH7_Q2_HINTS[(vm.var_b(90) as usize).min(CH7_Q2_HINTS.len() - 1)];
        let labels = [q2_hint, CH7_SMS_HINT];
        for (k, &label) in labels.iter().enumerate() {
            let id = 0xd00 + k as i32;
            let state: u32 = lit(hover, id);
            let y = 118 + k as i32 * 160;
            canvas.draw_part(
                &tq2,
                (0x265, state * 136 + 0xfe, 644, 136),
                460,
                y,
                false,
                255,
            );
            if let Some(tr) = text {
                tr.draw_line(
                    canvas,
                    label,
                    524.0,
                    (y + 78) as f32,
                    26.0,
                    [40, 40, 40, 255],
                );
            }
        }
    }
    Ok(())
}

/// Draws the active reasoning board.
pub fn draw(
    canvas: &mut Canvas,
    assets: &mut Assets,
    vm: &Vm,
    st: &ReasoningState,
    ui: &Ui,
    text: Option<&TextRenderer>,
) -> crate::Result<()> {
    if matches!(st.chapter, 5 | 6) {
        return draw_ch67(canvas, assets, vm, st, ui, text);
    }
    let base = assets.image("reasoning_base.akb")?;
    canvas.draw_part(&base, (0, 0, base.width, base.height), 0, 0, false, 255);
    if !st.supported() {
        return Ok(());
    }
    let parts = assets.image("reasoning_p.akb")?;
    let (b_name, c_name) = match st.chapter {
        0 => ("reasoning_p_b01.akb", "reasoning_p_c01.akb"),
        1 => ("reasoning_p_b02.akb", "reasoning_p_c02.akb"),
        2 => ("reasoning_p_b03.akb", "reasoning_p_c03.akb"),
        3 => ("reasoning_p_b04.akb", "reasoning_p_c04.akb"),
        4 => ("reasoning_p_b05.akb", "reasoning_p_c04.akb"),
        7 => ("reasoning_p_b06_p3_p4.akb", "reasoning_p_c04.akb"),
        _ => ("reasoning_p_b06_p4.akb", "reasoning_p_c04.akb"),
    };
    let sheet_b = assets.image(b_name)?;
    let sheet_c = assets.image(c_name)?;
    let hover = match ui.hover {
        Some(Button::Screen(id)) => id,
        _ => st.pressed.map_or(-1, |id| id | PRESSED),
    };
    let first = st.chapter == 0;
    let (group, item) = if first && st.preview {
        (-1, -1)
    } else {
        (vm.var_g(17).int(), vm.var_g(21).int())
    };
    let n = if first && st.hidden_tree {
        0
    } else {
        st.node_count()
    };

    if first {
        canvas.draw_part(&parts, (0, 369, 260, 292), 34, 171, false, 255);
    }
    let tree_before = st.before_fade(canvas, Part::Tree);
    if first && !st.hidden_tree {
        for &((x, y), (w, h), (sx, sy)) in &LINES {
            let mut done = 0;
            while done < w.max(h) {
                // The last tile ends where the run does.
                let at = done.min(w.max(h) - 8);
                let (dx, dy) = if w >= h {
                    (at as i32, 0)
                } else {
                    (0, at as i32)
                };
                let (x, y) = (LINE_LAYER.0 + x + dx, LINE_LAYER.1 + y + dy);
                canvas.draw_part(&parts, (sx, sy, 8, 8), x, y, false, 255);
                done += 8;
            }
        }
    }

    // Left question nodes.
    let mut summary_idx: Option<usize> =
        (group == 0 && (0..n as i32).contains(&item)).then_some(item as usize);
    for i in 0..n {
        let unlocked = st.node_unlocked(vm, i);
        let selected = group == 0 && item == i as i32;
        let state: u32 = if !unlocked {
            3
        } else if selected {
            2
        } else if hover == i as i32 {
            summary_idx = Some(i);
            1
        } else {
            0
        };
        let (nx, ny) = st.node_pos(i);
        let row = st.pulse_row(i).filter(|_| first).unwrap_or(state);
        canvas.draw_part(
            &parts,
            (i as u32 * NODE_W, NODE_SY0 + row * NODE_H, NODE_W, NODE_H),
            nx,
            ny,
            false,
            255,
        );
        if first {
            if st.node_solved(vm, i) {
                canvas.draw_part(&parts, (520, 507, 41, 41), nx + 48, ny + 2, false, 255);
            } else if unlocked {
                let row = (st.marker_ms / 160 % 4) as u32;
                let part = (613, 369 + row * 54, 17, 54);
                canvas.draw_part(&parts, part, nx + 54, ny - 20, false, 255);
            }
        } else if st.node_solved(vm, i) {
            canvas.draw_part(&parts, (516, 480, 41, 63), nx + 48, ny - 20, false, 255);
        }
    }
    st.fade_in(canvas, tree_before, Part::Tree);
    if let Some(si) = summary_idx {
        canvas.draw_part(&sheet_b, (0, si as u32 * 52, 248, 52), 40, 110, false, 255);
    }

    // Right reference buttons.
    let buttons_before = st.before_fade(canvas, Part::Buttons);
    let buttons: &[(i32, u32, i32, bool)] = if first && st.hidden_buttons {
        &[]
    } else {
        st.right_buttons()
    };
    for &(id, col, top, _) in buttons {
        let selected = group == 1 && item == (id & 0xff);
        let state: u32 = if selected {
            2
        } else if hover == id {
            1
        } else {
            0
        };
        canvas.draw_part(
            &parts,
            (
                col * RIGHT_BTN_W,
                state * RIGHT_BTN_H,
                RIGHT_BTN_W,
                RIGHT_BTN_H,
            ),
            RIGHT_BTN_X,
            top,
            false,
            255,
        );
    }

    st.fade_in(canvas, buttons_before, Part::Buttons);

    // Center panel contents.
    let choices_before = st.before_fade(canvas, Part::Choices);
    let (group, item) = if first && st.preview && !st.hidden_choices {
        // The frame of the panel `Game.111.11` builds.
        for y in [149, 326] {
            canvas.draw_part(&parts, (630, 858, 678, 5), 334, y, false, 255);
        }
        (0, 0)
    } else {
        (group, item)
    };
    match (st.chapter, group, item) {
        // Chapter 1 (chapter 0)
        (0, 0, 0) => {
            canvas.draw_part(&sheet_b, (248, 0, 600, 39), 372, 14, false, 255);
            canvas.draw_part(&sheet_b, (848, 0, 600, 39), 372, 114, false, 255);
            draw_single_choices(
                canvas,
                &parts,
                vm,
                text,
                &CH1_Q1,
                20,
                0,
                CH1_Q1.len(),
                hover,
            );
        }
        (0, 0, 1) => {
            canvas.draw_part(&sheet_b, (248, 39, 600, 39), 372, 14, false, 255);
            canvas.draw_part(&sheet_b, (848, 39, 600, 39), 372, 114, false, 255);
            for (i, label) in CH1_Q2A.iter().enumerate() {
                let b = vm.var_b(30 + i);
                let state: u32 = if b == 3 {
                    3
                } else if b == 2 {
                    2
                } else if hover == 0xf00 + i as i32 {
                    1
                } else {
                    0
                };
                let y = 156 + i as i32 * 50;
                canvas.draw_part(&parts, (630, 369 + state * 44, 646, 44), 369, y, false, 255);
                if let Some(tr) = text {
                    let color = if state == 3 {
                        [128, 128, 128, 255]
                    } else {
                        [255, 255, 255, 255]
                    };
                    tr.draw_line(canvas, label, 392.0, (y + 30) as f32, 22.0, color);
                }
            }
            for (j, label) in CH1_Q2B.iter().enumerate() {
                let b = vm.var_b(32 + j);
                let state: u32 = if b == 3 {
                    3
                } else if b == 2 {
                    2
                } else if hover == 0xf02 + j as i32 {
                    1
                } else {
                    0
                };
                let y = 255 + j as i32 * 46;
                canvas.draw_part(&parts, (630, 369 + state * 44, 646, 44), 369, y, false, 255);
                if let Some(tr) = text {
                    let color = if state == 3 {
                        [128, 128, 128, 255]
                    } else {
                        [255, 255, 255, 255]
                    };
                    tr.draw_line(canvas, label, 392.0, (y + 30) as f32, 22.0, color);
                }
            }
            let ans_ready = ReasoningState::q2_selected_count(vm) == 2;
            let ans_state: u32 = if !ans_ready { 3 } else { lit(hover, 0x1000) };
            canvas.draw_part(
                &parts,
                (1276, 371 + ans_state * 111, 107, 111),
                912,
                389,
                false,
                255,
            );
        }
        (0, 0, 2) => {
            canvas.draw_part(&sheet_b, (248, 78, 600, 39), 372, 14, false, 255);
            canvas.draw_part(&sheet_b, (848, 78, 600, 39), 372, 114, false, 255);
            for (i, label) in CH1_Q3.iter().enumerate() {
                let v = vm.var_b(40 + i);
                let s_raw = v % 10;
                let h_raw = v / 10;
                let row_off = s_raw == 1 || h_raw == 1;
                let ry = 139 + i as i32 * 50;
                canvas.draw_part(&parts, (630, 369, 646, 44), 348, ry, false, 255);
                let s_state: u32 = if row_off || s_raw == 3 {
                    3
                } else {
                    lit(hover, 0xb00 + i as i32)
                };
                let h_state: u32 = if row_off || h_raw == 3 {
                    3
                } else {
                    lit(hover, 0xc00 + i as i32)
                };
                canvas.draw_part(&parts, (0, 661 + s_state * 43, 80, 43), 830, ry, false, 255);
                canvas.draw_part(
                    &parts,
                    (80, 661 + h_state * 43, 80, 43),
                    910,
                    ry,
                    false,
                    255,
                );
                if let Some(tr) = text {
                    let color = if row_off {
                        [128, 128, 128, 255]
                    } else {
                        [255, 255, 255, 255]
                    };
                    tr.draw_line(canvas, label, 372.0, (ry + 30) as f32, 22.0, color);
                }
            }
        }
        (0, 0, 3) => {
            canvas.draw_part(&sheet_b, (248, 117, 600, 39), 372, 14, false, 255);
            canvas.draw_part(&sheet_c, (590, 0, 82, 39), 635, 274, false, 255);
            let s0: u32 = if vm.var_b(50) == 3 {
                3
            } else if hover == 0xe00 {
                1
            } else {
                0
            };
            let s1: u32 = if vm.var_b(51) == 3 {
                3
            } else if hover == 0xe01 {
                1
            } else {
                0
            };
            canvas.draw_part(&sheet_c, (0, s0 * 210, 210, 210), 416, 170, false, 255);
            canvas.draw_part(&sheet_c, (420, 0, 170, 39), 436, 384, false, 255);
            canvas.draw_part(&sheet_c, (210, s1 * 210, 210, 210), 726, 170, false, 255);
            canvas.draw_part(&sheet_c, (672, 0, 170, 39), 746, 384, false, 255);
        }
        // Chapter 2 (chapter 1)
        (1, 0, 0 | 1 | 3) => {
            if let Some((opts, base, prompt_row)) = ReasoningState::ch2_single(vm, item) {
                canvas.draw_part(
                    &sheet_b,
                    (248, item as u32 * 39, 600, 39),
                    372,
                    14,
                    false,
                    255,
                );
                canvas.draw_part(
                    &sheet_b,
                    (848, prompt_row as u32 * 39, 600, 39),
                    372,
                    114,
                    false,
                    255,
                );
                draw_single_choices(canvas, &parts, vm, text, opts, base, 0, opts.len(), hover);
            }
        }
        (1, 0, 2) => {
            canvas.draw_part(&sheet_b, (248, 78, 600, 39), 372, 14, false, 255);
            canvas.draw_part(&sheet_b, (848, 273, 600, 39), 372, 114, false, 255);
            for (i, label) in CH2_Q2A.iter().enumerate() {
                let state: u32 = if vm.var_b(52) as usize == i {
                    2
                } else if hover == 0xf01 + i as i32 {
                    1
                } else {
                    0
                };
                let y = 156 + i as i32 * 44;
                canvas.draw_part(&parts, (630, 369 + state * 44, 646, 44), 348, y, false, 255);
                if let Some(tr) = text {
                    tr.draw_line(
                        canvas,
                        label,
                        372.0,
                        (y + 30) as f32,
                        22.0,
                        [255, 255, 255, 255],
                    );
                }
            }
            for (j, label) in CH2_Q2B.iter().enumerate() {
                let state: u32 = if vm.var_b(53) as usize == j {
                    2
                } else if hover == 0xf05 + j as i32 {
                    1
                } else {
                    0
                };
                let y = 300 + j as i32 * 44;
                canvas.draw_part(&parts, (630, 369 + state * 44, 646, 44), 348, y, false, 255);
                if let Some(tr) = text {
                    tr.draw_line(
                        canvas,
                        label,
                        372.0,
                        (y + 30) as f32,
                        22.0,
                        [255, 255, 255, 255],
                    );
                }
            }
            let ans_ready = vm.var_b(52) != 255 && vm.var_b(53) != 255;
            let ans_state: u32 = if !ans_ready { 3 } else { lit(hover, 0x1000) };
            canvas.draw_part(
                &parts,
                (1276, 371 + ans_state * 111, 107, 111),
                ANSWER_RECT.0,
                ANSWER_RECT.1,
                false,
                255,
            );
        }
        // Chapter 3 (chapter 2)
        (2, 0, 0..=4) => {
            if let Some((opts, base)) = ReasoningState::ch3_single(item) {
                canvas.draw_part(
                    &sheet_b,
                    (248, item as u32 * 39, 600, 39),
                    372,
                    14,
                    false,
                    255,
                );
                canvas.draw_part(
                    &sheet_b,
                    (848, item as u32 * 39, 600, 39),
                    372,
                    114,
                    false,
                    255,
                );
                draw_single_choices(canvas, &parts, vm, text, opts, base, 0, opts.len(), hover);
            }
        }
        (2, 0, 5) => {
            canvas.draw_part(&sheet_b, (248, 195, 600, 39), 372, 14, false, 255);
            canvas.draw_part(&sheet_b, (848, 195, 600, 39), 372, 114, false, 255);
            let count = CH3_Q5.len().saturating_sub(st.scroll).min(CHOICE_VISIBLE);
            for k in 0..count {
                let idx = st.scroll + k;
                let state: u32 = if vm.var_b(80 + idx) == 1 {
                    2
                } else if hover == 0xf00 + idx as i32 {
                    1
                } else {
                    0
                };
                let y = 156 + k as i32 * 48;
                canvas.draw_part(&parts, (630, 369 + state * 44, 646, 44), 348, y, false, 255);
                if let Some(tr) = text {
                    tr.draw_line(
                        canvas,
                        CH3_Q5[idx],
                        372.0,
                        (y + 30) as f32,
                        22.0,
                        [255, 255, 255, 255],
                    );
                }
            }
            draw_scroll_arrows(
                canvas,
                &parts,
                st.scroll,
                CH3_Q5.len(),
                CHOICE_VISIBLE,
                hover,
            );
            let ans_ready = ReasoningState::ch3_q5_count(vm) == 3;
            let ans_state: u32 = if !ans_ready { 3 } else { lit(hover, 0x1000) };
            canvas.draw_part(
                &parts,
                (1276, 371 + ans_state * 111, 107, 111),
                ANSWER_RECT.0,
                ANSWER_RECT.1,
                false,
                255,
            );
        }
        // Chapter 4 (chapter 3)
        (3, 0, 0..=3) => {
            if let Some((opts, base, prompt_row)) = ReasoningState::ch4_single(vm, item) {
                canvas.draw_part(
                    &sheet_b,
                    (248, item as u32 * 39, 600, 39),
                    372,
                    14,
                    false,
                    255,
                );
                canvas.draw_part(
                    &sheet_b,
                    (848, prompt_row as u32 * 39, 600, 39),
                    372,
                    114,
                    false,
                    255,
                );
                let scrollable = item == 3 && vm.var_b(42) == 0;
                let start = if scrollable { st.scroll } else { 0 };
                let vis = if scrollable {
                    CHOICE_VISIBLE
                } else {
                    opts.len()
                };
                draw_single_choices(canvas, &parts, vm, text, opts, base, start, vis, hover);
                if scrollable {
                    draw_scroll_arrows(
                        canvas,
                        &parts,
                        st.scroll,
                        opts.len(),
                        CHOICE_VISIBLE,
                        hover,
                    );
                }
            }
        }
        (3, 0, 4) => {
            canvas.draw_part(&sheet_b, (248, 156, 600, 39), 372, 14, false, 255);
            let suspect = CH4_Q4_SUSPECTS
                .get(vm.var_b(71) as usize)
                .copied()
                .unwrap_or(CH4_Q4_SUSPECTS[0]);
            let ry = 144;
            canvas.draw_part(&parts, (630, 369, 646, 44), 348, ry, false, 255);
            if let Some(tr) = text {
                tr.draw_line(
                    canvas,
                    suspect,
                    372.0,
                    (ry + 30) as f32,
                    22.0,
                    [255, 255, 255, 255],
                );
            }
            if vm.var_b(72) == 0 {
                let s_state: u32 = if vm.var_b(73) == 3 {
                    3
                } else if vm.var_b(73) == 2 {
                    2
                } else {
                    lit(hover, 0xb00)
                };
                let h_state: u32 = if vm.var_b(74) == 3 {
                    3
                } else if vm.var_b(74) == 2 {
                    2
                } else {
                    lit(hover, 0xc00)
                };
                canvas.draw_part(&parts, (0, 661 + s_state * 43, 80, 43), 830, ry, false, 255);
                canvas.draw_part(
                    &parts,
                    (80, 661 + h_state * 43, 80, 43),
                    910,
                    ry,
                    false,
                    255,
                );
                let ans_ready = vm.var_b(73) == 2 || vm.var_b(74) == 2;
                let ans_state: u32 = if !ans_ready { 3 } else { lit(hover, 0x1000) };
                canvas.draw_part(
                    &parts,
                    (1276, 371 + ans_state * 111, 107, 111),
                    ANSWER_RECT.0,
                    ANSWER_RECT.1,
                    false,
                    255,
                );
            } else {
                canvas.draw_part(&sheet_b, (848, 234, 600, 39), 372, 200, false, 255);
                for (k, label) in CH4_Q4_REASONS.iter().enumerate() {
                    let state: u32 = if vm.var_b(75 + k) == 2 {
                        2
                    } else if hover == 0x1102 + k as i32 {
                        1
                    } else {
                        0
                    };
                    let y = 244 + k as i32 * 50;
                    canvas.draw_part(&parts, (630, 369 + state * 44, 646, 44), 348, y, false, 255);
                    if let Some(tr) = text {
                        tr.draw_line(
                            canvas,
                            label,
                            372.0,
                            (y + 30) as f32,
                            22.0,
                            [255, 255, 255, 255],
                        );
                    }
                }
                let ans_ready = ReasoningState::ch4_q4_selected(vm).is_some();
                let ans_state: u32 = if !ans_ready { 3 } else { lit(hover, 0x1000) };
                canvas.draw_part(
                    &parts,
                    (1276, 371 + ans_state * 111, 107, 111),
                    ANSWER_RECT.0,
                    ANSWER_RECT.1,
                    false,
                    255,
                );
            }
        }
        // Right-side floorplans.
        (0 | 1 | 2 | 3, 1, 0) => {
            let w = sheet_c.width.min(610);
            let h = sheet_c.height.saturating_sub(39).min(360);
            if st.chapter == 0 {
                canvas.draw_part(&sheet_c, (420, 39, w, h), 371, 114, false, 255);
            } else {
                canvas.draw_part(
                    &sheet_c,
                    (0, 0, sheet_c.width.min(610), sheet_c.height.min(360)),
                    371,
                    114,
                    false,
                    255,
                );
            }
        }
        // Right-side scrollable card lists.
        (0, 1, 1) => draw_cards(canvas, &parts, text, &CH1_HEARTS, st.scroll, hover, 0x500),
        (0, 1, 3) => draw_cards(
            canvas,
            &parts,
            text,
            &CH1_FLASHBACKS,
            st.scroll,
            hover,
            0x700,
        ),
        (1, 1, 1) => draw_cards(canvas, &parts, text, &CH2_HEARTS, st.scroll, hover, 0x500),
        (1, 1, 3) => draw_cards(
            canvas,
            &parts,
            text,
            &CH2_FLASHBACKS,
            st.scroll,
            hover,
            0x700,
        ),
        (2, 1, 1) => draw_cards(canvas, &parts, text, &CH3_HEARTS, st.scroll, hover, 0x500),
        (2, 1, 2) => draw_cards(
            canvas,
            &parts,
            text,
            &CH3_TESTIMONIES,
            st.scroll,
            hover,
            0x600,
        ),
        (2, 1, 3) => draw_cards(
            canvas,
            &parts,
            text,
            &CH3_FLASHBACKS,
            st.scroll,
            hover,
            0x700,
        ),
        (2, 1, 4) => draw_cards(canvas, &parts, text, &CH3_EVIDENCE, st.scroll, hover, 0x800),
        (3, 1, 3) => draw_cards(canvas, &parts, text, &CH4_HEARTS, st.scroll, hover, 0x500),
        (3, 1, 4) => draw_cards(
            canvas,
            &parts,
            text,
            &CH4_FLASHBACKS,
            st.scroll,
            hover,
            0x600,
        ),
        (3, 1, 5) => draw_cards(canvas, &parts, text, &CH4_NOTES, st.scroll, hover, 0x700),
        // Chapter 5 (chapter 4)
        (4, 0, _) => {
            if let Some((opts, base)) = ReasoningState::ch5_single(vm, item) {
                let scrollable = item == 4;
                let start = if scrollable { st.scroll } else { 0 };
                let vis = if scrollable {
                    CHOICE_VISIBLE
                } else {
                    opts.len()
                };
                draw_single_choices(canvas, &parts, vm, text, opts, base, start, vis, hover);
                if scrollable {
                    draw_scroll_arrows(
                        canvas,
                        &parts,
                        st.scroll,
                        opts.len(),
                        CHOICE_VISIBLE,
                        hover,
                    );
                }
            } else if let Some((opts, base)) = ReasoningState::ch5_multi(vm, item) {
                let count = opts.len().saturating_sub(st.scroll).min(CHOICE_VISIBLE);
                for k in 0..count {
                    let idx = st.scroll + k;
                    let state: u32 = if vm.var_b(base + idx) == 3 {
                        3
                    } else if vm.var_b(base + idx) == 1 {
                        2
                    } else if hover == 0xf00 + idx as i32 {
                        1
                    } else {
                        0
                    };
                    let y = 156 + k as i32 * 48;
                    canvas.draw_part(&parts, (630, 369 + state * 44, 646, 44), 348, y, false, 255);
                    if let Some(tr) = text {
                        tr.draw_line(
                            canvas,
                            opts[idx],
                            372.0,
                            (y + 30) as f32,
                            22.0,
                            [255, 255, 255, 255],
                        );
                    }
                }
                draw_scroll_arrows(canvas, &parts, st.scroll, opts.len(), CHOICE_VISIBLE, hover);
                let ans_state: u32 = lit(hover, 0x1000);
                canvas.draw_part(
                    &parts,
                    (1276, 371 + ans_state * 111, 107, 111),
                    ANSWER_RECT.0,
                    ANSWER_RECT.1,
                    false,
                    255,
                );
            }
        }
        (4, 1, 0) => draw_cards(canvas, &parts, text, &CH5_HEARTS, st.scroll, hover, 0x500),
        (4, 1, 1) => draw_cards(canvas, &parts, text, &CH5_CRIMES, st.scroll, hover, 0x600),
        (4, 1, 2) => draw_cards(
            canvas,
            &parts,
            text,
            &CH5_FLASHBACKS,
            st.scroll,
            hover,
            0x700,
        ),
        // Chapter 8 (chapter 7)
        (7, 0, 0..=2) => {
            if let Some((opts, base)) = ReasoningState::ch8_single(item) {
                draw_single_choices(
                    canvas,
                    &parts,
                    vm,
                    text,
                    opts,
                    base,
                    st.scroll,
                    CHOICE_VISIBLE,
                    hover,
                );
                draw_scroll_arrows(canvas, &parts, st.scroll, opts.len(), CHOICE_VISIBLE, hover);
            }
        }
        (7, 1, 0) => draw_cards(canvas, &parts, text, &CH8_HEARTS, st.scroll, hover, 0x500),
        (7, 1, 1) => draw_cards(
            canvas,
            &parts,
            text,
            &CH8_FLASHBACKS,
            st.scroll,
            hover,
            0x600,
        ),
        // Chapter 9 (chapter 8)
        (8, 0, 0 | 2) => {
            let (opts, base): (&[&str], usize) = if item == 0 {
                (&CH9_Q0, 30)
            } else {
                (&CH9_Q2, 50)
            };
            draw_single_choices(canvas, &parts, vm, text, opts, base, 0, opts.len(), hover);
        }
        (8, 0, 1) => {
            for (i, label) in CH9_Q1A.iter().enumerate() {
                let state: u32 = if vm.var_b(40 + i) == 1 {
                    2
                } else if hover == 0xf01 + i as i32 {
                    1
                } else {
                    0
                };
                let y = 156 + i as i32 * 40;
                canvas.draw_part(&parts, (630, 369 + state * 44, 646, 36), 348, y, false, 255);
                if let Some(tr) = text {
                    tr.draw_line(
                        canvas,
                        label,
                        372.0,
                        (y + 26) as f32,
                        20.0,
                        [255, 255, 255, 255],
                    );
                }
            }
            for (j, label) in CH9_Q1B.iter().enumerate() {
                let state: u32 = if vm.var_b(45 + j) == 1 {
                    2
                } else if hover == 0xf07 + j as i32 {
                    1
                } else {
                    0
                };
                let y = 368 + j as i32 * 36;
                canvas.draw_part(&parts, (630, 369 + state * 44, 646, 34), 348, y, false, 255);
                if let Some(tr) = text {
                    tr.draw_line(
                        canvas,
                        label,
                        372.0,
                        (y + 24) as f32,
                        20.0,
                        [255, 255, 255, 255],
                    );
                }
            }
            let ans_ready = ReasoningState::ch9_q1_count(vm) == 2;
            let ans_state: u32 = if !ans_ready { 3 } else { lit(hover, 0x1000) };
            canvas.draw_part(
                &parts,
                (1276, 371 + ans_state * 111, 107, 111),
                ANSWER_RECT.0,
                ANSWER_RECT.1,
                false,
                255,
            );
        }
        // Chapter 10 (chapter 9)
        (9, 0, 3..=5) => {
            let (opts, base, _) = ReasoningState::ch10_opts(vm, item);
            let count = opts.len().saturating_sub(st.scroll).min(CHOICE_VISIBLE);
            for k in 0..count {
                let idx = st.scroll + k;
                let state: u32 = if vm.var_b(base + idx) == 1 {
                    2
                } else if hover == 0xf00 + idx as i32 {
                    1
                } else {
                    0
                };
                let y = 156 + k as i32 * 48;
                canvas.draw_part(&parts, (630, 369 + state * 44, 646, 44), 348, y, false, 255);
                if let Some(tr) = text {
                    tr.draw_line(
                        canvas,
                        opts[idx],
                        372.0,
                        (y + 30) as f32,
                        22.0,
                        [255, 255, 255, 255],
                    );
                }
            }
            draw_scroll_arrows(canvas, &parts, st.scroll, opts.len(), CHOICE_VISIBLE, hover);
            let ans_ready = (0..opts.len()).any(|k| vm.var_b(base + k) == 1);
            let ans_state: u32 = if !ans_ready { 3 } else { lit(hover, 0x1000) };
            canvas.draw_part(
                &parts,
                (1276, 371 + ans_state * 111, 107, 111),
                ANSWER_RECT.0,
                ANSWER_RECT.1,
                false,
                255,
            );
        }
        (8 | 9, 1, 0) => draw_cards(canvas, &parts, text, &CH9_HEARTS, st.scroll, hover, 0x500),
        (8 | 9, 1, 1) => draw_cards(canvas, &parts, text, &CH9_EVIDENCE, st.scroll, hover, 0x600),
        (8 | 9, 1, 2) => draw_cards(
            canvas,
            &parts,
            text,
            &CH9_FLASHBACKS,
            st.scroll,
            hover,
            0x700,
        ),
        _ => {}
    }
    st.fade_in(canvas, choices_before, Part::Choices);
    Ok(())
}

impl Session {
    pub(crate) fn open_shinsou_reasoning(&mut self) {
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(
            ShinsouScreen::Reasoning,
        )));
        self.ui.hover = None;
        self.ui.pressed = None;
        self.state = crate::State::Choice;
        self.base = None;
        self.frame = None;
    }

    pub(crate) fn press_shinsou_reasoning(&mut self, id: i32) -> crate::Result<()> {
        let before = self.shinsou_board_marks();
        let exit = match &mut self.rt.play.shinsou_reasoning {
            Some(st) => st.press_input(&mut self.vm, id),
            None => true,
        };
        // A press that does nothing is silent.
        if exit || before != self.shinsou_board_marks() {
            self.shinsou_ok();
        }
        self.frame = None;
        if exit {
            self.play.screen = None;
            self.ui.hover = None;
            self.ui.pressed = None;
            self.base = None;
            self.state = crate::State::Busy;
            self.rt.answer_extras(&mut self.vm, 0);
            self.run()?;
        }
        Ok(())
    }

    /// What a press on a board can change.
    fn shinsou_board_marks(&self) -> (String, [i32; 4], Vec<u8>) {
        let vm = &self.vm;
        (
            format!("{:?}", self.rt.play.shinsou_reasoning),
            [13, 16, 17, 21].map(|i| vm.var_g(i).int()),
            (0..=255).map(|i| vm.var_b(i)).collect(),
        )
    }

    pub(crate) fn shinsou_reasoning_arrow(
        &mut self,
        key: crate::games::apeiria::keys::Arrow,
    ) -> Option<Option<(i32, i32)>> {
        if !matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Reasoning
            )))
        ) || self.play.dialog.is_some()
        {
            return None;
        }
        let hover = match self.ui.hover {
            Some(crate::ui::Button::Screen(id)) => Some(id),
            _ => None,
        };
        let to = self
            .rt
            .play
            .shinsou_reasoning
            .as_ref()?
            .arrow(&self.vm, hover, key);
        if let Some((x, y)) = to {
            self.pointer_move(x, y);
        }
        Some(to)
    }

    pub(crate) fn wheel_shinsou_reasoning(&mut self, up: bool) {
        if let Some(st) = &mut self.rt.play.shinsou_reasoning {
            if st.wheel(&self.vm, up) {
                self.frame = None;
            }
        }
    }

    pub(crate) fn shinsou_reasoning_frame(&mut self) -> crate::Result<Canvas> {
        let (board, vm, ui) = (&self.rt.play.shinsou_reasoning, &self.vm, &self.ui);
        let mut canvas = self.renderer.render_under_with(
            &self.rt.scene,
            &mut self.rt.assets,
            |canvas, assets, text| match board {
                Some(st) => draw(canvas, assets, vm, st, ui, text),
                None => Ok(()),
            },
        )?;
        self.renderer.draw_shinsou_window(
            &mut canvas,
            &self.rt.scene,
            &mut self.rt.assets,
            true,
        )?;
        Ok(canvas)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_vm() -> Vm {
        let mut vm = Vm::new(silky_format::mes::Profile::default());
        vm.g.resize(100, silky_vm::Value::Int(0));
        vm.bytes.resize(200, 0);
        vm
    }

    /// The arrow keys walk the board as the original's handlers do.
    #[test]
    fn arrows_walk_the_boards() {
        use crate::games::apeiria::keys::Arrow;
        let vm = test_vm();
        let st = ReasoningState::new(0);
        let at = st.controls(&vm);
        let go = |from: Option<i32>, key| st.arrow(&vm, from, key);
        let to = |id: i32| at.get(&id).copied();
        assert!(at.contains_key(&0) && at.contains_key(&0x100));
        // With nothing under the pointer, to the first question.
        assert_eq!(go(None, Arrow::Down), to(0));
        assert_eq!(go(Some(0x100), Arrow::Down), to(0x101));
        assert_eq!(go(Some(0x101), Arrow::Up), to(0x100));
        // Every key from every control goes to a control, or nowhere.
        for chapter in [0, 1, 2, 3, 4, 7, 8, 9] {
            let st = ReasoningState::new(chapter);
            let at = st.controls(&vm);
            for &from in at.keys() {
                for key in [Arrow::Up, Arrow::Down, Arrow::Left, Arrow::Right] {
                    if let Some(to) = st.arrow(&vm, Some(from), key) {
                        assert!(at.values().any(|&p| p == to), "{chapter} {from:x}");
                    }
                }
            }
        }
    }

    /// Under the messages the board keeps what it was drawn from.
    #[test]
    fn the_board_stays_as_it_was_drawn() {
        let mut vm = test_vm();
        let mut st = ReasoningState::new(5);
        assert!(st.shown_vm().is_none());
        st.keep(&vm);
        vm.set_g(21, 4);
        vm.bytes[55] = 1;
        let shown = st.shown_vm().expect("kept");
        assert_eq!((shown.var_g(21).int(), shown.var_b(55)), (0, 0));
        // Giving up on the seventh board keeps the open question on it.
        let mut st = ReasoningState::new(6);
        vm.set_g(21, 3);
        assert!(st.press_input(&mut vm, 0x700));
        assert_eq!(vm.var_g(21).int(), 9);
        assert_eq!(st.shown_vm().expect("kept").var_g(21).int(), 3);
        // The pressed control is lit apart from the hovered one.
        assert_eq!((lit(0x500, 0x500), lit(0x500 | PRESSED, 0x500)), (1, 2));
    }

    #[test]
    fn ch1_hit_and_press_flow() {
        let mut vm = test_vm();
        let mut st = ReasoningState::new(0);
        assert!(st.node_unlocked(&vm, 0));
        assert!(st.node_unlocked(&vm, 1));
        assert!(!st.node_unlocked(&vm, 2));
        assert!(!st.node_unlocked(&vm, 3));

        vm.set_g(17, 0);
        vm.set_g(21, 0);
        assert_eq!(st.hit(&vm, 400, 190), Some(0xa00));
        assert!(st.press(&mut vm, 0xa00));
        assert_eq!(vm.var_g(13).int(), 0);

        assert_eq!(st.hit(&vm, 1100, 190), Some(0x101));
        assert!(!st.press(&mut vm, 0x101));
        assert_eq!(vm.var_g(17).int(), 1);
        assert_eq!(vm.var_g(21).int(), 1);

        vm.set_g(17, 0);
        vm.set_g(21, 1);
        assert_eq!(st.hit(&vm, 950, 420), None);
        assert!(!st.press(&mut vm, 0xf00));
        assert_eq!(st.hit(&vm, 950, 420), None);
        assert!(!st.press(&mut vm, 0xf02));
        assert_eq!(st.hit(&vm, 950, 420), Some(0x1000));
        assert!(st.press(&mut vm, 0x1000));
        assert_eq!(vm.var_g(13).int(), 0);

        vm.set_g(17, 0);
        vm.set_g(21, 2);
        assert_eq!(st.hit(&vm, 860, 155), Some(0xb00));
        assert!(st.press(&mut vm, 0xb00));
        assert_eq!(vm.var_g(13).int(), 0);
        assert_eq!(vm.var_g(15).int(), 0);
        assert_eq!(st.hit(&vm, 940, 205), Some(0xc01));
        assert!(st.press(&mut vm, 0xc01));
        assert_eq!(vm.var_g(13).int(), 1);
        assert_eq!(vm.var_g(15).int(), 1);

        vm.set_var_b(39, 1);
        vm.set_var_b(49, 1);
        assert!(st.node_unlocked(&vm, 3));
        vm.set_g(17, 0);
        vm.set_g(21, 3);
        assert_eq!(st.hit(&vm, 500, 250), Some(0xe00));
        assert!(st.press(&mut vm, 0xe00));
        assert_eq!(vm.var_g(13).int(), 0);
    }

    #[test]
    fn ch2_multi_step_and_radio_flow() {
        let mut vm = test_vm();
        let mut st = ReasoningState::new(1);
        assert!(st.supported());
        assert!(st.node_unlocked(&vm, 0));
        assert!(st.node_unlocked(&vm, 1));
        assert!(!st.node_unlocked(&vm, 2));
        assert!(!st.node_unlocked(&vm, 3));

        vm.set_var_b(11, 4);
        vm.set_var_b(31, 3);
        assert!(st.node_unlocked(&vm, 2));
        assert!(st.node_solved(&vm, 0));
        assert!(st.node_solved(&vm, 1));

        // Node 2 radio buttons require both b[52] and b[53] != 255.
        vm.set_var_b(52, 255);
        vm.set_var_b(53, 255);
        vm.set_g(17, 0);
        vm.set_g(21, 2);
        assert_eq!(st.hit(&vm, 900, 420), None);
        assert!(!st.press(&mut vm, 0xf01));
        assert_eq!(vm.var_b(52), 0);
        assert_eq!(st.hit(&vm, 900, 420), None);
        assert!(!st.press(&mut vm, 0xf07));
        assert_eq!(vm.var_b(53), 2);
        assert_eq!(st.hit(&vm, 900, 420), Some(0x1000));
        assert!(st.press(&mut vm, 0x1000));
        assert_eq!(vm.var_g(13).int(), 0);

        vm.set_var_b(51, 1);
        assert!(st.node_unlocked(&vm, 3));
    }

    #[test]
    fn ch3_pick_three_flow() {
        let mut vm = test_vm();
        let mut st = ReasoningState::new(2);
        assert!(st.supported());
        assert!(st.node_unlocked(&vm, 0));
        assert!(st.node_unlocked(&vm, 3));
        assert!(!st.node_unlocked(&vm, 1));
        assert!(!st.node_unlocked(&vm, 5));

        vm.set_var_b(51, 1);
        assert!(st.node_unlocked(&vm, 5));
        vm.set_g(17, 0);
        vm.set_g(21, 5);
        assert_eq!(st.hit(&vm, 900, 420), None);
        assert!(!st.press(&mut vm, 0xf00));
        assert!(!st.press(&mut vm, 0xf01));
        assert_eq!(st.hit(&vm, 900, 420), None);
        assert!(!st.press(&mut vm, 0xf02));
        // Fourth toggle is ignored when 3 are already selected.
        assert!(!st.press(&mut vm, 0xf03));
        assert_eq!(vm.var_b(83), 0);
        assert_eq!(st.hit(&vm, 900, 420), Some(0x1000));
        assert!(st.press(&mut vm, 0x1000));
        assert_eq!(vm.var_g(13).int(), 0);

        // Right button 0x104 switches to evidence cards without exiting.
        assert_eq!(st.hit(&vm, 1100, 280), Some(0x104));
        assert!(!st.press(&mut vm, 0x104));
        assert_eq!(vm.var_g(17).int(), 1);
        assert_eq!(vm.var_g(21).int(), 4);
    }

    #[test]
    fn ch4_suspect_and_reason_flow() {
        let mut vm = test_vm();
        let mut st = ReasoningState::new(3);
        assert!(st.supported());
        assert!(st.node_unlocked(&vm, 0));
        assert!(st.node_unlocked(&vm, 3));
        assert!(!st.node_unlocked(&vm, 4));

        // Right buttons 0x101 and 0x102 exit immediately back to script.
        assert!(st.press(&mut vm, 0x101));
        assert_eq!(vm.var_g(17).int(), 1);
        assert_eq!(vm.var_g(21).int(), 1);

        // Node 4 step 0: シロ / 保留 toggle + answer.
        vm.set_var_b(31, 1);
        vm.set_var_b(41, 1);
        assert!(st.node_unlocked(&vm, 4));
        vm.set_g(17, 0);
        vm.set_g(21, 4);
        vm.set_var_b(72, 0);
        assert_eq!(st.hit(&vm, 900, 420), None);
        assert!(!st.press(&mut vm, 0xc00));
        assert_eq!(vm.var_b(74), 2);
        assert_eq!(st.hit(&vm, 900, 420), Some(0x1000));
        assert!(st.press(&mut vm, 0x1000));
        assert_eq!(vm.var_g(13).int(), 1);

        // Node 4 step 1: 5-way reason radio + answer.
        vm.set_var_b(72, 1);
        assert!(!st.press(&mut vm, 0x1104));
        assert_eq!(vm.var_b(77), 2);
        assert!(st.press(&mut vm, 0x1000));
        assert_eq!(vm.var_g(13).int(), 2);
    }

    #[test]
    fn ch5_multi_and_suspect_flow() {
        let mut vm = test_vm();
        let mut st = ReasoningState::new(4);
        assert!(st.supported());
        assert!(st.node_unlocked(&vm, 0));
        assert!(st.node_unlocked(&vm, 1));
        assert!(st.node_unlocked(&vm, 2));
        assert!(!st.node_unlocked(&vm, 3));
        assert!(!st.node_unlocked(&vm, 4));

        vm.set_var_b(12, 1);
        vm.set_var_b(32, 1);
        vm.set_var_b(62, 1);
        assert!(st.node_unlocked(&vm, 3));

        vm.set_g(17, 0);
        vm.set_g(21, 2);
        assert!(!st.press(&mut vm, 0xf01));
        assert_eq!(vm.var_b(71), 1);
        assert!(st.press(&mut vm, 0x1000));
        assert_eq!(vm.var_g(13).int(), 0);

        vm.set_var_b(14, 1);
        assert!(st.node_unlocked(&vm, 4));
    }

    #[test]
    fn ch8_ability_flow() {
        let mut vm = test_vm();
        let mut st = ReasoningState::new(7);
        assert!(st.supported());
        assert!(st.node_unlocked(&vm, 0));
        assert!(!st.node_unlocked(&vm, 1));
        assert!(st.press(&mut vm, 0x102));
        assert_eq!(vm.var_g(17).int(), 1);
        assert_eq!(vm.var_g(21).int(), 2);

        vm.set_g(17, 0);
        vm.set_g(21, 0);
        assert_eq!(st.hit(&vm, 400, 190), Some(0xa00));
        assert!(st.press(&mut vm, 0xa00));
        assert_eq!(vm.var_g(13).int(), 0);
    }

    #[test]
    fn ch9_and_ch10_flow() {
        let mut vm = test_vm();
        let mut st = ReasoningState::new(8);
        assert!(st.supported());
        assert!(st.node_unlocked(&vm, 0));
        assert!(!st.node_unlocked(&vm, 1));
        vm.set_var_b(10, 1);
        assert!(st.node_unlocked(&vm, 1));
        vm.set_g(17, 0);
        vm.set_g(21, 1);
        assert!(!st.press(&mut vm, 0xf02));
        assert_eq!(vm.var_b(41), 1);
        assert!(!st.press(&mut vm, 0xf08));
        assert_eq!(vm.var_b(46), 1);
        assert_eq!(st.hit(&vm, 900, 420), Some(0x1000));
        assert!(st.press(&mut vm, 0x1000));
        assert_eq!(vm.var_g(13).int(), 0);

        let mut st10 = ReasoningState::new(9);
        assert!(st10.supported());
        vm.set_g(17, 0);
        vm.set_g(21, 3);
        vm.set_var_b(21, 0);
        assert!(!st10.press(&mut vm, 0xf01));
        assert_eq!(vm.var_b(31), 1);
        assert!(st10.press(&mut vm, 0x1000));
        assert_eq!(vm.var_g(13).int(), 1);
    }

    #[test]
    fn ch6_word_slots_and_ime_flow() {
        let mut vm = test_vm();
        vm.set_g(21, -1);
        let mut st = ReasoningState::new(5);
        assert!(st.supported());
        assert_eq!(st.hit(&vm, 180, 120), Some(0));
        assert!(st.press(&mut vm, 0));
        assert_eq!(vm.var_g(21).int(), 0);
        assert!(!st.wants_text(&vm));

        // Word-slot ordering + clear + answer.
        assert_eq!(st.hit(&vm, 820, 460), Some(0xa02));
        assert!(!st.press(&mut vm, 0xa02)); // 三郎 -> 1
        assert!(!st.press(&mut vm, 0xa01)); // 二郎 -> 2
        assert!(!st.press(&mut vm, 0xa00)); // 一郎 -> 3
        assert!(!st.press(&mut vm, 0xa03)); // 四郎 -> 4
        assert_eq!(ch6_word_text(&vm), "三郎､二郎､一郎､四郎");
        assert_eq!(st.hit(&vm, 1140, 610), Some(0x500));
        assert!(st.press(&mut vm, 0x500));
        assert_eq!(vm.var_g(13).int(), 0);
        assert_eq!(vm.var_g(16).int(), 1);
        assert_eq!(st.hit(&vm, 1050, 635), Some(0xb00));
        assert!(!st.press(&mut vm, 0xb00));
        assert_eq!(ch6_word_text(&vm), "");

        // Free-text IME input with backspace and ASCII-to-fullwidth matching.
        assert!(st.press(&mut vm, 4));
        assert!(st.wants_text(&vm));
        assert!(st.type_text(&mut vm, "black!"));
        assert_eq!(vm_str(&vm, 2), "black!");
        assert!(st.type_text(&mut vm, "\u{8}"));
        assert_eq!(vm_str(&vm, 2), "black");
        assert!(st.press(&mut vm, 0x500));
        assert_eq!(vm.var_g(16).int(), 1);

        // Q4 diagram flip, hint, give up, and mode switch.
        assert_eq!(st.hit(&vm, 400, 350), Some(0xc00));
        assert!(!st.press(&mut vm, 0xc00));
        assert_eq!(vm.var_b(50), 1);
        assert_eq!(st.hit(&vm, 1110, 540), Some(0x600));
        assert!(st.press(&mut vm, 0x600));
        assert_eq!(vm.var_g(13).int(), 1);
        assert_eq!(st.hit(&vm, 1200, 540), Some(0x700));
        assert!(st.press(&mut vm, 0x700));
        assert_eq!(vm.var_g(13).int(), 2);
        assert_eq!(st.hit(&vm, 100, 460), Some(0x200));
        assert!(st.press(&mut vm, 0x200));
        assert_eq!(vm.var_b(10), 1);
        assert_eq!(st.hit(&vm, 100, 460), Some(0x300));
        assert!(st.press(&mut vm, 0x300));
        assert_eq!(vm.var_b(10), 0);
    }

    #[test]
    fn ch7_reanswer_and_cards_flow() {
        let mut vm = test_vm();
        vm.bytes.resize(1020, 0);
        let mut st = ReasoningState::new(6);
        assert!(st.supported());

        // Clicking node 2 prefills the original answer, which returns g[16]=1.
        assert!(st.press(&mut vm, 2));
        assert_eq!(vm_str(&vm, 0), CH6_ANS_Q2);
        assert!(st.press(&mut vm, 0x500));
        assert_eq!(vm.var_g(16).int(), 1);

        // Replacing with the new answer returns g[16]=2.
        assert!(!st.press(&mut vm, 0x800));
        assert_eq!(vm_str(&vm, 0), "");
        assert!(st.type_text(&mut vm, CH7_ANS_Q2));
        assert!(st.press(&mut vm, 0x500));
        assert_eq!(vm.var_g(16).int(), 2);

        // Q7 answer check.
        assert!(st.press(&mut vm, 7));
        assert!(st.type_text(&mut vm, CH7_ANS_Q7));
        assert!(st.press(&mut vm, 0x500));
        assert_eq!(vm.var_g(16).int(), 1);

        // Phone cards.
        assert_eq!(st.hit(&vm, 100, 410), Some(0x200));
        assert!(!st.press(&mut vm, 0x200));
        assert_eq!(vm.var_g(21).int(), 8);
        assert_eq!(st.hit(&vm, 500, 150), Some(0xe00));
        assert!(st.press(&mut vm, 0xe00));
        assert_eq!(vm.var_g(13).int(), 0);

        // Hint button is gated by b[1010] == 1.
        assert_eq!(st.hit(&vm, 1110, 540), None);
        vm.set_var_b(1010, 1);
        assert_eq!(st.hit(&vm, 1110, 540), Some(0x600));
        assert!(!st.press(&mut vm, 0x600));
        assert_eq!(vm.var_g(21).int(), 10);
        assert_eq!(st.hit(&vm, 500, 300), Some(0xd01));
        assert!(st.press(&mut vm, 0xd01));
        assert_eq!(vm.var_g(13).int(), 1);
    }

    #[test]
    fn shinsounoise_reasoning_draws_all_supported_chapters() {
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = silky_format::game::Game::open(&folder).unwrap();
        let mut s = Session::new(
            game,
            crate::Config {
                language: crate::Language::Japanese,
                ..Default::default()
            },
            None,
            "start.mes",
        )
        .unwrap();
        s.vm.g.resize(100, silky_vm::Value::Int(0));
        s.vm.bytes.resize(1020, 0);
        for ch in 0..=9 {
            let st = ReasoningState::new(ch);
            if matches!(ch, 5 | 6) {
                s.vm.set_var_b(10, 0);
                for sel in [0, 4, 6] {
                    s.vm.set_g(21, sel);
                    let mut canvas = s.renderer.canvas();
                    draw(&mut canvas, &mut s.rt.assets, &s.vm, &st, &s.ui, None).unwrap();
                    assert!(
                        canvas.rgba.iter().any(|&p| p != 0),
                        "chapter {ch} sel {sel} blank"
                    );
                }
                if ch == 6 {
                    for sel in [7, 8, 10] {
                        s.vm.set_g(21, sel);
                        let mut canvas = s.renderer.canvas();
                        draw(&mut canvas, &mut s.rt.assets, &s.vm, &st, &s.ui, None).unwrap();
                        assert!(
                            canvas.rgba.iter().any(|&p| p != 0),
                            "chapter {ch} sel {sel} blank"
                        );
                    }
                }
                s.vm.set_var_b(10, 1);
                s.vm.set_g(21, 0);
                let mut canvas = s.renderer.canvas();
                draw(&mut canvas, &mut s.rt.assets, &s.vm, &st, &s.ui, None).unwrap();
                assert!(
                    canvas.rgba.iter().any(|&p| p != 0),
                    "chapter {ch} mode 1 blank"
                );
                s.vm.set_var_b(10, 0);
                continue;
            }
            // Question view
            s.vm.set_g(17, 0);
            s.vm.set_g(21, if ch == 9 { 3 } else { 0 });
            let mut canvas = s.renderer.canvas();
            draw(&mut canvas, &mut s.rt.assets, &s.vm, &st, &s.ui, None).unwrap();
            assert!(canvas.rgba.iter().any(|&p| p != 0), "chapter {ch} blank");
            // Right-side floorplan/reference tab
            s.vm.set_g(17, 1);
            s.vm.set_g(21, 0);
            let mut canvas = s.renderer.canvas();
            draw(&mut canvas, &mut s.rt.assets, &s.vm, &st, &s.ui, None).unwrap();
            assert!(
                canvas.rgba.iter().any(|&p| p != 0),
                "chapter {ch} right tab blank"
            );
        }
    }

    #[test]
    fn shinsounoise_cleared_title_and_ending_sheet() {
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = silky_format::game::Game::open(&folder).unwrap();
        let mut s = Session::new(
            game,
            crate::Config {
                language: crate::Language::Japanese,
                ..Default::default()
            },
            None,
            "start.mes",
        )
        .unwrap();
        for b in 1002..=1009 {
            s.vm.set_var_b(b, 1);
        }
        let cleared = (1002..=1009).all(|b| s.vm.var_b(b) != 0);
        assert!(cleared);
        for extras in [false, true] {
            let t = crate::games::shinsounoise::title::Title::settled(extras, cleared);
            let mut canvas = s.renderer.canvas();
            t.draw(&mut canvas, &mut s.rt.assets, &s.ui).unwrap();
            assert!(canvas.rgba.iter().any(|&p| p != 0));
        }
    }

    #[test]
    fn shinsounoise_all_reasoning_and_ending_scripts_run_cleanly() {
        use crate::games::shinsounoise::Pause as ShinsouPause;
        use crate::games::GamePause;
        use crate::host::Pause;
        use silky_vm::Stop;

        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let scripts = [
            "S01-21.MES",
            "S02-17.MES",
            "S03-25.MES",
            "S04-19.MES",
            "S05-29.MES",
            "S06-10.MES",
            "S06-13.MES",
            "S06-20.MES",
            "S07-22.MES",
            "S_SCENE_E01.MES",
        ];
        for script in scripts {
            let game = silky_format::game::Game::open(&folder).unwrap();
            let mut s = Session::new(
                game,
                crate::Config {
                    language: crate::Language::Japanese,
                    ..Default::default()
                },
                None,
                "start.mes",
            )
            .unwrap();
            // Boot through start.mes until Title so library functions are defined.
            for _ in 0..5_000 {
                let stop = s.vm.run(&mut s.rt, 200_000).unwrap();
                match stop {
                    Stop::Yield => match s.rt.play.pause.take() {
                        Some(Pause::Title) => break,
                        Some(Pause::Movie) => {
                            let answer = !s.rt.movie_answers_skip();
                            s.rt.answer_movie(&mut s.vm, answer);
                        }
                        Some(Pause::Transition(_)) | Some(Pause::Frame) => {
                            s.rt.scene.effects.settle();
                        }
                        _ => {}
                    },
                    Stop::Ended | Stop::Budget => break,
                    Stop::Options => {
                        let numbers: Vec<i32> =
                            s.vm.options().iter().map(|(_, v)| v.int()).collect();
                        s.rt.begin_options(&numbers);
                        s.vm.run_all_options().unwrap();
                    }
                }
            }
            s.rt.unhandled.clear();
            let handled_before = s.rt.handled;
            let loaded = s.rt.assets.script(script).unwrap();
            s.vm.jump_script(script, loaded);
            let mut choice_cycle: std::collections::HashMap<(u32, usize), usize> =
                Default::default();
            let max_steps = 40_000usize;
            let mut finished = false;
            let mut reasoning_pauses = 0usize;
            let mut text_lines = 0usize;
            let mut last_script = s.vm.script_name().unwrap_or("").to_string();
            for _ in 0..max_steps {
                let stop =
                    s.vm.run(&mut s.rt, 200_000)
                        .unwrap_or_else(|e| panic!("{script}: vm error in {last_script}: {e}"));
                if let Some(cur) = s.vm.script_name() {
                    last_script = cur.to_string();
                }
                match stop {
                    Stop::Yield => match s.rt.play.pause.take() {
                        Some(Pause::Text { .. }) => {
                            text_lines += 1;
                        }
                        Some(Pause::Transition(_)) | Some(Pause::Frame) => {
                            s.rt.scene.effects.settle();
                        }
                        Some(Pause::Choice) => {
                            let n = s.rt.play.choices.len().max(1);
                            let key = (s.vm.pc(), n);
                            let entry = choice_cycle.entry(key).or_insert(0);
                            let pick = *entry % n;
                            *entry += 1;
                            s.rt.answer_choice(&mut s.vm, pick);
                        }
                        Some(Pause::Game(GamePause::ShinsouNoise(ShinsouPause::Reasoning))) => {
                            reasoning_pauses += 1;
                            if reasoning_pauses > 500 {
                                let ch = s.rt.play.shinsou_reasoning.as_ref().map(|r| r.chapter);
                                panic!(
                                    "{script}: stuck in reasoning ch={ch:?} g17={} g21={} g13={} g16={} b10={} b25={} b35={} b45={} b55={} b65={} b75={}",
                                    s.vm.var_g(17).int(),
                                    s.vm.var_g(21).int(),
                                    s.vm.var_g(13).int(),
                                    s.vm.var_g(16).int(),
                                    s.vm.var_b(10),
                                    s.vm.var_b(25),
                                    s.vm.var_b(35),
                                    s.vm.var_b(45),
                                    s.vm.var_b(55),
                                    s.vm.var_b(65),
                                    s.vm.var_b(75),
                                );
                            }
                            if let Some(st) = &mut s.rt.play.shinsou_reasoning {
                                headless_step(st, &mut s.vm);
                            }
                            s.rt.answer_extras(&mut s.vm, 0);
                        }
                        Some(Pause::Game(GamePause::ShinsouNoise(ShinsouPause::Phone))) => {
                            s.rt.answer_extras(&mut s.vm, 0)
                        }
                        Some(Pause::Game(GamePause::ShinsouNoise(ShinsouPause::Logo))) => {}
                        Some(Pause::Game(GamePause::ShinsouNoise(ShinsouPause::Omake(_))))
                        | Some(Pause::Extras(_)) => {
                            s.rt.answer_extras(&mut s.vm, -1);
                        }
                        Some(Pause::Title) => {
                            finished = true;
                            break;
                        }
                        Some(Pause::Movie) => {
                            let answer = !s.rt.movie_answers_skip();
                            s.rt.answer_movie(&mut s.vm, answer);
                        }
                        Some(Pause::Quit) => {
                            finished = true;
                            break;
                        }
                        Some(_) | None => {}
                    },
                    Stop::Options => {
                        let numbers: Vec<i32> =
                            s.vm.options().iter().map(|(_, v)| v.int()).collect();
                        let kept = if s.rt.options_pending() {
                            std::mem::take(&mut s.vm.option_labels)
                        } else {
                            Vec::new()
                        };
                        s.rt.begin_options(&numbers);
                        s.vm.run_all_options()
                            .unwrap_or_else(|e| panic!("{script}: options error: {e}"));
                        s.vm.option_labels = kept;
                    }
                    Stop::Ended => {
                        finished = true;
                        break;
                    }
                    Stop::Budget => {
                        panic!("{script}: hit VM step budget in {last_script}");
                    }
                }
                if !last_script.eq_ignore_ascii_case(script)
                    && !last_script.eq_ignore_ascii_case("liblary.lib")
                    && text_lines > 0
                    && s.rt.play.pause.is_none()
                    && !s
                        .rt
                        .play
                        .shinsou_reasoning
                        .as_ref()
                        .is_some_and(|r| r.visible)
                {
                    finished = true;
                    break;
                }
            }
            let delta = s.rt.handled - handled_before;
            assert!(
                finished,
                "{script}: did not finish within {max_steps} pauses (last={last_script}, lines={text_lines}, reasoning={reasoning_pauses}, delta={delta})"
            );
            assert!(
                s.rt.unhandled.is_empty(),
                "{script}: unhandled engine calls: {:?}",
                s.rt.unhandled
            );
            println!(
                "OK {script} (delta_handled={delta}, lines={text_lines}, reasoning={reasoning_pauses}, end={last_script})"
            );
        }
    }

    #[test]
    fn ch6_arrow_navigation() {
        use crate::games::apeiria::keys::Arrow;
        let mut vm = test_vm();
        vm.set_g(21, 0);
        let st = ReasoningState::new(5);

        // Initial focus moves to node 0 in mode 0.
        let p = st.arrow(&vm, None, Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0));

        // Down from node 0 goes to node 5; Up from node 5 goes back to 0.
        let p = st.arrow(&vm, Some(0), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(5));
        let p = st.arrow(&vm, Some(5), Arrow::Up).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0));

        // Right from node 0 with sel == 0 focuses word slot 0 (0xa00).
        let p = st.arrow(&vm, Some(0), Arrow::Right).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0xa00));
        // Right across word slots, Left back to 0xa00 then 0x200.
        let p = st.arrow(&vm, Some(0xa00), Arrow::Right).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0xa01));
        let p = st.arrow(&vm, Some(0xa00), Arrow::Left).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x200));

        // Down from word slot goes to hint (0x600); Right goes to give-up (0x700).
        let p = st.arrow(&vm, Some(0xa00), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x600));
        let p = st.arrow(&vm, Some(0x600), Arrow::Right).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x700));

        // With all 4 slots filled, Down from 0x600 focuses answer (0x500), Left goes to clear (0xb00).
        for k in 0..4 {
            vm.set_var_b(20 + k, (k + 1) as u8);
        }
        let p = st.arrow(&vm, Some(0x600), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x500));
        let p = st.arrow(&vm, Some(0x500), Arrow::Left).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0xb00));

        // Mode 1 initial focus moves to 0x100.
        vm.set_var_b(10, 1);
        let p = st.arrow(&vm, None, Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x100));
        let p = st.arrow(&vm, Some(0x104), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x300));
    }

    #[test]
    fn ch7_arrow_navigation() {
        use crate::games::apeiria::keys::Arrow;
        let mut vm = test_vm();
        vm.bytes.resize(1200, 0);
        vm.set_g(21, 2);
        let st = ReasoningState::new(6);

        // Initial focus moves to node 0.
        let p = st.arrow(&vm, None, Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0));

        // Hint button is gated by b[1010] == 1 in ch6.
        let p = st.arrow(&vm, Some(0), Arrow::Right).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x700));
        vm.set_var_b(1010, 1);
        let p = st.arrow(&vm, Some(0), Arrow::Right).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x600));

        // Node 7 <-> phone (0x200) <-> mode switch (0x300).
        let p = st.arrow(&vm, Some(4), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(7));
        let p = st.arrow(&vm, Some(7), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x200));
        let p = st.arrow(&vm, Some(0x200), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x300));

        // Phone cards (sel == 8): 0 -> 0xe00 -> 0xe01 -> 0x700.
        vm.set_g(21, 8);
        let p = st.arrow(&vm, Some(0), Arrow::Right).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0xe00));
        let p = st.arrow(&vm, Some(0xe00), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0xe01));
        let p = st.arrow(&vm, Some(0xe01), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x700));
        let p = st.arrow(&vm, Some(0xe00), Arrow::Left).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0));

        // Hint cards (sel == 10): 0 -> 0xd00 -> 0xd01 -> 0x700.
        vm.set_g(21, 10);
        let p = st.arrow(&vm, Some(0), Arrow::Right).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0xd00));
        let p = st.arrow(&vm, Some(0xd00), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0xd01));
        let p = st.arrow(&vm, Some(0xd01), Arrow::Down).unwrap();
        assert_eq!(st.hit(&vm, p.0, p.1), Some(0x700));
    }
}
