// Sequências de caracteres do escuro ao claro (RF-519).
//
// Este arquivo é a DEFINIÇÃO ÚNICA do formato de `config/glyphs.json`. Como `settings.rs`, é
// incluído por `build.rs` para que uma sequência inválida quebre a compilação; por isso só
// depende de `serde` e da biblioteca padrão, e os comentários de topo são `//`. A documentação
// do módulo está na declaração `mod glyphs` em `mod.rs`.
use serde::Deserialize;

/// Menor sequência aceita: com um caractere só, luz e sombra seriam iguais.
const RAMP_MIN_CHARS: usize = 2;

/// Os blocos de preenchimento do Unicode (Block Elements).
const BLOCK_ELEMENTS: std::ops::RangeInclusive<char> = '\u{2580}'..='\u{259f}';

/// Caracteres visíveis em ordem de luz, do mais escuro ao mais claro.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Ramp(Vec<char>);

impl Ramp {
    /// Nunca vazia: pelo menos o mais escuro e o mais claro.
    pub fn chars(&self) -> &[char] {
        &self.0
    }
}

impl TryFrom<String> for Ramp {
    type Error = String;

    /// Só entra o que ocupa exatamente uma célula em qualquer terminal: ASCII visível e
    /// blocos. Um caractere largo empurraria o resto da linha.
    fn try_from(text: String) -> Result<Self, Self::Error> {
        let chars: Vec<char> = text.chars().collect();
        if chars.len() < RAMP_MIN_CHARS {
            return Err(format!(
                "a sequência \"{text}\" precisa de pelo menos {RAMP_MIN_CHARS} caracteres"
            ));
        }
        match chars
            .iter()
            .find(|ch| !ch.is_ascii_graphic() && !BLOCK_ELEMENTS.contains(ch))
        {
            Some(ch) => Err(format!("{ch:?} não é ASCII visível nem bloco")),
            None => Ok(Self(chars)),
        }
    }
}

/// A sequência de cada família de caracteres.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Glyphs {
    pub symbols: Ramp,
    pub letters: Ramp,
    pub blocks: Ramp,
}
