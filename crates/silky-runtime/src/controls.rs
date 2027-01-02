//! What the settings screens set. The games lay these controls out in their
//! own ways and number them in their own ways; each screen says which of
//! these its controls are, and reading, changing and resetting them happens
//! here.

use crate::system::Settings;

/// An on/off setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Switch {
    Typewriter,
    PunctuationPause,
    SkipReadOnly,
    KeepSkip,
    KeepAuto,
    AutoSave,
    Tooltips,
    FixedWindow,
    /// 背徳と欲望の間で's auto mode box.
    AutoBox,
    Emote,
    EmoteCg,
    /// Ask before this dialog question ([`crate::screens::question`]).
    Confirm(usize),
    /// A confirmation the shared list has no place for (背徳と欲望の間で).
    ConfirmExtra(usize),
    /// 同級生 Remake: ask before jumping to an event.
    ConfirmEvent,
    MasterOn,
    MusicOn,
    EffectsOn,
    HEffectsOn,
    VoiceOn,
    SpeakerOn(usize),
    CutVoice,
}

impl Switch {
    fn field(self, st: &mut Settings) -> &mut bool {
        match self {
            Switch::Typewriter => &mut st.typewriter,
            Switch::PunctuationPause => &mut st.punctuation_pause,
            Switch::SkipReadOnly => &mut st.skip_read_only,
            Switch::KeepSkip => &mut st.keep_skip_after_choices,
            Switch::KeepAuto => &mut st.keep_auto_after_choices,
            Switch::AutoSave => &mut st.auto_save_at_choices,
            Switch::Tooltips => &mut st.tooltips,
            Switch::FixedWindow => &mut st.fixed_window,
            Switch::AutoBox => &mut st.auto_box,
            Switch::Emote => &mut st.emote_animation,
            Switch::EmoteCg => &mut st.emote_cg_animation,
            Switch::Confirm(q) => &mut st.confirm[q],
            Switch::ConfirmExtra(i) => &mut st.confirm_extra[i],
            Switch::ConfirmEvent => &mut st.confirm_event,
            Switch::MasterOn => &mut st.master_on,
            Switch::MusicOn => &mut st.music_on,
            Switch::EffectsOn => &mut st.effects_on,
            Switch::HEffectsOn => &mut st.heffects_on,
            Switch::VoiceOn => &mut st.voice_on,
            Switch::SpeakerOn(i) => &mut st.voice_group_on[i],
            Switch::CutVoice => &mut st.cut_voice,
        }
    }

    pub(crate) fn get(self, st: &Settings) -> bool {
        match self {
            Switch::Typewriter => st.typewriter,
            Switch::PunctuationPause => st.punctuation_pause,
            Switch::SkipReadOnly => st.skip_read_only,
            Switch::KeepSkip => st.keep_skip_after_choices,
            Switch::KeepAuto => st.keep_auto_after_choices,
            Switch::AutoSave => st.auto_save_at_choices,
            Switch::Tooltips => st.tooltips,
            Switch::FixedWindow => st.fixed_window,
            Switch::AutoBox => st.auto_box,
            Switch::Emote => st.emote_animation,
            Switch::EmoteCg => st.emote_cg_animation,
            Switch::Confirm(q) => st.confirm[q],
            Switch::ConfirmExtra(i) => st.confirm_extra[i],
            Switch::ConfirmEvent => st.confirm_event,
            Switch::MasterOn => st.master_on,
            Switch::MusicOn => st.music_on,
            Switch::EffectsOn => st.effects_on,
            Switch::HEffectsOn => st.heffects_on,
            Switch::VoiceOn => st.voice_on,
            Switch::SpeakerOn(i) => st.voice_group_on[i],
            Switch::CutVoice => st.cut_voice,
        }
    }

    pub(crate) fn flip(self, st: &mut Settings) {
        *self.field(st) ^= true;
    }

    /// Puts the setting back to what `d` has.
    pub(crate) fn reset(self, st: &mut Settings, d: &Settings) {
        *self.field(st) = self.get(d);
    }
}

/// A setting a slider moves, from 0 to 1 along its track.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    TextSpeed,
    SkipSpeed,
    AutoSpeed,
    /// The message window's red, green or blue.
    Colour(usize),
    /// The message window's transparency: one minus its opacity.
    Transparency,
    Master,
    Music,
    Effects,
    HEffects,
    Voice,
    Speaker(usize),
}

impl Level {
    pub(crate) fn get(self, st: &Settings) -> f32 {
        match self {
            Level::TextSpeed => st.text_speed,
            Level::SkipSpeed => st.skip_speed,
            Level::AutoSpeed => st.auto_speed,
            Level::Colour(c) => st.window_color[c],
            Level::Transparency => 1.0 - st.window_opacity,
            Level::Master => st.master,
            Level::Music => st.music,
            Level::Effects => st.effects,
            Level::HEffects => st.heffects,
            Level::Voice => st.voice,
            Level::Speaker(i) => st.voice_group[i],
        }
    }

    pub(crate) fn set(self, st: &mut Settings, v: f32) {
        match self {
            Level::TextSpeed => st.text_speed = v,
            Level::SkipSpeed => st.skip_speed = v,
            Level::AutoSpeed => st.auto_speed = v,
            Level::Colour(c) => st.window_color[c] = v,
            Level::Transparency => st.window_opacity = 1.0 - v,
            Level::Master => st.master = v,
            Level::Music => st.music = v,
            Level::Effects => st.effects = v,
            Level::HEffects => st.heffects = v,
            Level::Voice => st.voice = v,
            Level::Speaker(i) => st.voice_group[i] = v,
        }
    }
}

/// Puts back every sound setting, as a sound page's reset button does.
pub(crate) fn reset_sound(st: &mut Settings, d: &Settings) {
    st.master_on = d.master_on;
    st.master = d.master;
    st.music_on = d.music_on;
    st.music = d.music;
    st.effects_on = d.effects_on;
    st.effects = d.effects;
    st.heffects_on = d.heffects_on;
    st.heffects = d.heffects;
    st.voice_on = d.voice_on;
    st.voice = d.voice;
    st.voice_group_on = d.voice_group_on;
    st.voice_group = d.voice_group;
    st.cut_voice = d.cut_voice;
}

/// Puts back everything but the sound settings and the language.
pub(crate) fn reset_all_but_sound(st: &mut Settings, d: &Settings) {
    let keep = std::mem::replace(st, d.clone());
    reset_sound(st, &keep);
    st.language = keep.language;
}
