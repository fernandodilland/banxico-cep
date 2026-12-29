use crate::MontoInvalido;
use std::{fmt, str::FromStr};

/// Una cantidad en pesos, guardada en centavos para no perder precisión.
///
/// ```
/// use banxico_cep::Monto;
///
/// let monto: Monto = "1250.5".parse()?;
/// assert_eq!(monto.centavos(), 125_050);
/// assert_eq!(monto.to_string(), "1250.50");
/// # Ok::<(), banxico_cep::MontoInvalido>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Monto(u64);

impl Monto {
    /// Crea una cantidad a partir de centavos.
    #[must_use]
    pub const fn desde_centavos(centavos: u64) -> Self {
        Self(centavos)
    }

    /// La cantidad en centavos.
    #[must_use]
    pub const fn centavos(self) -> u64 {
        self.0
    }
}

impl FromStr for Monto {
    type Err = MontoInvalido;

    fn from_str(texto: &str) -> Result<Self, Self::Err> {
        leer(texto).map(Self).ok_or(MontoInvalido(()))
    }
}

fn leer(texto: &str) -> Option<u64> {
    let (pesos, decimales) = texto.split_once('.').unwrap_or((texto, "0"));
    let digitos = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    if !digitos(pesos) || !digitos(decimales) || decimales.len() > 2 {
        return None;
    }
    let mut centavos: u64 = decimales.parse().ok()?;
    if decimales.len() == 1 {
        centavos *= 10;
    }
    pesos
        .parse::<u64>()
        .ok()?
        .checked_mul(100)?
        .checked_add(centavos)
}

impl fmt::Display for Monto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}
