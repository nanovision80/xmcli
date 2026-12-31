//! Os botões do transporte, com o do estado atual aceso (RF-503).
//!
//! Cada botão é uma tecla em relevo de três linhas. O destaque é cor **e** forma: a borda do
//! botão ativo usa os caracteres claros da sequência e a dos outros os escuros, porque sem cor
//! — `--mono`, `NO_COLOR` — só a forma diz qual é.

use crate::ui::shade::{FAR, NEAR};
use crate::ui::transport::Transport;

/// Os botões, na ordem do Winamp: anterior, tocar, pausar, parar, próxima.
pub const BUTTONS: [(&str, Option<Transport>); 5] = [
    ("<<", None),
    ("|>", Some(Transport::Playing)),
    ("||", Some(Transport::Paused)),
    ("[]", Some(Transport::Stopped)),
    (">>", None),
];

/// Tamanho de um botão: borda, espaço, dois caracteres de rótulo, espaço, borda.
pub const BUTTON_WIDTH: u16 = 6;
pub const BUTTON_HEIGHT: u16 = 3;

/// Onde o rótulo começa dentro do botão.
pub const LABEL_X: u16 = 2;
pub const LABEL_Y: u16 = 1;

/// Colunas entre um botão e o seguinte.
pub const BUTTON_GAP: u16 = 1;

/// Largura da fileira inteira.
pub const ROW_WIDTH: u16 = {
    // São cinco botões.
    let count = BUTTONS.len() as u16;
    count * BUTTON_WIDTH + (count - 1) * BUTTON_GAP
};

/// Luz da borda no canto inferior direito e no superior esquerdo: a diferença é o relevo. As
/// duas faixas não se tocam, para o botão ativo ter outros caracteres.
const IDLE_LIGHT: (f32, f32) = (FAR, 0.35);
const ACTIVE_LIGHT: (f32, f32) = (0.65, NEAR);

/// A luz da borda de um botão na célula `x`, `y` dele, ou `None` por dentro.
pub fn edge_light(x: u16, y: u16, active: bool) -> Option<f32> {
    let (right, bottom) = (BUTTON_WIDTH - 1, BUTTON_HEIGHT - 1);
    if x > 0 && x < right && y > 0 && y < bottom {
        return None;
    }
    let (low, high) = if active { ACTIVE_LIGHT } else { IDLE_LIGHT };
    let away = (f32::from(x) / f32::from(right) + f32::from(y) / f32::from(bottom)) / 2.0;
    Some(high - (high - low) * away)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;

    #[test]
    fn cada_estado_acende_um_botao_so() {
        for state in [Transport::Playing, Transport::Paused, Transport::Stopped] {
            let lit = BUTTONS.iter().filter(|(_, shows)| *shows == Some(state));
            assert_eq!(lit.count(), 1, "{state:?}");
        }
    }

    #[test]
    fn todo_rotulo_cabe_no_botao() {
        for (label, _) in BUTTONS {
            assert_eq!(
                label.len(),
                usize::from(BUTTON_WIDTH - LABEL_X * 2),
                "{label}"
            );
        }
    }

    #[test]
    fn sem_cor_a_borda_ativa_nao_se_confunde_com_a_parada() {
        let glyphs = config::glyphs();
        let settings = config::resolve(None, std::iter::empty(), &serde_json::json!({}))
            .expect("a configuração padrão é válida");
        let theme = config::theme(&settings);
        for ramp in [&glyphs.symbols, &glyphs.letters, &glyphs.blocks] {
            let look = crate::ui::shade::Look::new(&theme, ramp, &settings.ui.light);
            let edge = |active| -> Vec<char> {
                (0..BUTTON_HEIGHT)
                    .flat_map(|y| (0..BUTTON_WIDTH).map(move |x| (x, y)))
                    .filter_map(|(x, y)| edge_light(x, y, active))
                    .map(|light| look.glyph(light))
                    .collect()
            };
            let idle = edge(false);
            assert!(edge(true).iter().all(|ch| !idle.contains(ch)), "{ramp:?}");
        }
    }
}
