//! Message window layout and default settings for 背徳と欲望の間で.

use crate::assets::Language;
use crate::render::{TextEdge, TextLayout};
use crate::system::Settings;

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
