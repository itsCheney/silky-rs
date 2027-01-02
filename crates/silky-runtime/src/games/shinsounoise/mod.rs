//! シンソウノイズ ～受信探偵の事件簿～ (Azurite, 2016).

pub mod ability;
mod arrows;
#[rustfmt::skip]
pub mod arrows_data;
pub mod choice;
pub mod commands;
pub mod config;
pub mod effects;
pub mod eyecatch;
mod keys;
pub mod letter;
pub mod logo;
pub mod omake;
pub mod omake_data;
pub mod phone;
pub mod reasoning;
pub mod reasoning_data;
pub mod session;
pub mod sketch;
pub mod staff;
pub mod system;
pub mod title;
pub mod title_anm;
pub mod window;

/// シンソウノイズ's own pauses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pause {
    /// The extras screens (`Game.30` to `33`, the first mode: 0 CG, 1
    /// scenes, 2 music, 3 ending list). Tab clicks switch screens inside
    /// the pause; it answers `-1` when leaving the extras menu, the scene
    /// index (0 to 11) in the scene mode or the ending index (0 to 7) in
    /// the ending list.
    Omake(u8),
    /// The phone call-log picker (`Game.113`, `CPhoneSelect`). Answers
    /// `page * 256 + 1 + row` for a picked contact row, or `0` when closed
    /// without picking one.
    Phone,
    /// The title logo card (`Game.114`, `CLogo`); closes on its own and
    /// answers nothing to the script.
    Logo,
    /// The chapter eyecatch (`Game.990`).
    Eyecatch(i32),
    /// The ability list (`Game.994`).
    Ability(i32),
    /// The key-hit wait (`Game.996`).
    KeyHit,
    /// The reasoning board (`Game.111.4`).
    Reasoning,
}

/// シンソウノイズ's own screens.
pub enum Screen {
    /// The settings screen (config and sound pages).
    Config(config::Config),
    /// The save and load pages.
    Backlog(system::backlog::Log),
    SaveLoad(system::SaveLoad),
    /// The extras screens (CG, scenes, music, ending list).
    Omake(omake::Omake),
    /// The phone call-log picker (`Game.113`).
    Phone(phone::PhoneSelect),
    /// The logo card (`Game.114`).
    Logo(logo::LogoCard),
    /// The chapter eyecatch (`Game.990`).
    Eyecatch(eyecatch::Eyecatch),
    /// The ability list (`Game.994`).
    Ability(ability::AbilityList),
    /// The key-hit wait (`Game.996`).
    KeyHit(eyecatch::KeyHit),
    /// The reasoning board (`Game.111`).
    Reasoning,
}

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback::OWN,
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: window::text_layout,
    defaults,
    voice_group: voice_group_of,
    global_bytes: &[crate::system::GLOBAL_BYTES..usize::MAX],
    saves: crate::games::SaveRules {
        auto_newest_first: true,
        quick_stack: true,
        thumb: system::THUMB,
        ..crate::games::SaveRules::PLAIN
    },
    save_records: true,
    after_load,
    layout: load_layout,
    star_thumbs: false,
    savenote: true,
    screens: crate::games::ScreensLook::Common,
    nothing_to_do: commands::nothing_to_do,
};

/// The settings of a new install.
pub(crate) fn defaults(s: &mut crate::system::Settings) {
    // The program's own configuration: window colour 0, 0, 50 and
    // transparency 50 of 100; text speed 50 of 100; skip and auto
    // off but kept through choices, auto save at choices on; help
    // balloons and a fixed window on; effects at 90 of 100 and a
    // click does not cut the voice.
    s.window_color = [0.0, 0.0, 0.5];
    s.window_opacity = 0.5;
    s.text_speed = 0.5;
    s.skip_speed = 1.0;
    s.auto_speed = 0.5;
    s.keep_auto_after_choices = true;
    s.keep_skip_after_choices = true;
    s.auto_save_at_choices = true;
    s.tooltips = true;
    s.fixed_window = true;
    s.music = 0.7;
    s.effects = 0.9;
    s.voice = 1.0;
    s.cut_voice = false;
}

/// Voice group in シンソウノイズ (`sn_a0000.ogg`): the letter after
/// `sn_` names the speaker in sound page order (雪本さくら a, 桃園萌花
/// b, 風間夏希 c, 黒月沙彩 d, 大鳥百合子 e, 高永瞬太 f, 北上陽一 g,
/// 清川ひかり h, その他男性 v, その他女性 w, 心の声 i); any other
/// letter is a group of its own that is always on.
pub(crate) fn voice_group_of(file: &str) -> usize {
    match file.as_bytes().get(3).map(u8::to_ascii_lowercase) {
        Some(c @ b'a'..=b'h') => (c - b'a') as usize,
        Some(b'v') => 8,
        Some(b'w') => 9,
        Some(b'i') => 10,
        _ => 11,
    }
}

/// A loaded state: the stage effects are started again from the notes in the
/// `Save` records.
fn after_load(rt: &mut crate::host::Runtime, vm: &mut silky_vm::Vm) {
    // A state kept in memory (a jump back) still has its sprites.
    rt.scene.effects = Default::default();
    rt.scene.effects.speed = rt.system.settings.effect_speed;
    rt.shinsou_load(vm);
}

/// The game's title menu sheet and message window buttons.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.load_common_bar(assets)?;
    layout.sheet_title = Some(crate::ui::SheetTitle {
        main: Vec::new(),
        extras: Vec::new(),
        sheet: title::TRIAL_SHEET,
        localized: false,
        unlocks: &title::UNLOCKS,
        result: Some(title::result),
        fade_ms: 0,
    });
    layout.shinsou = true;
    Ok(())
}
