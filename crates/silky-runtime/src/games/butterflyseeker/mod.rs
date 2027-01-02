//! バタフライシーカー: what its interface needs beyond the game data.
//!
//! Its engine is that of 景の海のアペイリア (engine-2017) and many of its
//! `Game` commands match Apeiria's; the investigation screens (search
//! view, search select, fill-in-the-blank, case allocation) are its own.
//!
//! See `docs/games/butterflyseeker.md`.

pub mod caseallocation;
pub mod cgdata;
pub(crate) mod commands;
pub mod figures;
pub mod fillblank;
pub mod fillblank_data;
pub mod notebook;
pub mod notebook_data;
pub mod omake;
pub mod overlay;
pub mod search;
pub mod select;
pub mod staff;
pub mod system;
pub mod title;
pub mod window;

/// Raw byte that tells the deduction screens whether skip works. The scripts
/// copy a "cleared before" byte (bytes 1100 and up, which the game keeps in
/// its system flag file) into it before each screen.
pub(crate) const SKIP_FLAG_AT: usize = 7600;

/// Whether skip is enabled in the VM's raw area.
pub(crate) fn skip_flag(vm: &silky_vm::Vm) -> bool {
    vm.raw.get(SKIP_FLAG_AT).is_some_and(|&b| b != 0)
}

/// The game's title menu sheet and message window buttons.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.load_common_bar(assets)?;
    layout.sheet_title = Some(crate::ui::SheetTitle::load_butterflyseeker(assets)?);
    layout.bs = Some(window::Bar::load(assets)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_flag_reads_the_raw_byte() {
        let mut vm = silky_vm::Vm::new(silky_format::mes::Profile::default());
        assert!(!skip_flag(&vm));
        vm.raw.resize(8000, 0);
        assert!(!skip_flag(&vm));
        vm.raw[SKIP_FLAG_AT] = 1;
        assert!(skip_flag(&vm));
        vm.raw[SKIP_FLAG_AT] = 0;
        vm.raw[SKIP_FLAG_AT + 1] = 1;
        assert!(!skip_flag(&vm));
    }
}

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback::SCENE_LIST_OR_H55,
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: window::text_layout,
    defaults: |s| crate::games::apeiria::system::tables::BUTTERFLYSEEKER.defaults(s),
    voice_group: crate::system::Settings::voice_group_of,
    global_bytes: &[],
    saves: crate::games::SaveRules {
        quick_stack: true,
        thumb: system::saveload::THUMB,
        ..crate::games::SaveRules::PLAIN
    },
    save_records: true,
    after_load: |_, _| {},
    layout: load_layout,
    star_thumbs: false,
    savenote: true,
    screens: crate::games::ScreensLook::Common,
    nothing_to_do: commands::nothing_to_do,
};
