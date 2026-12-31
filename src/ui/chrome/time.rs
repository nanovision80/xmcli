//! O display de tempo, decorrido ou restante (RF-505).
//!
//! ` 01:23` ou `-03:34`, como no Winamp; a duração aparece ao lado, na barra de seek. Os
//! segundos são truncados dos dois lados, de modo que decorrido e restante sempre somam a
//! duração mostrada.

use crate::config::TimeDisplay;

const SECONDS_PER_MINUTE: u64 = 60;

/// Antes do tempo restante.
const REMAINING_SIGN: char = '-';
/// No lugar do sinal, no decorrido: o texto não muda de largura ao alternar.
const ELAPSED_SIGN: char = ' ';

/// Uma duração como `mm:ss`; minutos passam de dois dígitos quando precisam.
pub fn clock(seconds: f64) -> String {
    clock_padded(whole_seconds(seconds), 0)
}

/// O tempo que o relógio mostra, sempre com a mesma largura ao longo da faixa: ` 01:23` ou
/// `-03:34`.
pub fn display(mode: TimeDisplay, position: f64, duration: f64) -> String {
    let total = whole_seconds(duration);
    let elapsed = whole_seconds(position).min(total);
    let (sign, shown) = match mode {
        TimeDisplay::Elapsed => (ELAPSED_SIGN, elapsed),
        TimeDisplay::Remaining => (REMAINING_SIGN, total - elapsed),
    };
    // Tantos dígitos de minuto quanto a duração, para não mudar de largura no meio da faixa.
    format!("{sign}{}", clock_padded(shown, minute_digits(total)))
}

fn whole_seconds(seconds: f64) -> u64 {
    // Negativo e NaN viram zero: posição de antes da primeira entrega, duração desconhecida.
    seconds.max(0.0) as u64
}

fn minute_digits(seconds: u64) -> usize {
    (seconds / SECONDS_PER_MINUTE).to_string().len()
}

/// `mm:ss`, com os minutos em pelo menos dois dígitos ou em `digits`, o que for maior.
fn clock_padded(seconds: u64, digits: usize) -> String {
    const MIN_MINUTE_DIGITS: usize = 2;
    let digits = digits.max(MIN_MINUTE_DIGITS);
    format!(
        "{:0digits$}:{:02}",
        seconds / SECONDS_PER_MINUTE,
        seconds % SECONDS_PER_MINUTE
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duracao_em_minutos_e_segundos() {
        assert_eq!(clock(0.0), "00:00");
        assert_eq!(clock(297.9), "04:57");
        assert_eq!(clock(6_000.0), "100:00");
        assert_eq!(clock(-1.0), "00:00");
    }

    #[test]
    fn decorrido_e_restante_somam_a_duracao() {
        assert_eq!(display(TimeDisplay::Elapsed, 83.6, 297.9), " 01:23");
        assert_eq!(display(TimeDisplay::Remaining, 83.6, 297.9), "-03:34");
        assert_eq!(display(TimeDisplay::Remaining, 0.0, 297.9), "-04:57");
    }

    #[test]
    fn posicao_alem_do_fim_para_no_fim() {
        assert_eq!(display(TimeDisplay::Elapsed, 400.0, 297.0), " 04:57");
        assert_eq!(display(TimeDisplay::Remaining, 400.0, 297.0), "-00:00");
    }

    #[test]
    fn a_largura_nao_muda_na_faixa_nem_ao_alternar() {
        const DURATION: f64 = 6_000.0;
        for position in [0.0, 59.0, 600.0, 5_999.0] {
            for mode in [TimeDisplay::Elapsed, TimeDisplay::Remaining] {
                let text = display(mode, position, DURATION);
                assert_eq!(text.chars().count(), "-100:00".len());
            }
        }
        assert_eq!(display(TimeDisplay::Elapsed, 5.0, DURATION), " 000:05");
    }
}
