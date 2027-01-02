//! なないろリンカネーション.
//!
//! See `docs/games/nanairo.md`.

mod animator;
mod calendar;
pub(crate) mod cg;
mod cg_table;
pub mod cgmode;
pub(crate) mod commands;
pub(crate) mod dialog;
mod drag;
pub(crate) mod effects;
mod ending;
pub(crate) mod figures;
pub mod keys;
pub mod mode;
pub mod music;
pub mod panel;
pub mod program;
pub(crate) mod records;
pub mod saveload;
pub mod scene;
pub(crate) mod session;
pub mod settings;
mod settings_keys;
pub(crate) mod stage;
pub mod toolbar;
mod ui;
pub mod video;
pub(crate) mod voice;
pub(crate) mod window;

/// The `HEffect` volume a new install has, of 267; no screen of the game
/// sets it.
pub(crate) const HEFFECT_DEFAULT: i32 = 267;

/// The amplitude gain of the `HEffect` channels at volume `v` (0..=267):
/// unlike the music, effect and voice volumes this one is an attenuation
/// of `(v - 267) * 35` in 1/100 dB, not scaled by the master volume, so the
/// default is full volume.
pub(crate) fn heffect_gain(v: i32) -> f32 {
    let att = (v.min(267) - 267) * 35;
    10f32.powf(att as f32 / 2000.0)
}

/// Sprite of the sheet the calendar and the ending overlay draw from.
pub const SHEET_STORE: i32 = 3;
/// Sprite of the backgrounds and pictures, under the standing characters.
pub const BACKGROUND_SPRITE: i32 = 2;

/// The settings of a new install.
pub(crate) fn defaults(s: &mut crate::system::Settings) {
    // なないろリンカネーション's own configuration: the colour and
    // transparency of a new install, each of 268.
    use crate::games::nanairo::window::{ALPHA, COLOUR, SCALE};
    s.window_color = COLOUR.map(|c| c as f32 / SCALE as f32);
    s.window_opacity = (SCALE - ALPHA) as f32 / SCALE as f32;
    // The music volume of a new install is 200 on a bar of 267.
    s.music = 200.0 / 267.0;
    // The effect volume starts at the bar's end (267 of 267).
    s.effects = 1.0;
    voice::defaults(s);
    // Skip and auto stay on through a selection unless switched
    // off (`/Config/SkipContinue/Enable` and
    // `/Config/AutoContinue/Enable` read 1 when not set).
    s.keep_skip_after_choices = true;
    s.keep_auto_after_choices = true;
    // The message window is fixed (`/Config/MesWnd/IsMove` is 0 in
    // a new install's configuration) and the balloons of the
    // window buttons are on (`/Config/MesHelp/Enable` reads 1 when
    // not set).
    s.fixed_window = true;
    s.tooltips = true;
    // The speeds of a new install, each of 205, and a click does not
    // cut the voice (`/Config/Voice/CickEnd` reads 0).
    s.text_speed = 102.0 / 205.0;
    s.auto_speed = 100.0 / 205.0;
    s.skip_speed = 200.0 / 205.0;
    s.cut_voice = false;
}

/// The game's title menu sheet and message window buttons.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.load_common_bar(assets)?;
    layout.sheet_title = Some(crate::ui::SheetTitle::load_nanairo(assets)?);
    layout.nanairo = Some(window::Bar::load(assets)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heffect_volume_is_full_by_default() {
        assert_eq!(heffect_gain(HEFFECT_DEFAULT), 1.0);
        // 100 below the top: -3500, -35 dB.
        assert!((heffect_gain(167) - 10f32.powf(-1.75)).abs() < 1e-6);
    }
}

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback::OWN,
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: window::text_layout,
    defaults,
    voice_group: |file| voice::speaker(file).unwrap_or(crate::system::VOICE_GROUPS - 1),
    global_bytes: &[],
    saves: crate::games::SaveRules {
        auto_slots: 20,
        auto_newest_first: true,
        quick_stack: true,
        // The original keeps the whole picture: the load screen shows it
        // behind the rows.
        thumb: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    },
    save_records: false,
    after_load: |_, _| {},
    layout: load_layout,
    star_thumbs: false,
    savenote: true,
    screens: crate::games::ScreensLook::Nanairo,
    nothing_to_do: commands::nothing_to_do,
};
