//! Message window layout, buttons, and default settings for 背徳と欲望の間で.

use crate::assets::Language;
use crate::canvas::Canvas;
use crate::render::{TextEdge, TextLayout};
use crate::system::Settings;
use silky_format::akb::Image;

pub const SHEET: &str = "message_p.akb";
pub const TOP: i32 = 500;
pub const BAND: (u32, u32, u32, u32) = (0, 0, 1280, 250);
pub const PATTERN: (u32, u32, u32, u32) = (0, 250, 1280, 250);
pub const NAME_LEFT: f32 = 192.0;
pub const NAME_BASELINE: f32 = 558.0;

/// Window buttons in `message_p.akb`: `(dst_x, dst_y_rel, src_x, src_y, w, h)`.
const BUTTONS: &[(i32, i32, u32, u32, u32, u32)] = &[
    (1088, 30, 258, 728, 86, 30),  // All Skip
    (1088, 63, 86, 728, 86, 30),   // Skip
    (1088, 154, 602, 728, 86, 30), // RecScene
    (1088, 187, 0, 728, 86, 30),   // System
    (1177, 30, 344, 728, 86, 30),  // Jump
    (1177, 63, 430, 728, 86, 30),  // Auto
    (1177, 154, 172, 728, 86, 30), // Log
    (1177, 187, 516, 728, 86, 30), // Loop Voice
    (631, 201, 679, 500, 89, 16),  // SAVE
    (722, 201, 768, 500, 89, 16),  // Q_SAVE
    (814, 201, 857, 500, 89, 16),  // LOAD
    (905, 201, 946, 500, 89, 16),  // Q_LOAD
    (1146, 95, 811, 564, 58, 58),  // Voice Replay
    (1030, 32, 927, 564, 37, 37),  // Hide Window
];

/// Draws the message window's buttons in their idle state onto `canvas`.
pub(crate) fn draw_buttons(canvas: &mut Canvas, parts: &std::sync::Arc<Image>) {
    for &(dx, dy, sx, sy, w, h) in BUTTONS {
        canvas.draw_part(parts, (sx, sy, w, h), dx, TOP + dy, false, 255);
    }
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
}
