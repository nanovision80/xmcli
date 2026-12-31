//! Volume e balanço da saída (RF-506).
//!
//! O ganho é aplicado no callback do dispositivo, na última cópia antes do som: aplicado na
//! linha alimentadora, ele só seria ouvido depois de o anel esvaziar. A interface pede pela
//! fila de comandos, a linha alimentadora publica o alvo em [`Gains`] e o callback chega até
//! ele numa rampa, porque um degrau no ganho é um degrau na onda, e isso estala.

use std::sync::atomic::{AtomicU32, Ordering};

use crate::player::CHANNELS;

/// Volume cheio, em %.
pub const VOLUME_MAX: u8 = 100;

/// Balanço todo para um lado, em %. Negativo é esquerda.
pub const BALANCE_MAX: i8 = 100;

/// O que os sliders mostram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Levels {
    /// De 0 a [`VOLUME_MAX`].
    pub volume: u8,
    /// De -[`BALANCE_MAX`], só esquerda, a [`BALANCE_MAX`], só direita.
    pub balance: i8,
}

impl Levels {
    /// O volume dado, com o balanço no centro.
    pub fn centered(volume: u8) -> Self {
        Self { volume, balance: 0 }
    }

    /// Com o volume `step` acima ou abaixo, sem sair da faixa.
    pub fn with_volume_step(self, step: u8, up: bool) -> Self {
        let volume = if up {
            self.volume.saturating_add(step).min(VOLUME_MAX)
        } else {
            self.volume.saturating_sub(step)
        };
        Self { volume, ..self }
    }

    /// Com o balanço `step` para a direita ou para a esquerda, sem sair da faixa.
    pub fn with_balance_step(self, step: i8, right: bool) -> Self {
        let moved = if right {
            self.balance.saturating_add(step)
        } else {
            self.balance.saturating_sub(step)
        };
        Self {
            balance: moved.clamp(-BALANCE_MAX, BALANCE_MAX),
            ..self
        }
    }

    /// O ganho de cada canal: esquerdo e direito.
    ///
    /// O volume entra ao quadrado: o ouvido percebe intensidade em escala quase logarítmica, e
    /// linear o slider pareceria não fazer nada na metade de cima. O balanço só atenua o lado
    /// oposto; subir o outro passaria do limite da amostra.
    pub fn gains(self) -> [f32; CHANNELS] {
        let volume = f32::from(self.volume) / f32::from(VOLUME_MAX);
        let balance = f32::from(self.balance) / f32::from(BALANCE_MAX);
        let master = volume * volume;
        [
            master * (1.0 - balance).min(1.0),
            master * (1.0 + balance).min(1.0),
        ]
    }
}

/// O ganho que o callback deve alcançar.
///
/// Um átomo por canal, sem lock (CLAUDE.md §2, invariante 1). O callback pode ler um canal
/// novo e o outro antigo; a rampa cobre a diferença até a leitura seguinte.
#[derive(Debug)]
pub struct Gains([AtomicU32; CHANNELS]);

impl Gains {
    pub fn new(levels: Levels) -> Self {
        Self(levels.gains().map(|gain| AtomicU32::new(gain.to_bits())))
    }

    pub fn set(&self, levels: Levels) {
        for (slot, gain) in self.0.iter().zip(levels.gains()) {
            slot.store(gain.to_bits(), Ordering::Relaxed);
        }
    }

    pub fn get(&self) -> [f32; CHANNELS] {
        std::array::from_fn(|channel| f32::from_bits(self.0[channel].load(Ordering::Relaxed)))
    }
}

/// Aplica a `samples`, estéreo intercalado, uma rampa de `current` até `target`, e deixa
/// `current` onde ela terminou.
///
/// A rampa dura o buffer inteiro do dispositivo: alguns milissegundos, curto para o dedo e
/// longo para o ouvido.
pub fn apply(samples: &mut [f32], current: &mut [f32; CHANNELS], target: [f32; CHANNELS]) {
    let frames = samples.len() / CHANNELS;
    if frames == 0 {
        return;
    }
    let step: [f32; CHANNELS] =
        std::array::from_fn(|channel| (target[channel] - current[channel]) / frames as f32);
    for frame in samples.chunks_exact_mut(CHANNELS) {
        for ((sample, gain), step) in frame.iter_mut().zip(current.iter_mut()).zip(step) {
            *gain += step;
            *sample *= *gain;
        }
    }
    // A soma dos passos arredonda; o próximo buffer parte do valor exato.
    *current = target;
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: Levels = Levels {
        volume: VOLUME_MAX,
        balance: 0,
    };

    #[test]
    fn volume_cheio_no_centro_nao_mexe_no_som() {
        let mut samples = [0.25, -0.5, 1.0, -1.0];
        let original = samples;
        let mut current = FULL.gains();
        apply(&mut samples, &mut current, FULL.gains());
        assert_eq!(samples, original);
    }

    #[test]
    fn volume_zero_e_silencio() {
        let silent = Levels::centered(0);
        assert_eq!(silent.gains(), [0.0, 0.0]);
        assert_eq!(FULL.with_volume_step(150, false), silent);
    }

    #[test]
    fn balanco_atenua_so_o_lado_oposto() {
        let right = FULL.with_balance_step(BALANCE_MAX, true);
        assert_eq!(right.gains(), [0.0, 1.0]);
        let left = FULL.with_balance_step(BALANCE_MAX, false);
        assert_eq!(left.gains(), [1.0, 0.0]);
        let slightly = FULL.with_balance_step(50, true);
        assert_eq!(slightly.gains(), [0.5, 1.0]);
    }

    #[test]
    fn nenhum_ajuste_sai_da_faixa_nem_amplifica() {
        let mut levels = FULL;
        for _ in 0..50 {
            levels = levels
                .with_volume_step(30, true)
                .with_balance_step(90, false);
            assert!(levels.gains().iter().all(|gain| (0.0..=1.0).contains(gain)));
        }
        assert_eq!(levels.volume, VOLUME_MAX);
        assert_eq!(levels.balance, -BALANCE_MAX);
    }

    #[test]
    fn a_rampa_nao_da_degrau_e_chega_no_alvo() {
        const FRAMES: usize = 256;
        let mut samples = [1.0; FRAMES * CHANNELS];
        let mut current = [0.0, 1.0];
        apply(&mut samples, &mut current, [1.0, 0.0]);

        assert_eq!(current, [1.0, 0.0]);
        let left: Vec<f32> = samples.iter().copied().step_by(CHANNELS).collect();
        let largest = left
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .fold(0.0, f32::max);
        assert!(largest < 2.0 / FRAMES as f32, "degrau de {largest}");
        assert!((left[FRAMES - 1] - 1.0).abs() < 1e-3);
    }

    #[test]
    fn buffer_vazio_nao_muda_o_ganho() {
        let mut current = [0.5, 0.5];
        apply(&mut [], &mut current, [1.0, 1.0]);
        assert_eq!(current, [0.5, 0.5]);
    }

    #[test]
    fn o_alvo_publicado_e_o_lido() {
        let gains = Gains::new(FULL);
        assert_eq!(gains.get(), [1.0, 1.0]);
        let levels = Levels {
            volume: 50,
            balance: -20,
        };
        gains.set(levels);
        assert_eq!(gains.get(), levels.gains());
    }
}
