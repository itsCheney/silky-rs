//! Where standing characters (`Game.13`) stand, read from the executable:
//! the canvas (2048 pixels wide) is scaled about its top centre, which goes
//! to the slot's x; the top edge depends on the character and the size.

/// Lays a face picture on the body. It is a piece of the figure: its
/// pixels replace the body's, except where it is pure green, which keeps the
/// body's.
pub(crate) fn put_face(body: &mut [u8], face: &silky_format::akb::Image) {
    for (d, s) in body.chunks_exact_mut(4).zip(face.rgba.chunks_exact(4)) {
        if s[3] != 0 && s[..3] != [0, 255, 0] {
            d.copy_from_slice(s);
        }
    }
}

/// Shift of the canvas centre from the screen centre by slot.
fn slot_x(slot: i32) -> f32 {
    match slot {
        1 => -400.0,
        2 | 3 => 400.0,
        _ => 0.0,
    }
}

/// Top edge on screen at size `s`: `(1 - s) * a - s * b`, with (a, b) by
/// the digit after the `t` of the picture's name.
fn top(body: &str, s: f32) -> f32 {
    let (a, b) = match body.as_bytes().get(2) {
        Some(b'5') => (80.0, 110.0),
        Some(b'6') => (80.0, 160.0),
        Some(b'7') => (70.0, 100.0),
        Some(b'8') => (100.0, 120.0),
        _ => (90.0, 130.0),
    };
    (1.0 - s) * a - s * b
}

/// Shift of the canvas centre from the screen centre and the top edge.
pub fn place(slot: i32, body: &str, s: f32) -> (f32, f32) {
    (slot_x(slot), top(body, s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_edge_by_character() {
        assert_eq!(top("t00_10_00.akb", 1.0), -130.0);
        assert_eq!(top("t06_10.akb", 1.0), -160.0);
        assert_eq!(top("t08.akb", 0.5), -10.0);
    }
}
