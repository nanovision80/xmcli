//! A linguagem visual do player: luz vira caractere e cor (RF-519).
//!
//! Tudo que a interface preenche passa por aqui. Um elemento diz quanta luz recebe, de 0 (o
//! mais longe) a 1 (o que está em uso), e [`Look`] devolve o caractere da família escolhida e a
//! cor com essa luz.

use crate::config::{Light, Ramp, Theme};
use crate::ui::term::color::Rgb;

/// Luz do que está em uso ou de frente para a fonte.
pub const NEAR: f32 = 1.0;

/// Luz do que recua: parado, ainda por tocar, no canto oposto à fonte.
pub const FAR: f32 = 0.0;

/// Em quantos degraus a cor clareia entre [`FAR`] e [`NEAR`].
///
/// Um degrau por célula daria uma cor por célula, e cada uma custa um SGR inteiro. Com poucos,
/// células vizinhas dividem a cor e a sequência coalesce (RF-621).
const LIGHT_STEPS: f32 = 8.0;

/// Quanto cada célula de uma superfície puxa para longe da vizinha, em degraus da sequência. Com
/// meio degrau a mistura cobriria a superfície inteira, num xadrez; assim metade fica lisa.
const MIX_STEPS: f32 = 0.25;

/// Um percentual como fração.
pub const PERCENT: f32 = 100.0;

/// Com que tema, com que caracteres e com quanta sombra desenhar um quadro.
pub struct Look<'a> {
    pub theme: &'a Theme,
    pub light: &'a Light,
    ramp: &'a Ramp,
    /// Fração da cor que sobra em [`FAR`].
    floor: f32,
}

impl<'a> Look<'a> {
    pub fn new(theme: &'a Theme, ramp: &'a Ramp, light: &'a Light) -> Self {
        Self {
            theme,
            light,
            ramp,
            floor: f32::from(light.far_percent) / PERCENT,
        }
    }

    /// O caractere que mostra esta luz.
    ///
    /// Mesmo em [`FAR`] é visível: quem não quer desenhar nada não pede caractere.
    pub fn glyph(&self, light: f32) -> char {
        let ramp = self.ramp.chars();
        let step = (light.clamp(FAR, NEAR) * ramp.len() as f32).ceil() as usize;
        // `Ramp` nunca é vazia, então o índice é válido.
        ramp[step.clamp(1, ramp.len()) - 1]
    }

    /// O caractere de uma superfície preenchida, na célula `x`, `y`.
    ///
    /// Células vizinhas puxam um pouco para lados opostos: perto da passagem de um caractere
    /// ao seguinte os dois se misturam, em vez de um corte.
    pub fn texture(&self, light: f32, x: u16, y: u16) -> char {
        let pull = MIX_STEPS / self.ramp.chars().len() as f32;
        let even = (x ^ y) & 1 == 0;
        self.glyph(if even { light + pull } else { light - pull })
    }

    /// `from` aquecida na direção de `to`, em degraus como a luz.
    pub fn blend(&self, from: Rgb, to: Rgb, amount: f32) -> Rgb {
        let amount = stepped(amount);
        let channel = |from: u8, to: u8| {
            let (from, to) = (f32::from(from), f32::from(to));
            // Fica entre os dois, que cabem em u8.
            (from + (to - from) * amount).round() as u8
        };
        Rgb {
            r: channel(from.r, to.r),
            g: channel(from.g, to.g),
            b: channel(from.b, to.b),
        }
    }

    /// `color` sob esta luz, nunca abaixo do piso que a mantém legível.
    pub fn lit(&self, color: Rgb, light: f32) -> Rgb {
        let gain = self.floor + (1.0 - self.floor) * stepped(light);
        // O ganho não passa de 1, então o canal continua cabendo em u8.
        let channel = |value: u8| (f32::from(value) * gain).round() as u8;
        Rgb {
            r: channel(color.r),
            g: channel(color.g),
            b: channel(color.b),
        }
    }
}

/// A luz no degrau mais próximo.
fn stepped(light: f32) -> f32 {
    (light.clamp(FAR, NEAR) * LIGHT_STEPS).round() / LIGHT_STEPS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{self, GlyphStyle};
    use serde_json::json;

    const STYLES: [GlyphStyle; 3] = [GlyphStyle::Symbols, GlyphStyle::Letters, GlyphStyle::Blocks];

    fn with_look(style: GlyphStyle, check: impl FnOnce(&Look)) {
        let settings = config::resolve(None, std::iter::empty(), &json!({})).expect("padrão");
        let theme = config::theme(&settings);
        let glyphs = config::glyphs();
        let light = Light {
            far_percent: 50,
            ..settings.ui.light
        };
        check(&Look::new(&theme, glyphs.ramp(style), &light));
    }

    #[test]
    fn a_luz_percorre_a_sequencia_inteira_em_ordem() {
        for style in STYLES {
            let glyphs = config::glyphs();
            let ramp = glyphs.ramp(style).chars().to_vec();
            with_look(style, |look| {
                let mut seen: Vec<char> = (0..=100u8)
                    .map(|percent| look.glyph(f32::from(percent) / PERCENT))
                    .collect();
                seen.dedup();
                assert_eq!(seen, ramp);
            });
        }
    }

    #[test]
    fn luz_fora_da_faixa_fica_nas_pontas() {
        with_look(GlyphStyle::Symbols, |look| {
            assert_eq!(look.glyph(-3.0), look.glyph(FAR));
            assert_eq!(look.glyph(7.0), look.glyph(NEAR));
        });
    }

    #[test]
    fn a_textura_mistura_so_caracteres_vizinhos() {
        with_look(GlyphStyle::Symbols, |look| {
            let ramp = config::glyphs().symbols.chars().to_vec();
            let index = |ch| {
                ramp.iter()
                    .position(|&known| known == ch)
                    .expect("é da sequência")
            };
            for percent in 0..=100u8 {
                let light = f32::from(percent) / PERCENT;
                let (a, b) = (look.texture(light, 0, 0), look.texture(light, 1, 0));
                assert!(index(a).abs_diff(index(b)) <= 1, "{light}: {a} {b}");
            }
        });
    }

    #[test]
    fn a_mistura_de_cores_chega_nas_duas_pontas() {
        with_look(GlyphStyle::Symbols, |look| {
            let to = Rgb {
                r: 255,
                g: 10,
                b: 90,
            };
            assert_eq!(look.blend(Rgb::BLACK, to, FAR), Rgb::BLACK);
            assert_eq!(look.blend(Rgb::BLACK, to, NEAR), to);
        });
    }

    #[test]
    fn a_cor_vai_do_piso_a_ela_mesma() {
        with_look(GlyphStyle::Symbols, |look| {
            let color = Rgb {
                r: 200,
                g: 100,
                b: 0,
            };
            assert_eq!(look.lit(color, NEAR), color);
            let far = Rgb {
                r: 100,
                g: 50,
                b: 0,
            };
            assert_eq!(look.lit(color, FAR), far);
        });
    }
}
