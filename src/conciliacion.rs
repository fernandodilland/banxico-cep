use crate::{Cep, Fecha, Monto};
use std::fmt;

/// El pago que se esperaba recibir.
///
/// Solo se compara lo que se indique, además de la cantidad.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "hay que pasarlo a `Cep::conciliar`"]
pub struct PagoEsperado {
    monto: Monto,
    clave_rastreo: Option<String>,
    cuenta_beneficiario: Option<String>,
    cuenta_ordenante: Option<String>,
    fecha_operacion: Option<Fecha>,
}

impl PagoEsperado {
    /// Un pago por una cantidad exacta.
    pub fn new(monto: Monto) -> Self {
        Self {
            monto,
            clave_rastreo: None,
            cuenta_beneficiario: None,
            cuenta_ordenante: None,
            fecha_operacion: None,
        }
    }

    /// La clave que identifica la transferencia. Se distingue entre mayúsculas
    /// y minúsculas, igual que en el SPEI.
    pub fn clave_rastreo(mut self, clave: impl Into<String>) -> Self {
        self.clave_rastreo = Some(clave.into());
        self
    }

    /// La cuenta que recibe. Conviene indicarla siempre: sin ella, un pago por
    /// la misma cantidad a otra persona también coincide.
    pub fn cuenta_beneficiario(mut self, cuenta: impl Into<String>) -> Self {
        self.cuenta_beneficiario = Some(cuenta.into());
        self
    }

    /// La cuenta que envía.
    pub fn cuenta_ordenante(mut self, cuenta: impl Into<String>) -> Self {
        self.cuenta_ordenante = Some(cuenta.into());
        self
    }

    /// El día de operación del SPEI, que puede ser posterior al del abono si la
    /// transferencia se hizo de noche o en un día inhábil.
    pub fn fecha_operacion(mut self, fecha: Fecha) -> Self {
        self.fecha_operacion = Some(fecha);
        self
    }
}

/// Un dato del CEP que no es el que se esperaba.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum Diferencia {
    /// La cantidad.
    Monto,
    /// La clave de rastreo.
    ClaveRastreo,
    /// La cuenta que recibe.
    CuentaBeneficiario,
    /// La cuenta que envía.
    CuentaOrdenante,
    /// El día de operación.
    FechaOperacion,
}

impl fmt::Display for Diferencia {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Monto => "la cantidad es distinta",
            Self::ClaveRastreo => "la clave de rastreo es distinta",
            Self::CuentaBeneficiario => "la cuenta que recibe es distinta",
            Self::CuentaOrdenante => "la cuenta que envía es distinta",
            Self::FechaOperacion => "la fecha de operación es distinta",
        })
    }
}

impl Cep {
    /// Compara el CEP con el pago que se esperaba y devuelve lo que no coincide.
    /// Si no devuelve nada, el pago es el esperado.
    ///
    /// Un dato que el CEP no incluye cuenta como diferencia. Para evitar que un
    /// mismo pago se use dos veces, guarda las claves de rastreo ya aceptadas.
    #[must_use = "una lista vacía significa que el pago coincide"]
    pub fn conciliar(&self, esperado: &PagoEsperado) -> Vec<Diferencia> {
        let distinto = |esperado: &Option<String>, real: Option<&str>| {
            esperado.as_deref().is_some_and(|e| real != Some(e))
        };
        let clave = Some(self.clave_rastreo());
        let beneficiario = self.beneficiario().cuenta();
        let ordenante = self.ordenante().cuenta();
        let fecha = esperado
            .fecha_operacion
            .is_some_and(|f| f != self.fecha_operacion());
        [
            (esperado.monto != self.monto(), Diferencia::Monto),
            (
                distinto(&esperado.clave_rastreo, clave),
                Diferencia::ClaveRastreo,
            ),
            (
                distinto(&esperado.cuenta_beneficiario, beneficiario),
                Diferencia::CuentaBeneficiario,
            ),
            (
                distinto(&esperado.cuenta_ordenante, ordenante),
                Diferencia::CuentaOrdenante,
            ),
            (fecha, Diferencia::FechaOperacion),
        ]
        .into_iter()
        .filter_map(|(distinto, diferencia)| distinto.then_some(diferencia))
        .collect()
    }
}
