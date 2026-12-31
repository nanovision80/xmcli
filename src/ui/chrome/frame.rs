//! O quadro do player: moldura, título, relógio, botões, sliders e status, a ajuda sobre o
//! palco e o aviso de terminal pequeno.
//!
//! Na linguagem do RF-519: a luz diz o que está em uso. Só a família de blocos sai do ASCII de
//! 7 bits, que é sempre suficiente (§3.5 dos requisitos).

use std::time::Duration;

use crate::audio::levels::{BALANCE_MAX, Levels, VOLUME_MAX};
use crate::bus::snapshot::Snapshot;
use crate::config::{Action, Color, Keymap, Marquee, TimeDisplay};
use crate::song::Song;
use crate::ui::chrome::layout::{Layout, MARGIN, MIN_HEIGHT, MIN_WIDTH, Rect, SIDE, layout};
use crate::ui::chrome::slider::Spot;
use crate::ui::chrome::{border, digits, help, marquee, slider, status, time, transport};
use crate::ui::shade::{FAR, Look, NEAR};
use crate::ui::term::buffer::{Buffer, Cell};
use crate::ui::term::color::Rgb;
use crate::ui::transport::Transport;

/// O nome do programa, aberto na borda de cima.
const NAME: &str = " xmcli ";
// É ASCII, então cada byte é uma célula.
const NAME_WIDTH: u16 = NAME.len() as u16;
/// Trecho de moldura antes do primeiro texto aberto nela, entre um texto e o seguinte, e o
/// mínimo depois do título.
const BORDER_LEAD: u16 = 2;
const BORDER_GAP: u16 = 2;
const AFTER_TITLE: u16 = 2;
/// Espaço em cada lado do título, para ele não encostar na moldura.
const TITLE_MARGIN: u16 = 1;

/// Luz da base dos dígitos do relógio; o topo fica em [`NEAR`].
const CLOCK_BASE_LIGHT: f32 = 0.7;

/// Rótulos dos sliders de volume e de balanço, com o espaço até a pista.
const VOLUME_LABEL: &str = "VOL ";
const BALANCE_LABEL: &str = "BAL ";
const LEVEL_LABEL_WIDTH: u16 = VOLUME_LABEL.len() as u16;

/// Espaço entre a barra de seek e a duração.
const DURATION_GAP: u16 = 1;

/// O que o quadro mostra, seja qual for o visual.
pub struct View<'a> {
    pub song: &'a Song,
    /// O título que o marquee rola: título do módulo e nome do arquivo (RF-502).
    pub title: &'a str,
    pub marquee: &'a Marquee,
    /// Tempo desde que a faixa apareceu na tela; é o que move o marquee.
    pub elapsed: Duration,
    pub transport: Transport,
    /// Onde a música está dentro da faixa, em segundos: o que está soando, não o que foi
    /// mixado (RF-620).
    pub position: f64,
    /// Duração da faixa, em segundos.
    pub duration: f64,
    pub time: TimeDisplay,
    pub levels: Levels,
    /// Taxa de amostragem da saída, em Hz.
    pub sample_rate: u32,
    /// O estado do replayer no quadro que soa; `None` antes do primeiro (RF-620).
    pub state: Option<Snapshot>,
    pub keymap: &'a Keymap,
    /// Se a ajuda está aberta (RF-710).
    pub help: bool,
}

/// Desenha o quadro inteiro do cromo: fundo, moldura e o que ela cerca ou, se o terminal for
/// pequeno, o aviso.
///
/// Pinta todas as células, de modo que o quadro anterior não precisa ser apagado antes.
pub fn draw(frame: &mut Buffer, look: &Look, view: &View) {
    let screen = Rect {
        x: 0,
        y: 0,
        width: frame.width(),
        height: frame.height(),
    };
    clear(frame, screen, look);

    let pens = Pens::new(look);
    let clock = time::display(view.time, view.position, view.duration);
    // Um punhado de caracteres de no máximo três colunas.
    let clock_width = digits::width(&clock) as u16;
    match layout(frame.width(), frame.height(), clock_width) {
        Layout::Full(regions) => {
            border::draw(frame, look, &regions, view.position);
            title(frame, regions.title, view, &pens);
            big_clock(frame, regions.clock, look, &clock);
            buttons(frame, regions.buttons, look, view.transport, &pens);
            levels(frame, regions.levels, look, view, &pens);
            seek_bar(frame, regions.seek, look, view, &pens);
            status_line(frame, regions.status, view, &pens);
            if view.help {
                help_panel(frame, regions.stage, look, view, &pens);
            }
        }
        Layout::TooSmall => {
            let message = format!(
                "xmcli precisa de {MIN_WIDTH}x{MIN_HEIGHT}; este terminal tem {}x{}",
                frame.width(),
                frame.height()
            );
            write(frame, 0, 0, &message, pens.text);
        }
    }
}

/// As cores do cromo que não dependem da posição na tela.
struct Pens {
    text: Cell,
    /// Texto que recua: o que não é o estado atual.
    dim: Cell,
    active: Cell,
}

impl Pens {
    fn new(look: &Look) -> Self {
        let pen = |color: Color, light| Cell {
            ch: ' ',
            fg: look.lit(Rgb::from(color), light),
            bg: Rgb::from(look.theme.background),
        };
        Self {
            text: pen(look.theme.text, NEAR),
            dim: pen(look.theme.text, FAR),
            active: pen(look.theme.active, NEAR),
        }
    }
}

/// O nome do programa e o título, abertos na borda de cima. A moldura continua depois do
/// título curto; o longo rola (RF-502).
fn title(frame: &mut Buffer, rect: Rect, view: &View, pens: &Pens) {
    let name = rect.x + BORDER_LEAD;
    write(frame, name, rect.y, NAME, pens.active);

    let left = name + NAME_WIDTH + BORDER_GAP;
    let end = rect.x + rect.width - AFTER_TITLE;
    let window = usize::from(end.saturating_sub(left + TITLE_MARGIN * 2));
    let len = view.title.chars().count();
    let hidden = marquee::offset(len, window, view.elapsed, view.marquee);
    let visible = view.title.chars().skip(hidden).take(window);
    let framed: String = std::iter::once(' ')
        .chain(visible)
        .chain(std::iter::once(' '))
        .collect();
    write(frame, left, rect.y, &framed, pens.text);
}

/// O status, aberto na borda de baixo: o que a faixa é e onde ela está. Os rótulos recuam e os
/// valores ficam claros (RF-519).
fn status_line(frame: &mut Buffer, rect: Rect, view: &View, pens: &Pens) {
    let source = format!(" {} ", status::source(view.song, view.sample_rate));
    let mut x = rect.x + BORDER_LEAD;
    write(frame, x, rect.y, &source, pens.text);
    // Os textos do status são ASCII, então cada byte é uma célula.
    x += source.len() as u16 + BORDER_GAP;
    write(frame, x, rect.y, " ", pens.text);
    x += 1;
    for (label, value) in status::position(view.state) {
        for (text, pen) in [(label, pens.dim), (&value, pens.text)] {
            write(frame, x, rect.y, &format!("{text} "), pen);
            x += text.len() as u16 + 1;
        }
    }
    help_hint(frame, rect, x, view.keymap, pens);
}

/// A tecla que abre a ajuda, na ponta direita da borda. Sai quando não cabe depois do status,
/// que termina em `taken`.
fn help_hint(frame: &mut Buffer, rect: Rect, taken: u16, keymap: &Keymap, pens: &Pens) {
    let names = keymap.names(Action::ToggleHelp);
    let Some(key) = names.first() else {
        return;
    };
    let hint = format!(" {key} ajuda ");
    // Nome de tecla é curto.
    let width = hint.chars().count() as u16;
    let x = (rect.x + rect.width).saturating_sub(BORDER_LEAD + width);
    if x >= taken + BORDER_GAP {
        write(frame, x, rect.y, &hint, pens.dim);
    }
}

/// A ajuda, num painel sobre o palco: as teclas claras, o que fazem ao lado (RF-710).
fn help_panel(frame: &mut Buffer, stage: Rect, look: &Look, view: &View, pens: &Pens) {
    let columns = help::columns(view.keymap);
    let rows = columns.iter().map(|(_, lines)| lines.len()).max();
    // Um punhado de linhas, mais o nome da coluna, uma linha vazia e uma de moldura por lado.
    let height = rows.unwrap_or_default() as u16 + 1 + (MARGIN + 1) * 2;
    let width = help::COLUMN_WIDTH * columns.len() as u16 + (SIDE + MARGIN) * 2;
    let panel = stage.centered(width, height);
    clear(frame, panel, look);
    border::panel(frame, look, panel, view.position);
    write(
        frame,
        panel.x + SIDE + BORDER_LEAD,
        panel.y,
        help::TITLE,
        pens.active,
    );

    let mut x = panel.x + SIDE + MARGIN;
    let top = panel.y + 1 + MARGIN;
    for (name, lines) in columns {
        write(frame, x, top, name, pens.active);
        for (y, line) in (top + 1..).zip(lines) {
            let keys = format!("{:<1$}", line.keys, help::KEYS_WIDTH);
            // Tecla larga empurra a descrição, e o que passar da coluna é cortado.
            let room = usize::from(help::COLUMN_WIDTH).saturating_sub(keys.chars().count());
            let does: String = line.does.chars().take(room).collect();
            write(frame, x, y, &keys, pens.text);
            // Nome de tecla é curto.
            write(frame, x + keys.chars().count() as u16, y, &does, pens.dim);
        }
        x += help::COLUMN_WIDTH;
    }
}

/// O tempo em dígitos grandes, iluminados de cima.
fn big_clock(frame: &mut Buffer, rect: Rect, look: &Look, clock: &str) {
    let color = Rgb::from(look.theme.text);
    for (x, y) in digits::cells(clock) {
        let depth = f32::from(y) / f32::from(digits::HEIGHT - 1);
        let light = NEAR - (NEAR - CLOCK_BASE_LIGHT) * depth;
        let cell = Cell {
            ch: look.glyph(light),
            fg: look.lit(color, light),
            bg: Rgb::from(look.theme.background),
        };
        frame.set(rect.x + x, rect.y + y, cell);
    }
}

/// Os botões do transporte. O do estado atual acende; os outros recuam.
fn buttons(frame: &mut Buffer, rect: Rect, look: &Look, state: Transport, pens: &Pens) {
    use transport::{BUTTON_GAP, BUTTON_HEIGHT, BUTTON_WIDTH, BUTTONS, LABEL_X, LABEL_Y};

    let mut left = rect.x;
    for (label, shows) in BUTTONS {
        let active = shows == Some(state);
        let color = Rgb::from(if active {
            look.theme.active
        } else {
            look.theme.frame
        });
        for y in 0..BUTTON_HEIGHT {
            for x in 0..BUTTON_WIDTH {
                if let Some(light) = transport::edge_light(x, y, active) {
                    let cell = Cell {
                        ch: look.glyph(light),
                        fg: look.lit(color, light),
                        ..pens.text
                    };
                    frame.set(left + x, rect.y + y, cell);
                }
            }
        }
        let pen = if active { pens.active } else { pens.text };
        write(frame, left + LABEL_X, rect.y + LABEL_Y, label, pen);
        left = left.saturating_add(BUTTON_WIDTH + BUTTON_GAP);
    }
}

/// Os sliders de volume e de balanço, na primeira e na última linha dos botões.
fn levels(frame: &mut Buffer, rect: Rect, look: &Look, view: &View, pens: &Pens) {
    let width = usize::from(rect.width.saturating_sub(LEVEL_LABEL_WIDTH));
    let volume = slider::from_start(width, view.levels.volume.into(), VOLUME_MAX.into());
    let balance = slider::from_center(width, view.levels.balance.into(), BALANCE_MAX.into());
    let bottom = rect.y + rect.height - 1;
    for (y, label, spots) in [
        (rect.y, VOLUME_LABEL, volume),
        (bottom, BALANCE_LABEL, balance),
    ] {
        if let Some(spots) = spots {
            write(frame, rect.x, y, label, pens.dim);
            track(frame, rect.x + LEVEL_LABEL_WIDTH, y, look, &spots, pens);
        }
    }
}

/// A barra de seek e a duração.
fn seek_bar(frame: &mut Buffer, rect: Rect, look: &Look, view: &View, pens: &Pens) {
    let duration = time::clock(view.duration);
    // `mm:ss` é ASCII e curto.
    let duration_width = duration.len() as u16;
    let width = rect.width.saturating_sub(DURATION_GAP + duration_width);
    let Some(bar) = slider::from_start(usize::from(width), view.position, view.duration) else {
        return;
    };
    track(frame, rect.x, rect.y, look, &bar, pens);
    write(
        frame,
        rect.x + width + DURATION_GAP,
        rect.y,
        &duration,
        pens.dim,
    );
}

/// Um slider na linguagem do RF-519: o rastro clareia até o ponto atual, o resto fica ao longe.
fn track(frame: &mut Buffer, x: u16, y: u16, look: &Look, spots: &[Spot], pens: &Pens) {
    let active = Rgb::from(look.theme.active);
    let rail = Rgb::from(look.theme.frame);
    for (x, spot) in (x..).zip(spots) {
        let (ch, fg) = match *spot {
            Spot::Edge(ch) => (ch, look.lit(rail, NEAR)),
            Spot::Filled(light) => (look.glyph(light), look.lit(active, light)),
            Spot::Knob => (slider::KNOB, look.lit(active, NEAR)),
            Spot::Empty => (look.glyph(FAR), look.lit(rail, FAR)),
        };
        let cell = Cell {
            ch,
            fg,
            ..pens.text
        };
        frame.set(x, y, cell);
    }
}

/// Pinta um retângulo com o fundo do tema.
fn clear(frame: &mut Buffer, rect: Rect, look: &Look) {
    let background = Rgb::from(look.theme.background);
    let cell = Cell {
        ch: ' ',
        fg: background,
        bg: background,
    };
    for y in rect.y..rect.y + rect.height {
        for x in rect.x..rect.x + rect.width {
            frame.set(x, y, cell);
        }
    }
}

fn write(frame: &mut Buffer, x: u16, y: u16, text: &str, style: Cell) {
    for (offset, ch) in (0..).zip(text.chars()) {
        frame.set(x.saturating_add(offset), y, Cell { ch, ..style });
    }
}
