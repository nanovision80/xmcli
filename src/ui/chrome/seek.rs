//! A barra de seek: onde a música está dentro da faixa (RF-504).
//!
//! `[.:-=+*#%@$O......]`: o que já tocou é um rastro que clareia até o ponto atual, e o que
//! falta fica ao longe. A posição aparece pela forma, sem depender de cor. Aqui só se decide o
//! que cada célula é; caractere e cor saem da linguagem visual (RF-519).

/// Pontas da barra.
const OPEN: char = '[';
const CLOSE: char = ']';

/// O ponto atual. Fora de todas as sequências de `config/glyphs.json`, para não se confundir
/// com o rastro.
pub const KNOB: char = 'O';

/// O que uma célula da barra é.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spot {
    Edge(char),
    /// Já tocou, com a luz do rastro: cresce até 1 junto do ponto atual.
    Played(f32),
    Knob,
    /// Falta tocar.
    Ahead,
}

/// A barra com `width` células para a posição dada; `None` se não couber nem o ponto.
///
/// Duração desconhecida ou zero deixa o ponto no começo: sem duração não há proporção.
pub fn bar(width: usize, position: f64, duration: f64) -> Option<Vec<Spot>> {
    // As pontas mais o ponto.
    let track = width.checked_sub(2).filter(|&track| track > 0)?;
    let fraction = if duration > 0.0 {
        (position / duration).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // O ponto anda de ponta a ponta: no começo da faixa encosta no `[`, no fim no `]`.
    let knob = (fraction * (track - 1) as f64).round() as usize;

    let mut spots = Vec::with_capacity(width);
    spots.push(Spot::Edge(OPEN));
    spots.extend((1..=knob).map(|step| Spot::Played(step as f32 / knob as f32)));
    spots.push(Spot::Knob);
    spots.extend(std::iter::repeat_n(Spot::Ahead, track - 1 - knob));
    spots.push(Spot::Edge(CLOSE));
    Some(spots)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;

    /// A barra só pela forma: `=` já tocou, `-` falta.
    fn text(width: usize, position: f64, duration: f64) -> String {
        let bar = bar(width, position, duration).expect("cabe");
        bar.into_iter()
            .map(|spot| match spot {
                Spot::Edge(ch) => ch,
                Spot::Played(_) => '=',
                Spot::Knob => KNOB,
                Spot::Ahead => '-',
            })
            .collect()
    }

    #[test]
    fn o_ponto_anda_de_ponta_a_ponta() {
        assert_eq!(text(12, 0.0, 100.0), "[O---------]");
        assert_eq!(text(12, 50.0, 100.0), "[=====O----]");
        assert_eq!(text(12, 100.0, 100.0), "[=========O]");
    }

    #[test]
    fn a_barra_tem_sempre_a_largura_pedida() {
        for position in [0.0, 13.0, 77.7, 100.0, 250.0, -5.0] {
            assert_eq!(text(40, position, 100.0).chars().count(), 40);
        }
    }

    #[test]
    fn fora_da_faixa_fica_nas_pontas() {
        assert_eq!(text(7, -3.0, 10.0), "[O----]");
        assert_eq!(text(7, 30.0, 10.0), "[====O]");
    }

    #[test]
    fn sem_duracao_o_ponto_fica_no_comeco() {
        assert_eq!(text(7, 5.0, 0.0), "[O----]");
    }

    #[test]
    fn o_rastro_clareia_ate_o_ponto() {
        let lights: Vec<f32> = bar(30, 60.0, 100.0)
            .expect("cabe")
            .into_iter()
            .filter_map(|spot| match spot {
                Spot::Played(light) => Some(light),
                _ => None,
            })
            .collect();
        assert!(lights.is_sorted(), "{lights:?}");
        assert!(lights[0] > 0.0);
        assert_eq!(lights.last(), Some(&1.0));
    }

    #[test]
    fn o_ponto_nao_se_confunde_com_o_rastro() {
        let glyphs = config::glyphs();
        for ramp in [&glyphs.symbols, &glyphs.letters, &glyphs.blocks] {
            assert!(!ramp.chars().contains(&KNOB), "{ramp:?}");
        }
    }

    #[test]
    fn largura_sem_espaco_para_o_ponto_nao_desenha() {
        assert_eq!(bar(2, 0.0, 1.0), None);
        assert_eq!(bar(0, 0.0, 1.0), None);
        assert!(bar(3, 0.0, 1.0).is_some());
    }
}
