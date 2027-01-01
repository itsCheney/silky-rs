//! Message window layout, interactive button bar, portrait crop, and default
//! settings for 背徳と欲望の間で.

use silky_format::area::{self, Area};

use crate::assets::{Assets, HelpLines, Language};
use crate::canvas::Canvas;
use crate::games::doujin::window::draw_tooltip;
use crate::render::{TextEdge, TextLayout};
use crate::system::Settings;
use crate::text::TextRenderer;
use crate::ui::{bar, Button, Ui};
use crate::Result;

pub const SHEET: &str = "message_p.akb";
pub const TOP: i32 = 500;
pub const BAND: (u32, u32, u32, u32) = (0, 0, 1280, 250);
pub const PATTERN: (u32, u32, u32, u32) = (0, 250, 1280, 250);
pub const NAME_LEFT: f32 = 192.0;
pub const NAME_BASELINE: f32 = 558.0;

/// Portrait placement on screen (`MesFace`, 0.5x scale of a 460 x 560 crop).
pub const PORTRAIT_AT: (f32, f32) = (0.0, 440.0);
pub const PORTRAIT_SCALE: f32 = 0.5;

/// Recording indicator cell on `message_p.akb` (shown while `CRecSceneMode` is recording).
const REC_CELL: (u32, u32, u32, u32) = (679, 564, 44, 43);
const REC_AT: (i32, i32) = (1030, 616);

/// Per-character source crop `(x, y, 460, 560)` for `MesFace` (`Game.12`).
pub(crate) fn portrait_window(body: &str) -> (u32, u32, u32, u32) {
    let lower = body.to_ascii_lowercase();
    let (x, y) = if lower.starts_with("ko") {
        (824, 184)
    } else if lower.starts_with("ky") {
        (818, 0)
    } else if lower.starts_with('m') {
        (810, 244)
    } else if lower.starts_with('r') {
        (799, 30)
    } else if lower.starts_with('d') {
        (775, 20)
    } else {
        (787, 104)
    };
    (x, y, 460, 560)
}

/// Button specification: `(area_id, bar_id, dst_x, dst_y_rel, src_x, src_y, w, h)`.
const BUTTONS: &[(i32, i32, i32, i32, u32, u32, u32, u32)] = &[
    (0, bar::SKIP_ALL, 1088, 30, 258, 728, 86, 30),
    (1, bar::SKIP, 1088, 63, 86, 728, 86, 30),
    (2, bar::REC_SCENE, 1088, 154, 602, 728, 86, 30),
    (3, bar::CONFIG, 1088, 187, 0, 728, 86, 30),
    (4, bar::NEXT_CHOICE, 1177, 30, 344, 728, 86, 30),
    (5, bar::AUTO, 1177, 63, 430, 728, 86, 30),
    (6, bar::BACKLOG, 1177, 154, 172, 728, 86, 30),
    (7, bar::LOOP_VOICE, 1177, 187, 516, 728, 86, 30),
    (8, bar::SAVE, 631, 201, 679, 500, 89, 16),
    (9, bar::QUICK_SAVE, 722, 201, 768, 500, 89, 16),
    (10, bar::LOAD, 814, 201, 857, 500, 89, 16),
    (11, bar::QUICK_LOAD, 905, 201, 946, 500, 89, 16),
    (12, bar::VOICE, 1146, 95, 811, 564, 58, 58),
    (13, bar::HIDE, 1030, 32, 927, 564, 37, 37),
];

/// Interactive message window button bar loaded from `mes.area`.
pub struct Bar {
    buttons: Vec<(i32, Area, (i32, i32), (u32, u32, u32, u32))>,
    help: Option<HelpLines>,
}

impl Bar {
    pub fn load(assets: &Assets) -> Result<Self> {
        let parsed = area::parse(&assets.data("mes.area")?).unwrap_or_default();
        let mut buttons = Vec::with_capacity(BUTTONS.len());
        for &(area_id, bar_id, dx, dy, sx, sy, w, h) in BUTTONS {
            let area = parsed
                .iter()
                .find(|a| a.id == area_id)
                .map(|a| Area {
                    id: a.id,
                    left: a.left,
                    top: a.top + TOP,
                    right: a.right,
                    bottom: a.bottom + TOP,
                })
                .unwrap_or(Area {
                    id: area_id,
                    left: dx,
                    top: TOP + dy,
                    right: dx + w as i32,
                    bottom: TOP + dy + h as i32,
                });
            buttons.push((bar_id, area, (dx, TOP + dy), (sx, sy, w, h)));
        }
        Ok(Self {
            buttons,
            help: HelpLines::load(assets, "MesButtonHelp"),
        })
    }

    pub fn hit(&self, ui: &Ui, x: i32, y: i32) -> Option<Button> {
        let wy = y - ui.window.shift;
        self.buttons
            .iter()
            .find(|(id, a, ..)| a.contains(x, wy) && ui.enabled(Button::Bar(*id)))
            .map(|&(id, ..)| Button::Bar(id))
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        assets: &mut Assets,
        ui: &Ui,
        help: Option<(&TextRenderer, Language)>,
    ) -> Result<()> {
        let sheet = assets.image(SHEET)?;
        let shift = ui.window.shift;
        for &(id, _, (dx, dy), (sx, sy, w, h)) in &self.buttons {
            let b = Button::Bar(id);
            let active = match id {
                bar::AUTO => ui.auto,
                bar::SKIP => ui.skip && !ui.skip_all,
                bar::SKIP_ALL => ui.skip && ui.skip_all,
                bar::LOOP_VOICE => ui.loop_voice,
                bar::REC_SCENE => ui.rec_active,
                _ => false,
            };
            let state = ui.state(b, ui.enabled(b), active) as u32;
            let row_y = sy + h * state.min(3);
            if row_y + h <= sheet.height {
                canvas.draw_part(&sheet, (sx, row_y, w, h), dx, dy + shift, false, 255);
            } else {
                canvas.draw_part(&sheet, (sx, sy, w, h), dx, dy + shift, false, 255);
            }
        }
        if ui.rec_active {
            let frame = (ui.clock / 250 % 3) as u32;
            let (sx, sy, w, h) = REC_CELL;
            let fy = sy + h * frame;
            if fy + h <= sheet.height {
                canvas.draw_part(
                    &sheet,
                    (sx, fy, w, h),
                    REC_AT.0,
                    REC_AT.1 + shift,
                    false,
                    255,
                );
            }
        }
        if let (Some((tr, language)), Some(Button::Bar(id))) = (help, ui.hover) {
            if let Some(&(_, mut a, ..)) = self.buttons.iter().find(|(i, ..)| *i == id) {
                a.top += shift;
                a.bottom += shift;
                draw_tooltip(canvas, ui, tr, language, self.help.as_ref(), (id, a));
            }
        }
        Ok(())
    }
}

/// Vertical shift from [`TOP`] after dragging from `press_y` (starting at
/// `from`) to `y`, keeping the window between `y = 10` and `TOP`.
pub fn dragged(press_y: i32, from: i32, y: i32) -> i32 {
    (from + y - press_y).clamp(10 - TOP, 0)
}

/// Whether `(x, y)` lies on the message window band (at its current shifted y).
pub fn on_window(ui: &Ui, x: i32, y: i32) -> bool {
    let top = TOP + ui.window.shift;
    (0..crate::SCREEN_WIDTH as i32).contains(&x) && y >= top && y < top + 220
}

/// Text layout read from `haitoku.exe` (`CMesWnd`): window top `y = 500`,
/// text rect `x = 192..1032` (`w = 840`), `y = 570..666`, font 28 (glyph 24),
/// line step 33 px.
pub(crate) fn text_layout(_: Language) -> TextLayout {
    TextLayout {
        left: 192.0,
        baseline: 594.0,
        width: 840.0,
        line: 33.0,
        size: 24.0,
        wide_advance: 28.0 / 24.0,
        edge: TextEdge::Drop,
        cells: true,
    }
}

/// Default settings of a fresh install, read from `haitoku.exe`:
/// window colour/alpha `86 / 239`, text speed `158 / 226`, auto speed
/// `190 / 226`, music `287 / 435`, effects `395 / 435`, voice `435 / 435`.
pub(crate) fn defaults(s: &mut Settings) {
    let grey = 86.0 / 239.0;
    s.window_color = [grey; 3];
    s.window_opacity = (239.0 - 86.0) / 239.0;
    s.text_speed = 158.0 / 226.0;
    s.auto_speed = 190.0 / 226.0;
    s.skip_speed = 1.0;
    s.music = 287.0 / 435.0;
    s.effects = 395.0 / 435.0;
    s.voice = 1.0;
    s.cut_voice = false;
    s.fixed_window = false;
    s.tooltips = true;
    s.keep_auto_after_choices = true;
    s.keep_skip_after_choices = true;
    s.auto_save_at_choices = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_match_executable() {
        let mut s = Settings::default();
        defaults(&mut s);
        assert!((s.window_opacity - 153.0 / 239.0).abs() < 1e-6);
        assert!((s.music - 287.0 / 435.0).abs() < 1e-6);
        assert!((s.effects - 395.0 / 435.0).abs() < 1e-6);
        assert!((s.text_speed - 158.0 / 226.0).abs() < 1e-6);
        assert!(!s.fixed_window);
    }

    #[test]
    fn dragged_clamps_between_top_and_default() {
        assert_eq!(dragged(600, 0, 500), -100);
        assert_eq!(dragged(600, 0, 700), 0);
        assert_eq!(dragged(600, 0, -900), 10 - TOP);
    }

    #[test]
    fn portrait_crops_match_character_prefixes() {
        assert_eq!(portrait_window("ko01.akb"), (824, 184, 460, 560));
        assert_eq!(portrait_window("ky01.akb"), (818, 0, 460, 560));
        assert_eq!(portrait_window("m01.akb"), (810, 244, 460, 560));
        assert_eq!(portrait_window("r01.akb"), (799, 30, 460, 560));
        assert_eq!(portrait_window("d01.akb"), (775, 20, 460, 560));
        assert_eq!(portrait_window("y01.akb"), (787, 104, 460, 560));
    }
}
