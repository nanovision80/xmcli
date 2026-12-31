//! Onde fica cada parte do player, dado o tamanho do terminal (RF-501, RF-513).
//!
//! O desenho segue o do RF-500. O título mora dentro da borda de cima e o status na de
//! baixo, para a moldura não custar altura ao palco:
//!
//! ```text
//! ##### título ###############################
//! ##                                        ##
//! ##                 palco                  ##
//! ##                                        ##
//! ############################################
//! ## relógio # botões                       ##
//! ##         #                              ##
//! ##         # seek                         ##
//! ##### status ###############################
//! ```
//!
//! O cromo tem altura fixa; o que muda com o terminal é o palco. Abaixo do mínimo não há
//! layout que sirva, e o player cai para o modo de uma linha (RF-511, etapa 5.10).

use crate::ui::chrome::digits;
use crate::ui::chrome::transport::{BUTTON_HEIGHT, ROW_WIDTH};

/// Menor terminal em que o player completo funciona (RF-513).
pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 24;

/// Largura da moldura em cada lado: duas colunas têm a espessura visual de uma linha.
pub const SIDE: u16 = 2;

/// Altura da moldura em cima, embaixo e entre o palco e os controles.
const EDGE: u16 = 1;

/// Espaço entre a moldura e o que ela cerca.
pub const MARGIN: u16 = 1;

/// Maior largura dos sliders de volume e balanço: além disso o ponto fica longe do rótulo.
const LEVELS_MAX_WIDTH: u16 = 32;

/// Altura do painel de controles: a do relógio, que é a maior peça dele.
const CONTROL_ROWS: u16 = digits::HEIGHT;

/// Um retângulo de células.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl Rect {
    /// Um retângulo no meio deste, do tamanho pedido ou até onde couber.
    pub fn centered(self, width: u16, height: u16) -> Self {
        let (width, height) = (width.min(self.width), height.min(self.height));
        Self {
            x: self.x + (self.width - width) / 2,
            y: self.y + (self.height - height) / 2,
            width,
            height,
        }
    }
}

/// As regiões do player completo. Nenhuma inclui a moldura, fora o título e o status, que
/// moram nela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Regions {
    pub title: Rect,
    pub stage: Rect,
    /// Linha de moldura entre o palco e os controles.
    pub divider: u16,
    pub clock: Rect,
    /// Coluna de moldura entre o relógio e o resto dos controles.
    pub separator: u16,
    pub buttons: Rect,
    /// Volume e balanço, ao lado dos botões e com a altura deles.
    pub levels: Rect,
    pub seek: Rect,
    pub status: Rect,
}

/// Como o player ocupa o terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Full(Regions),
    /// Menor que [`MIN_WIDTH`] × [`MIN_HEIGHT`].
    TooSmall,
}

/// `clock_width` é a largura do relógio, que depende da duração da faixa.
pub fn layout(width: u16, height: u16, clock_width: u16) -> Layout {
    if width < MIN_WIDTH || height < MIN_HEIGHT {
        return Layout::TooSmall;
    }
    let stage_rows = height - EDGE - EDGE - CONTROL_ROWS - EDGE;
    let divider = EDGE + stage_rows;
    let controls = divider + EDGE;

    let clock_x = SIDE + MARGIN;
    let separator = clock_x + clock_width + MARGIN;
    let right_x = separator + 1 + MARGIN;
    // Só um relógio de milhares de minutos chegaria à borda; aí o resto fica sem lugar.
    let right_width = (width - SIDE - MARGIN).saturating_sub(right_x);
    let right = |y, height| Rect {
        x: right_x,
        y,
        width: right_width,
        height,
    };
    let buttons = right(controls, BUTTON_HEIGHT);
    let taken = ROW_WIDTH + MARGIN + MARGIN;
    let in_border = |y| Rect {
        x: SIDE,
        y,
        width: width - SIDE - SIDE,
        height: EDGE,
    };
    Layout::Full(Regions {
        title: in_border(0),
        stage: Rect {
            x: SIDE,
            y: EDGE,
            width: width - SIDE - SIDE,
            height: stage_rows,
        },
        divider,
        clock: Rect {
            x: clock_x,
            y: controls,
            width: clock_width,
            height: CONTROL_ROWS,
        },
        separator,
        buttons,
        levels: Rect {
            x: buttons.x + taken,
            width: right_width.saturating_sub(taken).min(LEVELS_MAX_WIDTH),
            ..buttons
        },
        seek: right(controls + CONTROL_ROWS - 1, 1),
        status: in_border(height - EDGE),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Largura do relógio de uma faixa de menos de cem minutos.
    const CLOCK: u16 = 21;

    fn regions(width: u16, height: u16) -> Regions {
        match layout(width, height, CLOCK) {
            Layout::Full(regions) => regions,
            Layout::TooSmall => panic!("{width}x{height} deveria caber"),
        }
    }

    #[test]
    fn no_minimo_o_palco_fica_com_o_que_sobra() {
        let regions = regions(MIN_WIDTH, MIN_HEIGHT);
        let stage = Rect {
            x: 2,
            y: 1,
            width: 76,
            height: 16,
        };
        assert_eq!(regions.stage, stage);
        assert_eq!(regions.divider, 17);
        assert_eq!(regions.clock.y, 18);
        // A última linha do terminal é moldura, e o status mora nela.
        assert_eq!(regions.seek.y, 22);
        assert_eq!(regions.status.y, 23);
        assert_eq!(regions.seek.x + regions.seek.width, 77);
    }

    #[test]
    fn os_botoes_cabem_no_minimo() {
        assert!(regions(MIN_WIDTH, MIN_HEIGHT).buttons.width >= ROW_WIDTH);
    }

    #[test]
    fn os_niveis_ficam_entre_os_botoes_e_a_moldura() {
        let regions = regions(MIN_WIDTH, MIN_HEIGHT);
        assert_eq!(regions.levels.x, regions.buttons.x + ROW_WIDTH + 2);
        assert_eq!(regions.levels.x + regions.levels.width, 77);
        assert_eq!(
            super::tests::regions(200, 60).levels.width,
            LEVELS_MAX_WIDTH
        );
    }

    #[test]
    fn o_centro_nunca_sai_do_retangulo() {
        let stage = regions(MIN_WIDTH, MIN_HEIGHT).stage;
        let panel = stage.centered(20, 6);
        assert_eq!((panel.x, panel.y), (30, 6));
        assert_eq!(stage.centered(500, 500), stage);
    }

    #[test]
    fn terminal_maior_so_aumenta_o_palco() {
        let small = regions(MIN_WIDTH, MIN_HEIGHT);
        let large = regions(200, 60);
        assert_eq!(large.stage.height, small.stage.height + 36);
        assert_eq!(large.seek.y, 58);
        assert_eq!(large.title.width, 196);
    }

    #[test]
    fn relogio_absurdo_nao_estoura_a_tela() {
        assert!(matches!(
            layout(MIN_WIDTH, MIN_HEIGHT, 500),
            Layout::Full(regions) if regions.seek.width == 0
        ));
    }

    #[test]
    fn abaixo_do_minimo_nao_ha_layout() {
        assert_eq!(layout(MIN_WIDTH - 1, MIN_HEIGHT, CLOCK), Layout::TooSmall);
        assert_eq!(layout(MIN_WIDTH, MIN_HEIGHT - 1, CLOCK), Layout::TooSmall);
        assert_eq!(layout(0, 0, CLOCK), Layout::TooSmall);
    }
}
