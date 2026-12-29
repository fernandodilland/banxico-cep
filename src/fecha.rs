use crate::FechaInvalida;
use std::{fmt, str::FromStr};

/// Un día del calendario, que se lee y escribe como `2026-12-31`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fecha {
    anio: u16,
    mes: u8,
    dia: u8,
}

impl Fecha {
    /// Crea una fecha.
    ///
    /// # Errors
    ///
    /// Si el día no existe en el calendario.
    pub fn new(anio: u16, mes: u8, dia: u8) -> Result<Self, FechaInvalida> {
        let bisiesto =
            anio.is_multiple_of(4) && (!anio.is_multiple_of(100) || anio.is_multiple_of(400));
        let dias = match mes {
            4 | 6 | 9 | 11 => 30,
            2 if bisiesto => 29,
            2 => 28,
            1..=12 => 31,
            _ => 0,
        };
        let valida = (1..=dias).contains(&dia) && anio <= 9999;
        if valida {
            Ok(Self { anio, mes, dia })
        } else {
            Err(FechaInvalida(()))
        }
    }

    /// El año.
    #[must_use]
    pub fn anio(self) -> u16 {
        self.anio
    }

    /// El mes, del 1 al 12.
    #[must_use]
    pub fn mes(self) -> u8 {
        self.mes
    }

    /// El día del mes.
    #[must_use]
    pub fn dia(self) -> u8 {
        self.dia
    }

    /// `ddmmaaaa`, como en la cadena original.
    pub(crate) fn compacta(self) -> String {
        format!("{:02}{:02}{:04}", self.dia, self.mes, self.anio)
    }

    pub(crate) fn desde_compacta(texto: &str) -> Result<Self, FechaInvalida> {
        let numero = solo_digitos(texto, 8)?;
        let parte = |n: u32| u8::try_from(n % 100).map_err(|_| FechaInvalida(()));
        let anio = u16::try_from(numero % 10_000).map_err(|_| FechaInvalida(()))?;
        Self::new(anio, parte(numero / 10_000)?, parte(numero / 1_000_000)?)
    }
}

/// Lee un número de exactamente `largo` dígitos.
fn solo_digitos(texto: &str, largo: usize) -> Result<u32, FechaInvalida> {
    if texto.len() != largo || !texto.bytes().all(|b| b.is_ascii_digit()) {
        return Err(FechaInvalida(()));
    }
    texto.parse().map_err(|_| FechaInvalida(()))
}

impl FromStr for Fecha {
    type Err = FechaInvalida;

    fn from_str(texto: &str) -> Result<Self, Self::Err> {
        let partes: Vec<_> = texto.split('-').collect();
        let [anio, mes, dia] = partes[..] else {
            return Err(FechaInvalida(()));
        };
        if (anio.len(), mes.len(), dia.len()) != (4, 2, 2) {
            return Err(FechaInvalida(()));
        }
        Self::desde_compacta(&format!("{dia}{mes}{anio}"))
    }
}

impl fmt::Display for Fecha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.anio, self.mes, self.dia)
    }
}

/// Una hora del día, que se lee y escribe como `18:02:30`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hora([u8; 3]);

impl Hora {
    /// La hora, de 0 a 23.
    #[must_use]
    pub fn hora(self) -> u8 {
        self.0[0]
    }

    /// El minuto.
    #[must_use]
    pub fn minuto(self) -> u8 {
        self.0[1]
    }

    /// El segundo.
    #[must_use]
    pub fn segundo(self) -> u8 {
        self.0[2]
    }

    /// `hhmmss`, como en la cadena original.
    pub(crate) fn compacta(self) -> String {
        self.to_string().replace(':', "")
    }
}

impl FromStr for Hora {
    type Err = FechaInvalida;

    fn from_str(texto: &str) -> Result<Self, Self::Err> {
        let partes: Vec<_> = texto.split(':').collect();
        let [hora, minuto, segundo] = partes[..] else {
            return Err(FechaInvalida(()));
        };
        let leer = |texto: &str, maximo: u8| {
            let numero = u8::try_from(solo_digitos(texto, 2)?).ok();
            numero.filter(|n| *n <= maximo).ok_or(FechaInvalida(()))
        };
        Ok(Self([
            leer(hora, 23)?,
            leer(minuto, 59)?,
            leer(segundo, 59)?,
        ]))
    }
}

impl fmt::Display for Hora {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [hora, minuto, segundo] = self.0;
        write!(f, "{hora:02}:{minuto:02}:{segundo:02}")
    }
}

#[cfg(feature = "serde")]
mod serializa {
    use super::{Fecha, Hora};
    use serde::{Serialize, Serializer};

    impl Serialize for Fecha {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.collect_str(self)
        }
    }

    impl Serialize for Hora {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.collect_str(self)
        }
    }
}
