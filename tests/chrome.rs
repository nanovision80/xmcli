//! O cromo do player visto por um terminal (RF-501 a RF-505, RF-513, RF-519, CLAUDE.md §7).
//!
//! A matriz da §7: os três tamanhos de referência em truecolor, e o menor deles em cada
//! profundidade de cor. O marquee no meio da rolagem, o transporte pausado sem cor nenhuma, a
//! barra de seek no meio da faixa em cada família de caracteres, o tempo restante e o terminal
//! abaixo do mínimo, que ainda não tem modo shade.

mod vt;

use std::time::Duration;

use serde_json::json;
use xmcli::audio::levels::Levels;
use xmcli::bus::snapshot::Snapshot;
use xmcli::config::{self, GlyphStyle, Settings, TimeDisplay};
use xmcli::song::{Dialect, Song};
use xmcli::ui::chrome::frame::{self, View};
use xmcli::ui::chrome::marquee;
use xmcli::ui::shade::Look;
use xmcli::ui::term::buffer::Buffer;
use xmcli::ui::term::color::ColorDepth;
use xmcli::ui::term::paint::Painter;
use xmcli::ui::transport::Transport;

use vt::{assert_snapshot, depth_label, show};

/// Tamanhos de referência da §7: o mínimo, um comum e um grande.
const SIZES: [(u16, u16); 3] = [(80, 24), (120, 40), (200, 60)];

/// Título longo o bastante para rolar em 80 colunas e curto o bastante para caber em 200.
const TITLE: &str = "Space Debris by Captain of Image, 1991. Greetings to all trackers";

/// Duração da faixa desenhada, em segundos.
const DURATION: f64 = 297.0;

/// Arquivo de onde o título veio.
const FILE: &str = "space_debris.mod";

/// Onde a música está no quadro desenhado.
const STATE: Snapshot = Snapshot {
    order: 7,
    pattern: 0x2A,
    row: 0x3C,
    speed: 6,
    bpm: 125,
    ..Snapshot::IDLE
};

fn song() -> Song {
    Song {
        dialect: Dialect::ProTracker,
        title: TITLE.to_owned(),
        tracker: None,
        channels: 4,
        orders: 48,
        patterns: 43,
        instruments: Vec::new(),
        samples: Vec::new(),
        message: None,
    }
}

fn settings() -> Settings {
    config::resolve(None, std::iter::empty(), &json!({})).expect("a configuração padrão é válida")
}

/// O quadro de uma faixa de [`DURATION`] segundos, tocando do começo, com o que `adjust`
/// mudar na vista.
fn drawn_with(width: u16, height: u16, adjust: impl FnOnce(&mut View<'_>)) -> Buffer {
    drawn_in(settings().ui.glyphs, width, height, adjust)
}

/// O mesmo, na família de caracteres pedida.
fn drawn_in(
    style: GlyphStyle,
    width: u16,
    height: u16,
    adjust: impl FnOnce(&mut View<'_>),
) -> Buffer {
    let settings = settings();
    let song = song();
    let title = marquee::text(&song.title, FILE);
    let keymap = config::keymap(None).expect("as teclas padrão são válidas");
    let mut view = View {
        song: &song,
        title: &title,
        marquee: &settings.ui.marquee,
        elapsed: Duration::ZERO,
        transport: Transport::Playing,
        position: 0.0,
        duration: DURATION,
        time: TimeDisplay::Elapsed,
        levels: Levels::centered(settings.audio.volume_percent),
        sample_rate: settings.audio.sample_rate,
        state: Some(STATE),
        keymap: &keymap,
        help: false,
    };
    adjust(&mut view);
    let mut buffer = Buffer::new(width, height);
    let (theme, glyphs) = (config::theme(&settings), config::glyphs());
    let look = Look::new(&theme, glyphs.ramp(style), &settings.ui.light);
    frame::draw(&mut buffer, &look, &view);
    buffer
}

fn drawn(width: u16, height: u16) -> Buffer {
    drawn_with(width, height, |_| {})
}

#[test]
fn moldura_nos_tamanhos_de_referencia() {
    for (width, height) in SIZES {
        let depth = ColorDepth::TrueColor;
        let name = format!("moldura-{width}x{height}-{}", depth_label(depth));
        assert_snapshot(&name, &show(&drawn(width, height), depth));
    }
}

#[test]
fn moldura_em_cada_profundidade() {
    for depth in [ColorDepth::Mono, ColorDepth::Ansi16, ColorDepth::Ansi256] {
        let name = format!("moldura-80x24-{}", depth_label(depth));
        assert_snapshot(&name, &show(&drawn(80, 24), depth));
    }
}

#[test]
fn marquee_no_meio_e_no_fim_da_rolagem() {
    let marquee = settings().ui.marquee;
    let pause = Duration::from_millis(u64::from(marquee.pause_ms));
    let step = Duration::from_secs(1) / u32::from(marquee.chars_per_second);
    let depth = ColorDepth::TrueColor;

    // Cinco passos depois da pausa inicial, o título andou cinco caracteres.
    let moving = drawn_with(80, 24, |view| view.elapsed = pause + step * 5);
    assert_snapshot("marquee-rolando-80x24", &show(&moving, depth));
    // Em 80 colunas o texto tem 24 posições a percorrer. Trinta passos depois da pausa
    // inicial ele está na pausa final, com o fim à mostra.
    let end = drawn_with(80, 24, |view| view.elapsed = pause + step * 30);
    assert_snapshot("marquee-no-fim-80x24", &show(&end, depth));
}

#[test]
fn transporte_pausado_aparece_sem_cor() {
    // Sem cor, só os caracteres da borda dizem qual botão está ativo.
    let paused = drawn_with(80, 24, |view| view.transport = Transport::Paused);
    assert_snapshot(
        "transporte-pausado-80x24-mono",
        &show(&paused, ColorDepth::Mono),
    );
}

#[test]
fn seek_mostra_a_posicao_na_faixa() {
    // Um terço da faixa: um terço da barra já tocado, clareando até o ponto.
    let third = drawn_with(80, 24, |view| view.position = DURATION / 3.0);
    assert_snapshot(
        "seek-um-terco-80x24-truecolor",
        &show(&third, ColorDepth::TrueColor),
    );
}

#[test]
fn volume_e_balanco_aparecem_sem_cor() {
    let quiet = drawn_with(80, 24, |view| {
        view.levels = Levels {
            volume: 40,
            balance: -60,
        };
    });
    assert_snapshot("niveis-80x24-mono", &show(&quiet, ColorDepth::Mono));
}

#[test]
fn status_sem_estado_mostra_tracos() {
    // Parado no começo nada soou ainda: a linha guarda o lugar dos números, sem inventá-los.
    let stopped = drawn_with(80, 24, |view| {
        view.transport = Transport::Stopped;
        view.state = None;
    });
    assert_snapshot("parado-80x24-mono", &show(&stopped, ColorDepth::Mono));
}

#[test]
fn ajuda_sobre_o_palco() {
    // No menor terminal o painel ainda cabe inteiro entre a moldura e os controles.
    let help = drawn_with(80, 24, |view| view.help = true);
    assert_snapshot("ajuda-80x24-mono", &show(&help, ColorDepth::Mono));
    assert_snapshot("ajuda-80x24-truecolor", &show(&help, ColorDepth::TrueColor));
}

#[test]
fn cada_familia_de_caracteres() {
    let position = DURATION * 2.0 / 3.0;
    for (style, name) in [
        (GlyphStyle::Letters, "letras"),
        (GlyphStyle::Symbols, "simbolos"),
    ] {
        let frame = drawn_in(style, 80, 24, |view| view.position = position);
        assert_snapshot(
            &format!("{name}-80x24-truecolor"),
            &show(&frame, ColorDepth::TrueColor),
        );
    }
}

#[test]
fn nada_some_no_fundo_em_nenhuma_profundidade() {
    // A luz que recua escurece a cor; ao converter para 16 cores ela não pode virar o fundo.
    let frame = drawn_with(80, 24, |view| view.position = DURATION / 2.0);
    for depth in [
        ColorDepth::Ansi16,
        ColorDepth::Ansi256,
        ColorDepth::TrueColor,
    ] {
        for cell in frame.cells().iter().filter(|cell| cell.ch != ' ') {
            assert_ne!(depth.ink(cell.fg), depth.ink(cell.bg), "{depth:?} {cell:?}");
        }
    }
}

#[test]
fn a_luz_e_o_status_cabem_na_banda_baixa() {
    /// RNF-07: teto de banda em `--low-bandwidth`, em bytes por segundo.
    const LOW_BANDWIDTH: usize = 60 * 1_024;
    /// Linhas por segundo com speed 1 a 125 BPM: o status mudando mais que em música normal.
    const ROWS_PER_SECOND: f64 = 50.0;
    let fps = settings().ui.fps_max;

    for (width, height) in SIZES {
        let mut painter = Painter::new(ColorDepth::TrueColor);
        let mut at = |frame: u16| {
            let seconds = f64::from(frame) / f64::from(fps);
            let drawn = drawn_with(width, height, |view| {
                view.position = seconds;
                view.state = Some(Snapshot {
                    row: (seconds * ROWS_PER_SECOND) as u16,
                    ..STATE
                });
            });
            painter.encode(&drawn).len()
        };
        // O primeiro quadro pinta a tela inteira; os seguintes, só o que a luz e o status mudaram.
        let first = at(0);
        let second: usize = (1..=fps).map(&mut at).sum();
        println!("{width}x{height}: primeiro {first} B, depois {second} B/s");
        assert!(second < LOW_BANDWIDTH, "{width}x{height}: {second} B/s");
    }
}

#[test]
fn tempo_restante() {
    let remaining = drawn_with(80, 24, |view| {
        view.position = DURATION / 3.0;
        view.time = TimeDisplay::Remaining;
    });
    assert_snapshot(
        "tempo-restante-80x24-truecolor",
        &show(&remaining, ColorDepth::TrueColor),
    );
}

#[test]
fn terminal_pequeno_avisa_o_minimo() {
    assert_snapshot(
        "pequeno-79x24-truecolor",
        &show(&drawn(79, 24), ColorDepth::TrueColor),
    );
}
