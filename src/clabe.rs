/// Indica si un texto es una CLABE bien formada: 18 dígitos y un dígito
/// verificador correcto. No dice si la cuenta existe.
///
/// ```
/// use banxico_cep::es_clabe_valida;
///
/// assert!(es_clabe_valida("012180000000000044"));
/// assert!(!es_clabe_valida("012180000000000045"));
/// ```
#[must_use]
pub fn es_clabe_valida(texto: &str) -> bool {
    let digitos = texto.as_bytes();
    if digitos.len() != 18 || !digitos.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let pesos = [3, 7, 1].into_iter().cycle();
    let suma: u8 = digitos[..17]
        .iter()
        .zip(pesos)
        .map(|(d, peso)| (d - b'0') * peso % 10)
        .sum();
    (10 - suma % 10) % 10 == digitos[17] - b'0'
}
