//! きまぐれテンプテーション's settings, sound, save, load and backlog screens.
//!
//! What the controls do is the family's
//! ([`crate::games::apeiria::system`]); the looks are this game's own. Every
//! page lies over `system_base`, and its sheet also holds the row of buttons
//! along the bottom and the "Information" label of the help line.

pub mod backlog;
pub mod config;
pub mod dialog;
pub mod saveload;
pub(crate) mod session;
pub mod sound;

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;
use silky_format::game::Title;

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::games::apeiria::system::menu::Gate;
use crate::games::apeiria::system::tables::{Layout, Voice};
use crate::games::apeiria::system::{button_row, cell, letters, menu_ids, Page, System, Tables};
use crate::screens::area_file;
use crate::text::TextRenderer;
use crate::ui::Ui;

const fn voice(letters: &'static [u8], name: &'static str, sample: &'static str, v: u8) -> Voice {
    Voice {
        letters,
        name,
        sample,
        volume: v,
        male: false,
    }
}

pub static TABLES: Tables = Tables {
    title: Title::Kimaten1,
    voices: &[
        voice(b"a", "アンネリーゼ", "kt_a9999.ogg", 90),
        voice(b"b", "サリィ", "kt_b9999.ogg", 85),
        voice(b"c", "ロゥジイ", "kt_c9999.ogg", 90),
        voice(b"e", "クーリィ", "kt_e9999.ogg", 85),
        voice(b"d", "ハーヴィー", "kt_d9999.ogg", 85),
        voice(b"fg", "その他", "kt_f9999.ogg", 90),
    ],
    // There is no row for H-scene effects.
    samples: ["OP_Inst.wav", "kt_y9999.ogg", "seg_001.wav", ""],
    window: [0, 0, 0],
    alpha: 40,
    music: 65,
    hidden_voice: None,
    layout: Layout::Kimaten,
};

/// The layouts, with the ids of this game's files turned into the family's.
pub(crate) fn load(assets: &Assets, tables: &'static Tables) -> System {
    let read = |name: &str, page: fn(i32) -> i32| {
        let mut areas = area_file(assets, name);
        for a in &mut areas {
            a.id = match a.id {
                id if id >= menu_ids::CONFIG => bar_id(id),
                id => page(id),
            };
        }
        areas
    };
    let sound = read(
        "config01.area",
        crate::games::butterflyseeker::system::sound_id,
    );
    System {
        tables,
        config: read("config00.area", config::family_id),
        sound_short: sound.clone(),
        sound,
        save_load: read("saveload.area", |id| id),
        backlog: read("backlog00.area", |id| id),
        // The game has no window backlog.
        window_log: Vec::new(),
    }
}

/// The family's id of a button along the bottom.
fn bar_id(id: i32) -> i32 {
    match id {
        // The log comes before save and load in this game's files.
        3842 => menu_ids::LOG,
        3843 => menu_ids::SAVE,
        3844 => menu_ids::LOAD,
        3845 => menu_ids::NOTEBOOK,
        3846 => menu_ids::RESET,
        3848 => menu_ids::TITLE,
        3849 => menu_ids::QUIT,
        id => id,
    }
}

pub(crate) const BASE: &str = "system_base.akb";

/// Background and sheet of a page.
pub(crate) fn page_sheets(page: Page) -> (&'static str, &'static str) {
    match page {
        Page::Config => ("config_bg.akb", "config_p.akb"),
        Page::Sound => ("sound_bg.akb", "sound_p.akb"),
        Page::Save => ("save_bg.akb", "save_load_p.akb"),
        Page::Load | Page::Log => ("load_bg.akb", "save_load_p.akb"),
    }
}

/// Where a sheet has the buttons and the label.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BarArt {
    pub buttons: (u32, u32),
    pub label: (u32, u32),
}

/// The settings, sound and backlog sheets have them in the same place.
pub(crate) const TOP_BAR: BarArt = BarArt {
    buttons: (0, 0),
    label: (520, 0),
};
pub(crate) const SAVE_BAR: BarArt = BarArt {
    buttons: (832, 547),
    label: (832, 830),
};

/// A button of the row: four states below each other.
const BUTTON: (u32, u32) = (52, 38);
const BUTTON_Y: i32 = 679;
const LABEL: (u32, u32) = (512, 30);
const LABEL_AT: (i32, i32) = (380, 687);
/// The help line: left, baseline and size.
const HELP: (f32, f32) = (506.0, 709.0);
const HELP_SIZE: f32 = 16.0;

/// The column of a button's art.
fn column(id: i32) -> Option<u32> {
    Some(match id {
        menu_ids::CONFIG => 0,
        menu_ids::SOUND => 1,
        menu_ids::LOG => 2,
        menu_ids::SAVE => 3,
        menu_ids::LOAD => 4,
        menu_ids::NOTEBOOK => 5,
        menu_ids::RESET => 6,
        menu_ids::TITLE => 7,
        menu_ids::BACK => 8,
        menu_ids::QUIT => 9,
        _ => return None,
    })
}

/// The label and the row of buttons. `here` is the button of the page that
/// is up; the reset button is on the settings pages only.
pub(crate) fn draw_bar(
    canvas: &mut Canvas,
    sheet: &Arc<Image>,
    art: BarArt,
    areas: &[Area],
    ui: &Ui,
    gate: Gate,
    here: i32,
) {
    let label = (art.label.0, art.label.1, LABEL.0, LABEL.1);
    cell(canvas, sheet, label, LABEL_AT.0, LABEL_AT.1);
    let (w, h) = BUTTON;
    let settings = matches!(here, menu_ids::CONFIG | menu_ids::SOUND);
    for a in areas {
        let Some(k) = column(a.id) else { continue };
        if a.id == menu_ids::RESET && !settings {
            continue;
        }
        let row = button_row(ui, a.id, gate.enabled(a.id), a.id == here);
        let src = (art.buttons.0 + w * k, art.buttons.1 + h * row, w, h);
        cell(canvas, sheet, src, a.left, BUTTON_Y);
    }
}

pub(crate) fn draw_help(tr: &TextRenderer, canvas: &mut Canvas, line: &str) {
    letters(tr, canvas, line, HELP, HELP_SIZE, [255; 4]);
}

/// The help line of a button of the row.
pub(crate) fn help(id: i32, page: Page) -> Option<&'static str> {
    Some(match id {
        menu_ids::CONFIG => "システム設定を開きます",
        menu_ids::NOTEBOOK => "捜査手帳を開きます",
        menu_ids::QUIT => "ゲームを終了します",
        id => return crate::games::apeiria::system::menu::help(id, page),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_ids_become_the_familys() {
        assert_eq!(bar_id(3842), menu_ids::LOG);
        assert_eq!(bar_id(3843), menu_ids::SAVE);
        assert_eq!(bar_id(3844), menu_ids::LOAD);
        assert_eq!(bar_id(3846), menu_ids::RESET);
        assert_eq!(bar_id(3847), menu_ids::BACK);
        assert_eq!(bar_id(3848), menu_ids::TITLE);
        assert_eq!(bar_id(3849), menu_ids::QUIT);
    }

    #[test]
    fn voices_go_to_their_sliders() {
        assert_eq!(TABLES.voice_of("kt_a0000.ogg"), Some(0));
        assert_eq!(TABLES.voice_of("kt_d0000.ogg"), Some(4));
        assert_eq!(TABLES.voice_of("kt_g0000.ogg"), Some(5));
    }
}
