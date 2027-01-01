//! 背徳と欲望の間で ～罪悪に濡れるオンナ～ (Silky's SAKURA, 2020).
//!
//! See `docs/games/haitoku.md`.

pub(crate) mod commands;
pub mod effects;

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

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: crate::games::fuyukuru::text_layout,
    defaults: crate::games::plain_defaults,
    voice_group: voice_group_of,
    global_bytes: &[3000..3400],
    save_records: true,
    after_load: |_, _| {},
    layout: crate::games::common_layout,
    star_thumbs: false,
    savenote: false,
    screens: crate::games::ScreensLook::Common,
    nothing_to_do: commands::nothing_to_do,
};
