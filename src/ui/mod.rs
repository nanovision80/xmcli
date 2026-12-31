//! Interface de terminal: o player estilo Winamp (RF-500).
//!
//! [`term`] conversa com o terminal; [`chrome`] desenha o player sobre ele. O palco entra na
//! etapa 6. [`run`] é o laço que junta tudo enquanto a música toca.

pub mod chrome;
pub mod shade;
pub mod term;
pub mod transport;

use std::io;
use std::time::Instant;

use crate::audio::device::{Command, Playback};
use crate::audio::levels::Levels;
use crate::config::{Action, GlyphStyle, Glyphs, Keymap, Settings, Theme, TimeDisplay, Ui};
use crate::song::Song;
use crate::ui::chrome::frame::View;
use crate::ui::shade::Look;
use crate::ui::term::Session;
use crate::ui::term::buffer::Buffer;
use crate::ui::term::color::ColorDepth;
use crate::ui::term::input::{self, Input};
use crate::ui::term::pace::Pacer;
use crate::ui::term::paint::Painter;
use crate::ui::transport::{Step, Transport};

/// Por que a interface terminou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// A música chegou ao fim.
    Ended,
    /// O usuário pediu para sair.
    Quit,
    /// Faixa anterior da lista.
    Previous,
    /// Próxima faixa da lista.
    Next,
    /// A mesma faixa, do começo, no estado dado: parada ou tocando.
    Rewind(Transport),
}

/// O que a interface precisa saber, resolvido uma vez antes do laço.
pub struct Setup<'a> {
    pub settings: &'a Settings,
    pub theme: &'a Theme,
    pub keymap: &'a Keymap,
    pub glyphs: &'a Glyphs,
    /// A profundidade de cor que o terminal aceita (RF-514).
    pub colors: ColorDepth,
    /// Se o terminal entende UTF-8, sem o que os blocos virariam lixo (RF-519).
    pub utf8: bool,
}

/// O terminal nas mãos do player, aberto uma vez para a lista inteira.
///
/// Entrar e sair da tela alternativa a cada faixa mostraria o shell por um instante em cada
/// troca. O que se aprende sobre o terminal — o throughput do `Pacer`, o que já está na tela —
/// também vale de uma faixa para a outra.
pub struct Screen {
    session: Session,
    painter: Painter,
    pacer: Pacer,
    frame: Buffer,
    /// O modo do display de tempo que o usuário escolheu, que vale para a lista inteira.
    time: TimeDisplay,
    /// A família de caracteres em uso, que também vale para a lista inteira.
    glyphs: GlyphStyle,
    /// Volume e balanço, que trocar de faixa não muda.
    levels: Levels,
    /// Se a ajuda está aberta.
    help: bool,
}

impl Screen {
    pub fn open(setup: &Setup) -> io::Result<Self> {
        let session = Session::enter()?;
        let (width, height) = session.size()?;
        Ok(Self {
            session,
            painter: Painter::new(setup.colors),
            pacer: Pacer::new(&setup.settings.ui, setup.colors),
            frame: Buffer::new(width, height),
            time: setup.settings.ui.time_display,
            glyphs: opening_glyphs(setup.settings.ui.glyphs, setup.utf8),
            levels: Levels::centered(setup.settings.audio.volume_percent),
            help: false,
        })
    }

    /// O volume e o balanço com que a próxima faixa deve abrir.
    pub fn levels(&self) -> Levels {
        self.levels
    }
}

/// A família de caracteres com que a tela abre: a configurada, ou símbolos quando ela pede
/// blocos a um terminal que não os entende.
fn opening_glyphs(configured: GlyphStyle, utf8: bool) -> GlyphStyle {
    match configured {
        GlyphStyle::Blocks if !utf8 => GlyphStyle::Symbols,
        other => other,
    }
}

/// Os níveis depois de uma tecla de volume ou de balanço; as outras não os mudam.
fn adjusted(levels: Levels, action: Action, ui: &Ui) -> Levels {
    // Os dois passos vão até 100, então cabem em i8.
    let balance_step = ui.balance_step_percent as i8;
    match action {
        Action::VolumeUp => levels.with_volume_step(ui.volume_step_percent, true),
        Action::VolumeDown => levels.with_volume_step(ui.volume_step_percent, false),
        Action::BalanceRight => levels.with_balance_step(balance_step, true),
        Action::BalanceLeft => levels.with_balance_step(balance_step, false),
        _ => levels,
    }
}

/// Mostra o player até a música acabar ou o usuário deixar a faixa; `title` é o que o marquee
/// rola, e `state` é como a reprodução começou: tocando, ou parada no começo.
///
/// Quadro a quadro: desenha, escreve de uma vez, e espera o intervalo que o [`Pacer`] manda
/// atendendo as teclas. A interface perde quadros, o áudio nunca (CLAUDE.md §2, invariante 2):
/// nada aqui espera pela linha de áudio nem a faz esperar.
pub fn run(
    screen: &mut Screen,
    playback: &mut Playback,
    setup: &Setup,
    song: &Song,
    title: &str,
    mut state: Transport,
) -> io::Result<Exit> {
    let opened = Instant::now();

    loop {
        if playback.is_finished() {
            return Ok(Exit::Ended);
        }
        let view = View {
            song,
            title,
            marquee: &setup.settings.ui.marquee,
            elapsed: opened.elapsed(),
            transport: state,
            position: playback.clock.song_seconds(),
            duration: playback.duration_seconds,
            time: screen.time,
            levels: screen.levels,
            sample_rate: setup.settings.audio.sample_rate,
            state: playback.state.at(playback.clock.audible_frame()),
            keymap: setup.keymap,
            help: screen.help,
        };
        let look = Look::new(
            setup.theme,
            setup.glyphs.ramp(screen.glyphs),
            &setup.settings.ui.light,
        );
        chrome::frame::draw(&mut screen.frame, &look, &view);

        let started = Instant::now();
        let bytes = screen
            .painter
            .present(&screen.frame, screen.session.out())?;
        let pace = screen.pacer.record(bytes, started.elapsed());
        screen.painter.set_depth(pace.depth);

        // Uma rajada de avisos de tamanho vira uma pergunta só ao terminal, no quadro seguinte.
        let mut resized = false;
        while let Some(input) = input::next(started + pace.interval, setup.keymap)? {
            match input {
                Input::Resized => resized = true,
                Input::Action(Action::ToggleTime) => screen.time = screen.time.toggled(),
                Input::Action(Action::CycleGlyphs) => screen.glyphs = screen.glyphs.next(),
                Input::Action(Action::ToggleHelp) => screen.help = !screen.help,
                Input::Action(
                    action @ (Action::VolumeUp
                    | Action::VolumeDown
                    | Action::BalanceLeft
                    | Action::BalanceRight),
                ) => {
                    let levels = adjusted(screen.levels, action, &setup.settings.ui);
                    // Fila cheia: o som não mudou, e o slider não pode mentir.
                    if playback.send(Command::Levels(levels)) {
                        screen.levels = levels;
                    }
                }
                Input::Action(action) => match transport::press(state, action) {
                    Step::Stay => {}
                    // Fila cheia: o pedido não entrou, e o botão não pode mentir.
                    Step::Pause if playback.send(Command::Pause) => state = Transport::Paused,
                    Step::Resume if playback.send(Command::Resume) => state = Transport::Playing,
                    Step::Pause | Step::Resume => {}
                    Step::Seek { forward } => {
                        let target = transport::seek_target(
                            playback.clock.song_seconds(),
                            playback.duration_seconds,
                            f64::from(setup.settings.ui.seek_step_seconds),
                            forward,
                        );
                        // Fila cheia com a tecla segurada: o próximo toque tenta de novo.
                        let _ = playback.send(Command::Seek(target));
                    }
                    Step::Leave(exit) => {
                        playback.stop();
                        return Ok(exit);
                    }
                },
            }
        }
        if resized {
            let (width, height) = screen.session.size()?;
            screen.frame = Buffer::new(width, height);
            screen.painter.invalidate();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocos_so_abrem_em_terminal_utf8() {
        use GlyphStyle::{Blocks, Letters, Symbols};
        assert_eq!(opening_glyphs(Blocks, true), Blocks);
        assert_eq!(opening_glyphs(Blocks, false), Symbols);
        // As famílias em ASCII servem em qualquer terminal.
        assert_eq!(opening_glyphs(Letters, false), Letters);
    }

    #[test]
    fn cada_tecla_de_nivel_anda_o_passo_configurado() {
        let settings = crate::config::resolve(None, std::iter::empty(), &serde_json::json!({}))
            .expect("a configuração padrão é válida");
        let ui = &settings.ui;
        let start = Levels::centered(50);
        let after = |action| adjusted(start, action, ui);

        assert_eq!(after(Action::VolumeUp).volume, 50 + ui.volume_step_percent);
        assert_eq!(
            after(Action::VolumeDown).volume,
            50 - ui.volume_step_percent
        );
        let step = ui.balance_step_percent as i8;
        assert_eq!(after(Action::BalanceRight).balance, step);
        assert_eq!(after(Action::BalanceLeft).balance, -step);
        assert_eq!(after(Action::Quit), start);
    }
}
