//! 背徳と欲望の間で ～罪悪に濡れるオンナ～ (Silky's SAKURA, 2020).
//!
//! See `docs/games/haitoku.md`.

pub mod backlog;
pub(crate) mod commands;
pub mod config;
pub mod dialog;
pub mod effects;
pub mod logwnd;
pub mod omake;
pub mod saveload;
mod session;
pub mod staff;
pub mod tables;
pub mod title;
pub(crate) mod window;

/// 背徳と欲望の間で's own pauses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pause {
    /// Extras screens (`Game.30`..`33`): `0` Scene, `1` CG, `2` Music, `3` RecScene.
    Omake(u8),
    /// Ending staff roll (`Game.34`).
    Staff,
}

/// 背徳と欲望の間で's own screens.
pub enum Screen {
    Config(config::Config),
    SaveLoad(saveload::SaveLoad),
    Backlog(backlog::Backlog),
    LogWindow(logwnd::LogWindow),
    Omake(omake::Omake),
    Staff(staff::Staff),
}

/// Voice slider index for a voice file name: `hi_a` (0, 神谷愛美),
/// `hi_b` (1, 桐生心), `hi_c` (2, 加納涼子), and other voices (3).
pub(crate) fn voice_group_of(name: &str) -> usize {
    let lower = name.to_ascii_lowercase();
    let b = lower.as_bytes();
    if b.len() >= 4 && &b[..3] == b"hi_" {
        match b[3] {
            b'a' => 0,
            b'b' => 1,
            b'c' => 2,
            _ => 3,
        }
    } else {
        3
    }
}

/// Loads the game's title menu sheet and common window bar.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.load_common_bar(assets)?;
    layout.sheet_title = Some(title::load(assets)?);
    layout.haitoku = Some(window::Bar::load(assets)?);
    Ok(())
}

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: window::text_layout,
    defaults: window::defaults,
    voice_group: voice_group_of,
    global_bytes: &[3000..3400],
    saves: crate::games::SaveRules {
        auto_slots: 20,
        auto_newest_first: true,
        quick_stack: true,
        thumb: saveload::THUMB,
    },
    save_records: true,
    after_load: |_, _| {},
    layout: load_layout,
    star_thumbs: false,
    savenote: true,
    screens: crate::games::ScreensLook::Common,
    nothing_to_do: commands::nothing_to_do,
};
