//! Desenha o ícone de bateria em memória (RGBA). Sem dependências: o `build.rs`
//! também usa este arquivo para gerar o ícone do `.exe`.

pub const SIZE: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White,
    Yellow,
    Red,
    Gray,
}

impl Color {
    pub fn for_level(percent: Option<u8>) -> Self {
        match percent {
            None => Self::Gray,
            Some(0..20) => Self::Red,
            Some(20..50) => Self::Yellow,
            Some(_) => Self::White,
        }
    }

    fn rgba(self) -> [u8; 4] {
        match self {
            Self::White => [255, 255, 255, 255],
            Self::Yellow => [255, 205, 0, 255],
            Self::Red => [240, 55, 45, 255],
            Self::Gray => [145, 145, 145, 255],
        }
    }
}

/// Contorno que mantém o branco visível na barra de tarefas clara.
const HALO: [u8; 4] = [0, 0, 0, 210];
const EMPTY: [u8; 4] = [0, 0, 0, 140];

const FILL_LEFT: usize = 4;
const FILL_WIDTH: usize = 21;

const BOLT: [&str; 8] = [
    "....##", //
    "...##.", //
    "..##..", //
    ".#####", //
    "#####.", //
    "..##..", //
    ".##...", //
    "##....", //
];

type Mask = [[bool; SIZE]; SIZE];

fn rect(mask: &mut Mask, x: std::ops::Range<usize>, y: std::ops::Range<usize>) {
    for row in &mut mask[y] {
        row[x.clone()].fill(true);
    }
}

fn near(mask: &Mask, x: usize, y: usize, radius: usize) -> bool {
    (y.saturating_sub(radius)..=(y + radius).min(SIZE - 1))
        .any(|j| (x.saturating_sub(radius)..=(x + radius).min(SIZE - 1)).any(|i| mask[j][i]))
}

/// Pinta `mask` com `color` e um halo escuro em volta.
fn paint(pixels: &mut [u8], mask: &Mask, color: [u8; 4], radius: usize) {
    for y in 0..SIZE {
        for x in 0..SIZE {
            let value = if mask[y][x] {
                color
            } else if near(mask, x, y, radius) {
                HALO
            } else {
                continue;
            };
            pixels[(y * SIZE + x) * 4..][..4].copy_from_slice(&value);
        }
    }
}

pub fn render(percent: Option<u8>, charging: bool) -> Vec<u8> {
    let color = Color::for_level(percent).rgba();
    let mut pixels = vec![0; SIZE * SIZE * 4];

    for y in 9..23 {
        for x in 3..26 {
            pixels[(y * SIZE + x) * 4..][..4].copy_from_slice(&EMPTY);
        }
    }

    let mut shape: Mask = [[false; SIZE]; SIZE];
    rect(&mut shape, 1..28, 7..9);
    rect(&mut shape, 1..28, 23..25);
    rect(&mut shape, 1..3, 7..25);
    rect(&mut shape, 26..28, 7..25);
    rect(&mut shape, 28..31, 12..20);
    if let Some(percent) = percent {
        let width = (usize::from(percent.min(100)) * FILL_WIDTH).div_ceil(100).max(1);
        rect(&mut shape, FILL_LEFT..FILL_LEFT + width, 10..22);
    }
    paint(&mut pixels, &shape, color, 1);

    if charging {
        let mut bolt: Mask = [[false; SIZE]; SIZE];
        for (row, line) in BOLT.iter().enumerate() {
            for (column, _) in line.bytes().enumerate().filter(|(_, c)| *c == b'#') {
                let (x, y) = (8 + column * 2, 8 + row * 2);
                rect(&mut bolt, x..x + 2, y..y + 2);
            }
        }
        paint(&mut pixels, &bolt, color, 2);
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_follow_the_thresholds() {
        assert_eq!(Color::for_level(None), Color::Gray);
        assert_eq!(Color::for_level(Some(0)), Color::Red);
        assert_eq!(Color::for_level(Some(19)), Color::Red);
        assert_eq!(Color::for_level(Some(20)), Color::Yellow);
        assert_eq!(Color::for_level(Some(49)), Color::Yellow);
        assert_eq!(Color::for_level(Some(50)), Color::White);
        assert_eq!(Color::for_level(Some(100)), Color::White);
    }

    #[test]
    fn renders_every_level() {
        for percent in 0..=100 {
            assert_eq!(render(Some(percent), true).len(), SIZE * SIZE * 4);
        }
    }
}
