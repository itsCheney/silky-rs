//! シンソウノイズ ～受信探偵の事件簿～ (Azurite, 2016).

pub mod ability;
pub mod commands;
pub mod config;
pub mod effects;
pub mod eyecatch;
pub mod logo;
pub mod omake;
pub mod omake_data;
pub mod phone;
pub mod reasoning;
pub mod reasoning_data;
pub mod session;
pub mod staff;
pub mod title;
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
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: window::text_layout,
    nothing_to_do: commands::nothing_to_do,
};
