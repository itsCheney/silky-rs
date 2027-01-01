//! Which speaker a voice file belongs to, and how loud they are.
//!
//! The fourth letter of a voice file's name is the speaker's. An `x` there
//! marks a line several speak together: their letters follow from the tenth
//! character, and the file played is named after those who are still on.

use crate::system::Settings;

/// The speakers' letters, in the order of their settings.
pub(crate) const LETTERS: &[u8; 10] = b"aedfgbchkm";
/// Where the speaker's letter is in a voice file's name.
const LETTER_AT: usize = 3;
/// Where a line spoken together lists its speakers.
const CHORUS_AT: usize = 9;
/// The most letters read there.
const CHORUS_MAX: usize = 10;
/// A name without a known letter finds no speaker's volume, and the
/// program's fallback is far above full.
const NOBODY: f32 = 590.0;
/// A speaker's volume at full, and each speaker's on a new install.
const FULL: f32 = 153.0;
const NEW_INSTALL: [u8; 10] = [153, 147, 153, 145, 153, 145, 149, 153, 153, 153];

/// Each speaker's volume on a new install, as a part of full.
pub(crate) fn defaults(s: &mut Settings) {
    for (v, d) in s.voice_group.iter_mut().zip(NEW_INSTALL) {
        *v = f32::from(d) / FULL;
    }
}

/// The speaker of a voice file; `None` for a name without a known letter.
pub(crate) fn speaker(file: &str) -> Option<usize> {
    let c = file.as_bytes().get(LETTER_AT)?.to_ascii_lowercase();
    LETTERS.iter().position(|&l| l == c)
}

/// The file to play for a voice line and the speaker's volume as a part of full,
/// or `None` when everyone speaking it is turned off.
pub(crate) fn line(st: &Settings, file: &str) -> Option<(String, f32)> {
    let name = file.to_ascii_lowercase();
    if name.as_bytes().get(LETTER_AT) == Some(&b'x') {
        // The letters of those who speak, without the ones turned off and
        // anything that is no speaker's letter.
        let stem = name.split('.').next().unwrap_or_default();
        let on: String = stem
            .chars()
            .skip(CHORUS_AT)
            .take(CHORUS_MAX)
            .filter(|&c| {
                LETTERS
                    .iter()
                    .position(|&l| char::from(l) == c)
                    .is_some_and(|i| st.voice_group_on[i])
            })
            .collect();
        if on.is_empty() {
            return None;
        }
        let head: String = stem.chars().take(CHORUS_AT).collect();
        return Some((format!("{head}{on}.ogg"), 1.0));
    }
    match speaker(&name) {
        Some(i) if !st.voice_group_on[i] => None,
        Some(i) => Some((file.to_string(), st.voice_group[i])),
        None => Some((file.to_string(), NOBODY / FULL)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings::for_title(silky_format::game::Title::Nanairo)
    }

    #[test]
    fn the_fourth_letter_names_the_speaker() {
        assert_eq!(speaker("NANA0001.ogg"), Some(0));
        assert_eq!(speaker("nanm0001.ogg"), Some(9));
        assert_eq!(speaker("nanz0001.ogg"), None);
        assert_eq!(speaker("na"), None);
    }

    #[test]
    fn a_new_install_has_some_speakers_below_full() {
        let mut st = settings();
        assert_eq!(line(&st, "nana0001.ogg").map(|l| l.1), Some(1.0));
        assert_eq!(line(&st, "nane0001.ogg").map(|l| l.1), Some(147.0 / 153.0));
        st.voice_group_on[1] = false;
        assert_eq!(line(&st, "nane0001.ogg"), None);
    }

    #[test]
    fn a_line_spoken_together_drops_those_turned_off() {
        let mut st = settings();
        let played = |st: &Settings| line(st, "nanx0001_aed.ogg").map(|l| l.0);
        assert_eq!(played(&st).as_deref(), Some("nanx0001_aed.ogg"));
        st.voice_group_on[1] = false;
        assert_eq!(played(&st).as_deref(), Some("nanx0001_ad.ogg"));
        st.voice_group_on = [false; crate::system::VOICE_GROUP_SLOTS];
        assert_eq!(played(&st), None);
    }
}
