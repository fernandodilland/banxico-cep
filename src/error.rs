use std::fmt;

/// Por qué no se pudo leer un CEP.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// El texto no es XML bien formado. El portal responde con una página web
    /// cuando no encuentra el pago o se excede el límite de consultas.
    Xml(String),
    /// Es XML, pero no un CEP de transferencia a terceros.
    NoEsCep,
    /// Falta un atributo.
    Falta(&'static str),
    /// Un atributo tiene un valor que no se entiende.
    Invalido {
        /// El nombre del atributo.
        atributo: &'static str,
        /// Su contenido.
        valor: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Xml(motivo) => write!(f, "no es un XML válido: {motivo}"),
            Self::NoEsCep => f.write_str("el XML no es un CEP"),
            Self::Falta(atributo) => write!(f, "al CEP le falta el atributo {atributo}"),
            Self::Invalido { atributo, valor } => {
                write!(f, "el atributo {atributo} del CEP no es válido: {valor:?}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Un dato del CEP no coincide con su cadena original.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CadenaIncongruente {
    pub(crate) campo: &'static str,
}

impl CadenaIncongruente {
    /// El primer dato que no coincide.
    #[must_use]
    pub fn campo(&self) -> &str {
        self.campo
    }
}

impl fmt::Display for CadenaIncongruente {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} no coincide con la cadena original", self.campo)
    }
}

impl std::error::Error for CadenaIncongruente {}

/// El texto no es una cantidad en pesos con dos decimales como máximo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MontoInvalido(pub(crate) ());

impl fmt::Display for MontoInvalido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("la cantidad debe ser un número con dos decimales como máximo")
    }
}

impl std::error::Error for MontoInvalido {}

/// La fecha o la hora no existe o está escrita de otra forma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FechaInvalida(pub(crate) ());

impl fmt::Display for FechaInvalida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("la fecha o la hora no es válida")
    }
}

impl std::error::Error for FechaInvalida {}
