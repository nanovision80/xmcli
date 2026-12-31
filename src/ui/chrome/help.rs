//! O que a ajuda mostra: cada ação com as teclas em vigor (RF-710).
//!
//! As teclas saem do keymap, com as do usuário por cima, e aparecem com o nome que têm no
//! arquivo de configuração. Os textos ficam em ASCII, como o resto do cromo (§3.5 dos
//! requisitos): por isso as palavras escolhidas não têm acento.

use crate::config::{Action, Keymap};

/// O título, aberto na borda do painel.
pub const TITLE: &str = " teclas ";

/// Colunas de texto reservadas às teclas, com o espaço até a descrição.
pub const KEYS_WIDTH: usize = 10;

/// Largura de uma coluna inteira.
pub const COLUMN_WIDTH: u16 = 33;

/// As duas colunas: o nome dela e as ações, na ordem em que aparecem.
type Column = (&'static str, [(Action, &'static str); 8]);
const COLUMNS: [Column; 2] = [
    (
        "MUSICA",
        [
            (Action::PlayPause, "tocar ou pausar"),
            (Action::Previous, "faixa anterior"),
            (Action::Play, "tocar"),
            (Action::Pause, "pausar ou retomar"),
            (Action::Stop, "parar"),
            (Action::Next, "faixa seguinte"),
            (Action::SeekBackward, "recuar"),
            (Action::SeekForward, "adiantar"),
        ],
    ),
    (
        "SOM E TELA",
        [
            (Action::VolumeUp, "aumentar o volume"),
            (Action::VolumeDown, "baixar o volume"),
            (Action::BalanceLeft, "som para a esquerda"),
            (Action::BalanceRight, "som para a direita"),
            (Action::ToggleTime, "tempo tocado/restante"),
            (Action::CycleGlyphs, "trocar os caracteres"),
            (Action::ToggleHelp, "abrir ou fechar a ajuda"),
            (Action::Quit, "sair"),
        ],
    ),
];

/// Uma linha: as teclas de uma ação e o que ela faz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub keys: String,
    pub does: &'static str,
}

/// As colunas da ajuda, com o nome de cada uma. Ação sem tecla não aparece: não há o que
/// apertar.
pub fn columns(keymap: &Keymap) -> [(&'static str, Vec<Line>); 2] {
    COLUMNS.map(|(name, actions)| {
        let lines = actions.into_iter().filter_map(|(action, does)| {
            let keys = fitting(&keymap.names(action))?;
            Some(Line { keys, does })
        });
        (name, lines.collect())
    })
}

/// As teclas que cabem na coluna delas. A primeira entra sempre, porque sem ela a linha não
/// diria nada; `None` se não houver nenhuma.
fn fitting(names: &[String]) -> Option<String> {
    let (first, rest) = names.split_first()?;
    let mut keys = first.clone();
    for name in rest {
        // O espaço antes do nome e o que separa da descrição.
        if keys.chars().count() + name.chars().count() + 2 > KEYS_WIDTH {
            break;
        }
        keys = format!("{keys} {name}");
    }
    Some(keys)
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use serde_json::json;

    use super::*;
    use crate::config;

    fn default_keymap() -> Keymap {
        config::keymap(None).expect("as teclas padrão são válidas")
    }

    #[test]
    fn toda_acao_com_tecla_padrao_esta_na_ajuda() {
        let bound: HashMap<String, Action> =
            serde_json::from_str(include_str!("../../../config/keymap.json"))
                .expect("o keymap padrão é válido");
        let bound: HashSet<Action> = bound.into_values().collect();
        let shown: HashSet<Action> = COLUMNS
            .iter()
            .flat_map(|(_, actions)| actions.iter().map(|(action, _)| *action))
            .collect();
        assert_eq!(shown, bound);
    }

    #[test]
    fn os_textos_sao_ascii_e_cabem_na_coluna() {
        for (name, lines) in columns(&default_keymap()) {
            assert!(name.is_ascii());
            for line in lines {
                assert!(line.does.is_ascii(), "{line:?}");
                assert!(line.keys.len() < KEYS_WIDTH, "{line:?}");
                assert!(
                    KEYS_WIDTH + line.does.len() <= usize::from(COLUMN_WIDTH),
                    "{line:?}"
                );
            }
        }
    }

    #[test]
    fn a_ajuda_mostra_as_teclas_do_usuario() {
        let user = json!({"keys": {"p": "stop", "v": null, "t": null}});
        let keymap = config::keymap(Some(&user)).expect("as teclas do teste são válidas");
        let [(_, music), (_, screen)] = columns(&keymap);
        let stop = music.iter().find(|line| line.does == "parar");
        assert_eq!(stop.map(|line| line.keys.as_str()), Some("p"));
        assert!(screen.iter().all(|line| !line.does.starts_with("tempo")));
    }

    #[test]
    fn teclas_demais_param_no_que_cabe() {
        let names = |names: &[&str]| names.iter().map(|&name| name.into()).collect::<Vec<_>>();
        assert_eq!(fitting(&names(&["q", "ctrl+c"])), Some("q ctrl+c".into()));
        assert_eq!(fitting(&names(&["a", "b", "ctrl+c"])), Some("a b".into()));
        // Uma tecla só, mais larga que a coluna, ainda aparece inteira.
        let long = "ctrl+alt+pagedown";
        assert_eq!(fitting(&names(&[long])), Some(long.into()));
        assert_eq!(fitting(&[]), None);
    }
}
