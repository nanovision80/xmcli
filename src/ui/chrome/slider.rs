//! Os sliders: a barra de seek (RF-504), o volume e o balanço (RF-506).
//!
//! `[.:-=+*#%@$O......]`: o preenchido é um rastro que clareia até o ponto atual, e o resto
//! fica ao longe. O valor aparece pela forma, sem depender de cor. Aqui só se decide o que cada
//! célula é; caractere e cor saem da linguagem visual (RF-519).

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
    /// Preenchido, com a luz do rastro: cresce até 1 junto do ponto atual.
    Filled(f32),
    Knob,
    Empty,
}

/// O slider de zero a `max`, com `width` células; `None` se não couber nem o ponto.
///
/// Máximo desconhecido ou zero — a duração de uma faixa, por exemplo — deixa o ponto no
/// começo: sem máximo não há proporção.
pub fn from_start(width: usize, value: f64, max: f64) -> Option<Vec<Spot>> {
    let fraction = if max > 0.0 { value / max } else { 0.0 };
    slider(width, 0.0, fraction)
}

/// O slider de `-max` a `max`, preenchido do centro até o ponto.
pub fn from_center(width: usize, value: f64, max: f64) -> Option<Vec<Spot>> {
    const CENTER: f64 = 0.5;
    slider(width, CENTER, CENTER + value / max * CENTER)
}

/// O slider com o ponto em `fraction` da pista e o rastro saindo de `origin`.
fn slider(width: usize, origin: f64, fraction: f64) -> Option<Vec<Spot>> {
    // As pontas mais o ponto.
    let track = width.checked_sub(2).filter(|&track| track > 0)?;
    // O ponto anda de ponta a ponta: no mínimo encosta no `[`, no máximo no `]`.
    let cell = |fraction: f64| (fraction.clamp(0.0, 1.0) * (track - 1) as f64).round() as usize;
    let (origin, knob) = (cell(origin), cell(fraction));
    let reach = knob.abs_diff(origin);

    let cells = (0..track).map(|at| {
        let from_origin = at.abs_diff(origin);
        let between = (origin.min(knob)..=origin.max(knob)).contains(&at);
        if at == knob {
            Spot::Knob
        } else if between {
            // A origem também é preenchida: por isso o mais um, dos dois lados.
            Spot::Filled((from_origin + 1) as f32 / reach as f32)
        } else {
            Spot::Empty
        }
    });
    let mut spots = Vec::with_capacity(width);
    spots.push(Spot::Edge(OPEN));
    spots.extend(cells);
    spots.push(Spot::Edge(CLOSE));
    Some(spots)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;

    /// O slider só pela forma: `=` preenchido, `-` vazio.
    fn drawn(spots: Option<Vec<Spot>>) -> String {
        let spots = spots.expect("cabe");
        spots
            .into_iter()
            .map(|spot| match spot {
                Spot::Edge(ch) => ch,
                Spot::Filled(_) => '=',
                Spot::Knob => KNOB,
                Spot::Empty => '-',
            })
            .collect()
    }

    fn text(width: usize, value: f64, max: f64) -> String {
        drawn(from_start(width, value, max))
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
    fn do_centro_o_rastro_sai_para_os_dois_lados() {
        let text = |value| drawn(from_center(11, value, 100.0));
        assert_eq!(text(0.0), "[----O----]");
        assert_eq!(text(100.0), "[----====O]");
        assert_eq!(text(-100.0), "[O====----]");
        assert_eq!(text(-50.0), "[--O==----]");
    }

    #[test]
    fn sem_duracao_o_ponto_fica_no_comeco() {
        assert_eq!(text(7, 5.0, 0.0), "[O----]");
    }

    #[test]
    fn o_rastro_clareia_ate_o_ponto() {
        let lights: Vec<f32> = from_start(30, 60.0, 100.0)
            .expect("cabe")
            .into_iter()
            .filter_map(|spot| match spot {
                Spot::Filled(light) => Some(light),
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
        assert_eq!(from_start(2, 0.0, 1.0), None);
        assert_eq!(from_start(0, 0.0, 1.0), None);
        assert!(from_start(3, 0.0, 1.0).is_some());
    }
}
