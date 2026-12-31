//! A moldura do player: uma superfície preenchida e iluminada, não uma linha (RF-519).
//!
//! Duas luzes: a ambiente, que cai do canto superior esquerdo ao oposto, e um ponto quente que
//! percorre o contorno no ritmo da música que soa (RF-602). O caractere de cada célula sai da
//! luz que ela recebe, na família escolhida.

use crate::ui::chrome::layout::{Rect, Regions, SIDE};
use crate::ui::shade::{Look, NEAR, PERCENT};
use crate::ui::term::buffer::{Buffer, Cell};
use crate::ui::term::color::Rgb;

/// Uma célula de terminal tem cerca do dobro da altura da largura; sem a correção o ponto de
/// luz seria uma elipse em pé e correria mais nas laterais.
const CELL_ASPECT: f32 = 2.0;

/// As luzes sobre a moldura num instante da música.
struct Lights {
    /// Último ponto da tela, em larguras de célula.
    right: f32,
    bottom: f32,
    /// Onde está o ponto quente, na mesma medida.
    spot: (f32, f32),
    reach: f32,
    ambient: f32,
}

impl Lights {
    fn new(look: &Look, width: u16, height: u16, position: f64) -> Self {
        let right = f32::from(width - 1);
        let bottom = f32::from(height - 1) * CELL_ASPECT;
        let cycle = f64::from(look.light.cycle_seconds);
        // Antes da primeira entrega a posição é negativa: o ponto espera no começo.
        let turn = (position.max(0.0) / cycle).fract() as f32;
        Self {
            right,
            bottom,
            spot: along(turn, right, bottom),
            reach: right * f32::from(look.light.spot_percent) / PERCENT,
            ambient: f32::from(look.light.ambient_percent) / PERCENT,
        }
    }

    /// A luz ambiente e o calor do ponto quente numa célula.
    fn at(&self, x: u16, y: u16) -> (f32, f32) {
        let (x, y) = (f32::from(x), f32::from(y) * CELL_ASPECT);
        // Metade da queda vem de cada eixo.
        let ambient = self.ambient * (NEAR - (x / self.right + y / self.bottom) / 2.0);
        let distance = (x - self.spot.0).hypot(y - self.spot.1);
        (ambient, (NEAR - distance / self.reach).max(0.0))
    }

    /// A célula de moldura em `x`, `y`.
    fn cell(&self, look: &Look, x: u16, y: u16) -> Cell {
        let (ambient, heat) = self.at(x, y);
        let light = ambient + heat;
        let (cold, hot) = (Rgb::from(look.theme.frame), Rgb::from(look.theme.active));
        Cell {
            ch: look.texture(light, x, y),
            // A raiz deixa o calor dominar a cor antes de dominar a luz: o ponto é laranja
            // até a beirada, e não só no centro.
            fg: look.lit(look.blend(cold, hot, heat.sqrt()), light),
            bg: Rgb::from(look.theme.background),
        }
    }
}

/// O ponto a uma fração da volta, no sentido horário a partir do canto superior esquerdo.
fn along(turn: f32, right: f32, bottom: f32) -> (f32, f32) {
    let mut rest = turn * 2.0 * (right + bottom);
    if rest < right {
        return (rest, 0.0);
    }
    rest -= right;
    if rest < bottom {
        return (right, rest);
    }
    rest -= bottom;
    if rest < right {
        return (right - rest, bottom);
    }
    (0.0, (bottom - (rest - right)).max(0.0))
}

/// Desenha o contorno, a linha entre o palco e os controles e a coluna ao lado do relógio.
pub fn draw(frame: &mut Buffer, look: &Look, regions: &Regions, position: f64) {
    let (width, height) = (frame.width(), frame.height());
    let lights = Lights::new(look, width, height, position);
    let mut put = |x: u16, y: u16| frame.set(x, y, lights.cell(look, x, y));

    for y in [0, regions.divider, height - 1] {
        for x in 0..width {
            put(x, y);
        }
    }
    for y in 0..height {
        for x in 0..SIDE {
            put(x, y);
            put(width - 1 - x, y);
        }
    }
    for y in regions.divider..height {
        put(regions.separator, y);
    }
}

/// Desenha o contorno de um painel sobre a tela, sob as mesmas luzes da moldura.
pub fn panel(frame: &mut Buffer, look: &Look, rect: Rect, position: f64) {
    let lights = Lights::new(look, frame.width(), frame.height(), position);
    let (right, bottom) = (rect.x + rect.width, rect.y + rect.height);
    for y in rect.y..bottom {
        for x in rect.x..right {
            let on_side = x < rect.x + SIDE || x >= right - SIDE;
            if on_side || y == rect.y || y == bottom - 1 {
                frame.set(x, y, lights.cell(look, x, y));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIGHT: f32 = 79.0;
    const BOTTOM: f32 = 46.0;

    #[test]
    fn a_volta_passa_pelos_quatro_cantos() {
        let perimeter = 2.0 * (RIGHT + BOTTOM);
        for (walked, corner) in [
            (0.0, (0.0, 0.0)),
            (RIGHT, (RIGHT, 0.0)),
            (RIGHT + BOTTOM, (RIGHT, BOTTOM)),
            (RIGHT + BOTTOM + RIGHT, (0.0, BOTTOM)),
        ] {
            let (x, y) = along(walked / perimeter, RIGHT, BOTTOM);
            assert!((x - corner.0).abs() < 0.01, "{walked}: {x},{y}");
            assert!((y - corner.1).abs() < 0.01, "{walked}: {x},{y}");
        }
    }

    #[test]
    fn a_volta_nao_da_saltos() {
        const STEPS: u16 = 1_000;
        let at = |step: u16| along(f32::from(step) / f32::from(STEPS), RIGHT, BOTTOM);
        for step in 0..STEPS {
            // O passo seguinte ao último é o primeiro.
            let (a, b) = (at(step), at((step + 1) % STEPS));
            let jump = (a.0 - b.0).hypot(a.1 - b.1);
            assert!(jump < 0.3, "passo {step}: {jump}");
        }
    }
}
