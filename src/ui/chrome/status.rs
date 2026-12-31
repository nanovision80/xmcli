//! O texto da linha de status: o "128 kbps / 44 kHz / stereo" do Winamp, em língua de tracker
//! (RF-507).
//!
//! Os números têm largura fixa, para a linha não tremer enquanto a música anda. Order, padrão
//! e linha vão em hexadecimal, como no FastTracker II: nos quatro formatos eles vão até 255, e
//! assim cabem em dois dígitos.

use crate::bus::snapshot::Snapshot;
use crate::song::Song;

/// Hertz em um quilohertz.
const HZ_PER_KHZ: f64 = 1_000.0;

/// O que a faixa é, e não muda enquanto toca: formato, canais e taxa de amostragem.
pub fn source(song: &Song, sample_rate: u32) -> String {
    format!(
        "{} {}ch {}kHz",
        song.dialect.extension().to_ascii_uppercase(),
        song.channels,
        f64::from(sample_rate) / HZ_PER_KHZ,
    )
}

/// Onde a música está, em pares de rótulo e valor; traços enquanto nada soou.
pub fn position(state: Option<Snapshot>) -> [(&'static str, String); 4] {
    let (bpm, speed, order, row) = match state {
        Some(state) => (
            format!("{:3}", state.bpm),
            format!("{:02}", state.speed),
            format!("{:02X}/{:02X}", state.order, state.pattern),
            format!("{:02X}", state.row),
        ),
        None => ("---".into(), "--".into(), "--/--".into(), "--".into()),
    };
    [("BPM", bpm), ("SPD", speed), ("ORD", order), ("ROW", row)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::Dialect;

    fn song(dialect: Dialect, channels: u16) -> Song {
        Song {
            dialect,
            title: String::new(),
            tracker: None,
            channels,
            orders: 1,
            patterns: 1,
            instruments: Vec::new(),
            samples: Vec::new(),
            message: None,
        }
    }

    fn text(state: Option<Snapshot>) -> String {
        position(state)
            .map(|(label, value)| format!("{label} {value}"))
            .join(" ")
    }

    #[test]
    fn a_taxa_aparece_sem_casas_sobrando() {
        let xm = song(Dialect::FastTracker2, 8);
        assert_eq!(source(&xm, 44_100), "XM 8ch 44.1kHz");
        assert_eq!(source(&xm, 48_000), "XM 8ch 48kHz");
        assert_eq!(source(&xm, 22_050), "XM 8ch 22.05kHz");
    }

    #[test]
    fn posicao_em_hexadecimal_e_andamento_em_decimal() {
        let state = Snapshot {
            order: 7,
            pattern: 0x2A,
            row: 0x3C,
            speed: 6,
            bpm: 125,
            ..Snapshot::IDLE
        };
        assert_eq!(text(Some(state)), "BPM 125 SPD 06 ORD 07/2A ROW 3C");
    }

    #[test]
    fn a_largura_nao_muda_com_os_numeros() {
        let widest = Snapshot {
            order: 0xFF,
            pattern: 0xFF,
            row: 0xFF,
            speed: 31,
            bpm: 255,
            ..Snapshot::IDLE
        };
        let width = text(None).len();
        assert_eq!(text(Some(widest)).len(), width);
        assert_eq!(text(Some(Snapshot::IDLE)).len(), width);
    }
}
