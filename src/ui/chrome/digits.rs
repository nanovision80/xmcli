//! Dígitos grandes para o display de tempo (RF-505, RF-519).

/// Altura de todos os desenhos, em linhas.
pub const HEIGHT: u16 = 5;

/// Uma coluna vazia entre um desenho e o seguinte.
const GAP: usize = 1;

/// Célula preenchida num desenho; o resto é vazio.
const INK: u8 = b'#';

type Shape = [&'static str; HEIGHT as usize];

const DIGITS: [Shape; 10] = [
    ["###", "# #", "# #", "# #", "###"],
    [" # ", "## ", " # ", " # ", "###"],
    ["###", "  #", "###", "#  ", "###"],
    ["###", "  #", " ##", "  #", "###"],
    ["# #", "# #", "###", "  #", "  #"],
    ["###", "#  ", "###", "  #", "###"],
    ["###", "#  ", "###", "# #", "###"],
    ["###", "  #", "  #", "  #", "  #"],
    ["###", "# #", "###", "# #", "###"],
    ["###", "# #", "###", "  #", "###"],
];
const COLON: Shape = [" ", "#", " ", "#", " "];
const MINUS: Shape = ["   ", "   ", "###", "   ", "   "];
/// O lugar do sinal quando não há sinal.
const BLANK: Shape = ["   "; HEIGHT as usize];

/// O desenho de um caractere do display. O que não é dígito, `:` ou `-` fica em branco.
fn shape(ch: char) -> &'static Shape {
    match ch {
        ':' => &COLON,
        '-' => &MINUS,
        _ => ch
            .to_digit(10)
            .map_or(&BLANK, |digit| &DIGITS[digit as usize]),
    }
}

/// Quantas colunas `text` ocupa.
pub fn width(text: &str) -> usize {
    let shapes = text.chars().map(|ch| shape(ch)[0].len() + GAP);
    shapes.sum::<usize>().saturating_sub(GAP)
}

/// As células preenchidas de `text`, como coluna e linha a partir do canto superior esquerdo.
pub fn cells(text: &str) -> Vec<(u16, u16)> {
    let mut cells = Vec::new();
    let mut left = 0;
    for ch in text.chars() {
        let shape = shape(ch);
        for (row, line) in (0..).zip(shape) {
            let filled = (left..).zip(line.bytes()).filter(|&(_, byte)| byte == INK);
            cells.extend(filled.map(|(column, _)| (column, row)));
        }
        // Os desenhos têm no máximo três colunas, e o display, uma dezena de caracteres.
        left += (shape[0].len() + GAP) as u16;
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todas_as_linhas_de_um_desenho_tem_a_mesma_largura() {
        for shape in DIGITS.iter().chain([&COLON, &MINUS, &BLANK]) {
            assert!(shape.iter().all(|line| line.len() == shape[0].len()));
        }
    }

    #[test]
    fn nenhum_digito_se_parece_com_outro() {
        for (index, digit) in DIGITS.iter().enumerate() {
            assert!(!DIGITS[index + 1..].contains(digit), "{index}");
        }
    }

    #[test]
    fn a_largura_cobre_todas_as_celulas() {
        let text = "-88:88";
        let right = cells(text).into_iter().map(|(x, _)| usize::from(x)).max();
        assert_eq!(right, Some(width(text) - 1));
    }

    #[test]
    fn o_sinal_ausente_ocupa_o_mesmo_lugar() {
        assert_eq!(width(" 01:23"), width("-01:23"));
    }
}
