//! Se o terminal entende UTF-8 (RF-519).
//!
//! Os blocos `░▒▓█` são a família padrão e não existem em ASCII: num terminal de outra
//! codificação cada um viraria três caracteres de lixo e empurraria a linha. Como a cor
//! ([`super::color`]), quem responde é o ambiente, e na dúvida a resposta é não.

use std::ffi::OsString;

/// As variáveis de localidade, da que mais manda para a que menos manda (POSIX).
const LOCALE_VARS: [&str; 3] = ["LC_ALL", "LC_CTYPE", "LANG"];

/// Como as localidades escrevem o nome da codificação, em minúsculas.
const UTF8_NAMES: [&str; 2] = ["utf-8", "utf8"];

/// Decide a partir do ambiente. `var` devolve o valor de uma variável, ou `None`.
///
/// No Windows não há localidade no ambiente, e nem precisa: a biblioteca padrão entrega
/// UTF-16 ao console.
pub fn is_utf8(var: impl Fn(&str) -> Option<OsString>) -> bool {
    cfg!(windows) || locale_is_utf8(var)
}

fn locale_is_utf8(var: impl Fn(&str) -> Option<OsString>) -> bool {
    // Variável vazia vale como ausente: é a regra do POSIX.
    let locale = LOCALE_VARS
        .iter()
        .filter_map(|name| var(name))
        .find(|value| !value.is_empty());
    let Some(locale) = locale else {
        return false;
    };
    let locale = locale.to_string_lossy().to_lowercase();
    UTF8_NAMES.iter().any(|name| locale.contains(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf8(vars: &[(&str, &str)]) -> bool {
        locale_is_utf8(|name| {
            let found = vars.iter().find(|(known, _)| *known == name);
            found.map(|(_, value)| OsString::from(value))
        })
    }

    #[test]
    fn a_localidade_diz_a_codificacao() {
        assert!(utf8(&[("LANG", "pt_BR.UTF-8")]));
        assert!(utf8(&[("LANG", "en_US.utf8")]));
        assert!(utf8(&[("LC_CTYPE", "UTF-8")]));
        assert!(!utf8(&[("LANG", "pt_BR.ISO-8859-1")]));
        assert!(!utf8(&[("LANG", "C")]));
    }

    #[test]
    fn lc_all_vence_e_vazia_nao_conta() {
        assert!(!utf8(&[("LC_ALL", "C"), ("LANG", "pt_BR.UTF-8")]));
        assert!(utf8(&[("LC_ALL", ""), ("LANG", "pt_BR.UTF-8")]));
    }

    #[test]
    fn sem_localidade_na_duvida_nao() {
        assert!(!utf8(&[]));
    }
}
