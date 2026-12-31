//! O cromo do player: moldura, cabeçalho, transporte, seek e status (RF-500).
//!
//! Cada parte entra com o item do roteiro que a desenha; por enquanto, o layout, a moldura, o
//! marquee do título, o relógio, os botões do transporte e os sliders de seek, volume e balanço
//! a linha de status e a ajuda.

pub mod border;
pub mod digits;
pub mod frame;
pub mod help;
pub mod layout;
pub mod marquee;
pub mod slider;
pub mod status;
pub mod time;
pub mod transport;
