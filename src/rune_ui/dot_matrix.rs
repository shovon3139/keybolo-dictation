//! The design's 3x5 dot-matrix readout: telemetry numbers (`42 ms`,
//! `148 wpm`, `0.0 sec`) drawn as dots, one bitmap per digit and `.`.

use rune::{Color, El, col, el, row, text};

use super::controls::Paint;

/// 3x5 bitmaps for `0`-`9` and `.`, one byte per row, its low three bits left
/// to right; the dot's single column is the middle bit of the last row.
fn glyph(ch: char) -> [u8; 5] {
    match ch {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b001, 0b001, 0b001],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        '.' => [0, 0, 0, 0, 0b010],
        _ => [0; 5],
    }
}

/// The columns a character takes: the dot is one, the rest three.
fn columns(ch: char) -> usize {
    if ch == '.' { 1 } else { 3 }
}

/// `readout` drawn as dots `dot` wide with `gap` between them, `char_gap`
/// between characters, lit in `ink`. Unlit dots keep their place as clear
/// cells, so every row lines up.
pub(super) fn dots(readout: &str, dot: f32, gap: f32, char_gap: f32, ink: Color) -> El {
    let clear = ink.alpha(0.0);
    let mut grid = col().key("dot-matrix").gap(gap);
    for line in 0..5 {
        let mut cells = row().key(format!("line{line}")).h(dot).gap(gap);
        for (index, ch) in readout.chars().enumerate() {
            if index > 0 {
                cells = cells.child(el().w((char_gap - gap).max(0.0)).h(dot));
            }
            let bits = glyph(ch)[line];
            let columns = columns(ch);
            for column in 0..columns {
                // The dot reads its one column from the middle bit.
                let on = if ch == '.' {
                    bits & 0b010 != 0
                } else {
                    bits & (0b100 >> column) != 0
                };
                cells = cells.child(el().size(dot, dot).radius(dot / 2.0).fill(if on {
                    ink
                } else {
                    clear
                }));
            }
        }
        grid = grid.child(cells);
    }
    grid
}

/// A readout with its unit beside it, in the design's mono small copy.
pub(super) fn readout(p: Paint, value: &str, unit: &str) -> El {
    readout_sized(p, value, unit, 3.2, 2.2, 6.0)
}

/// The same at another dot size, for Practice's big timer.
pub(super) fn readout_sized(
    p: Paint,
    value: &str,
    unit: &str,
    dot: f32,
    gap: f32,
    char_gap: f32,
) -> El {
    row()
        .key("dot-readout")
        .gap(5.0)
        .center_y()
        .child(dots(value, dot, gap, char_gap, p.text()))
        .child(
            text(unit.to_owned())
                .key("unit")
                .font(p.k.ty.mono)
                .color(p.muted()),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many dots a character lights.
    fn lit(ch: char) -> u32 {
        glyph(ch).iter().map(|bits| bits.count_ones()).sum()
    }

    #[test]
    fn every_digit_keeps_the_designs_bitmap() {
        // The HTML's FONT_3x5, counted as lit dots.
        assert_eq!(lit('0'), 12);
        assert_eq!(lit('1'), 8);
        assert_eq!(lit('8'), 13);
        assert_eq!(lit('.'), 1);
        assert_eq!(glyph('.'), [0, 0, 0, 0, 0b010]);
        for ch in '0'..='9' {
            assert_eq!(columns(ch), 3);
            assert!(glyph(ch).iter().all(|bits| bits & !0b111 == 0), "{ch}");
        }
        assert_eq!(glyph('1')[0], 0b010);
        assert_eq!(columns('.'), 1);
    }
}
