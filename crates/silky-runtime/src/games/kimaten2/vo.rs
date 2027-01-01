//! きまぐれテンプテーション2's `.vo` files (`Game.1007(file)`): changes of
//! the E-mote models a set time after a voice line starts.
//!
//! A file is a count and that many records one after the other. A record
//! starts with four i32: its kind, whether it starts the chain, the record
//! that follows it (-1: none) and the time in milliseconds from the start
//! of the line. Names fill 260 bytes. The kinds are not those of the first
//! game ([`crate::games::kimaten1::vo`]), nor are their sizes:
//!
//! - 3, 296 bytes: the companion beside the window. The model's name without
//!   `_h0007.psb`, then the face, the `a` timeline, the extra timeline of
//!   the face, the main timeline and the one after it (-1: none).
//! - 4, 304 bytes: a standing model. The name, the slot, the size in
//!   percent, then the same five.
//! - 2, 284 bytes plus 265 per layer: a picture. An i32, the number of
//!   layers, the name; a layer is its slot, a byte and its name.
//! - 0 and 1 (796 and 804 bytes) change the two-dimensional characters,
//!   which this game does not load; they are passed over.
//!
//! A new model fades in over 12 frames. A line left before its time makes what is left of it at once.

use crate::games::fuyukuru::vo::Step;
use crate::games::kimaten1::effects::{self as models, Fade};

/// The key the companion's model is drawn under.
const COMPANION: i32 = i32::MIN;
use crate::scene::{Emote, Place, Scene};

const HEAD: usize = 16;
const NAME: usize = 260;
const LAYER: usize = 4 + 1 + NAME;

/// What is set on a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pose {
    face: i32,
    sub: i32,
    extra: i32,
    main: i32,
    next: i32,
}

/// What a record does when its time comes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Companion {
        files: [String; 2],
        pose: Pose,
    },
    Stand {
        slot: i32,
        scale: i32,
        files: [String; 2],
        pose: Pose,
    },
    Picture {
        name: String,
        layers: Vec<(i32, String)>,
    },
}

fn int(b: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn name(b: &[u8], at: usize) -> Option<String> {
    let b = b.get(at..at + NAME)?;
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    let s = String::from_utf8_lossy(&b[..end]).to_ascii_lowercase();
    (!s.is_empty()).then_some(s)
}

fn files(base: &str) -> [String; 2] {
    [format!("{base}_h0007.psb"), format!("{base}_h0813.psb")]
}

fn pose(b: &[u8], at: usize) -> Option<Pose> {
    Some(Pose {
        face: int(b, at)?,
        sub: int(b, at + 4)?,
        extra: int(b, at + 8)?,
        main: int(b, at + 12)?,
        next: int(b, at + 16)?,
    })
}

/// The changes of a `.vo` file by time, each with the milliseconds from the
/// start of the voice line.
pub fn parse(bytes: &[u8]) -> Vec<(u32, Step)> {
    let mut out = Vec::new();
    let count = int(bytes, 0).unwrap_or(0);
    let mut at = 4;
    for _ in 0..count.clamp(0, 64) {
        let (Some(kind), Some(ms)) = (int(bytes, at), int(bytes, at + 12)) else {
            break;
        };
        let body = at + HEAD;
        let tail = body + NAME;
        let (size, change) = match kind {
            0 => (0x31c, None),
            1 => (0x324, None),
            2 => {
                let count = int(bytes, body + 4).unwrap_or(0).max(0) as usize;
                let first = body + 8 + NAME;
                let layers = (0..count)
                    .map(|i| first + i * LAYER)
                    .take_while(|&at| at + LAYER <= bytes.len())
                    .filter_map(|at| Some((int(bytes, at)?, name(bytes, at + 5)?)))
                    .collect();
                let change = name(bytes, body + 8).map(|name| Change::Picture { name, layers });
                (HEAD + 8 + NAME + count * LAYER, change)
            }
            3 => {
                let change =
                    name(bytes, body)
                        .zip(pose(bytes, tail))
                        .map(|(n, pose)| Change::Companion {
                            files: files(&n),
                            pose,
                        });
                (0x128, change)
            }
            4 => {
                let change = || {
                    Some(Change::Stand {
                        files: files(&name(bytes, body)?),
                        slot: int(bytes, tail)?,
                        scale: int(bytes, tail + 4)?,
                        pose: pose(bytes, tail + 8)?,
                    })
                };
                (0x130, change())
            }
            // The program does not go on past a kind it does not know.
            _ => break,
        };
        if let Some(c) = change {
            out.push((ms.max(0) as u32, Step::EmoteSecond(c)));
        }
        at += size;
    }
    // A record follows the one before it in its chain.
    out.sort_by_key(|(ms, _)| *ms);
    out
}

impl Pose {
    fn set(self, e: &mut Emote) {
        let some = |v: i32| (v >= 0).then_some(v);
        if self.face >= 0 {
            e.face = Some((self.face, self.extra));
        }
        e.sub = some(self.sub).or(e.sub);
        e.pose = some(self.main).or(e.pose);
        e.next_pose = some(self.next).or(e.next_pose);
    }
}

/// A new model fades in under `key` over 12 frames as the one it replaces
/// fades out.
fn cross_fade(scene: &mut Scene, key: i32, old: Option<Emote>) {
    const FRAMES: i32 = 12;
    if let Some(old) = old {
        let gk = models::leave(scene, key, old);
        models::fade(&mut scene.effects, gk, Fade::Out(FRAMES));
        models::bind(scene, gk);
    }
    models::fade(&mut scene.effects, key, Fade::In(FRAMES));
}

impl Change {
    /// Makes the change in the scene.
    pub fn apply(&self, scene: &mut Scene) {
        match self {
            Change::Companion { files, pose } => {
                // Only a companion that is there changes.
                let Some(e) = &mut scene.emote else {
                    return;
                };
                let old = (e.files != *files).then(|| e.clone());
                if old.is_some() {
                    *e = Emote {
                        files: files.clone(),
                        visible: e.visible,
                        ..Default::default()
                    };
                }
                pose.set(e);
                if let Some(old) = old.filter(|e| e.visible) {
                    cross_fade(scene, COMPANION, Some(old));
                }
            }
            Change::Stand {
                slot,
                scale,
                files,
                pose,
            } => {
                let old = scene.emotes.get(slot).cloned();
                let e = scene.emotes.entry(*slot).or_default();
                let changed = e.files != *files || e.place.map(|p| p.scale) != Some(*scale);
                if changed {
                    *e = Emote {
                        files: files.clone(),
                        visible: true,
                        place: Some(Place::standing(*slot, *scale, &files[0])),
                        ..Default::default()
                    };
                }
                pose.set(e);
                if changed {
                    cross_fade(scene, *slot, old.filter(|e| e.visible));
                }
            }
            Change::Picture { name, layers } => {
                scene.k2.clear_marks();
                scene.background = Some(crate::assets::with_ext(name));
                scene.effects.background_changed();
                scene.overlays = layers
                    .iter()
                    .map(|(slot, name)| (*slot, crate::assets::with_ext(name)))
                    .collect();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(kind: i32, next: i32, ms: i32, base: &str, tail: &[i32]) -> Vec<u8> {
        let mut b: Vec<u8> = [kind, 1, next, ms]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let mut n = base.as_bytes().to_vec();
        n.resize(NAME, 0);
        b.extend(n);
        b.extend(tail.iter().flat_map(|v| v.to_le_bytes()));
        b
    }

    #[test]
    fn records_of_both_kinds_are_read_and_applied() {
        let first = record(4, 1, 1500, "ta10", &[2, 60, 3, 1, 0, 5, -1]);
        let second = record(3, -1, 700, "ta20", &[4, 2, 1, 6, 7]);
        assert_eq!((first.len(), second.len()), (0x130, 0x128));
        let mut file = 2i32.to_le_bytes().to_vec();
        file.extend(first);
        file.extend(second);
        let steps = parse(&file);
        let times: Vec<u32> = steps.iter().map(|s| s.0).collect();
        assert_eq!(times, [700, 1500]);
        let mut scene = Scene {
            emote: Some(Emote {
                visible: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        for (_, s) in &steps {
            s.apply(&mut scene);
        }
        let e = scene.emote.unwrap();
        assert_eq!(e.files[0], "ta20_h0007.psb");
        assert_eq!((e.face, e.sub, e.pose), (Some((4, 1)), Some(2), Some(6)));
        assert_eq!(e.next_pose, Some(7));
        let e = &scene.emotes[&2];
        assert_eq!(e.files[1], "ta10_h0813.psb");
        assert_eq!((e.face, e.sub, e.pose), (Some((3, 0)), Some(1), Some(5)));
        assert_eq!(e.place.unwrap().scale, 60);
    }
}
