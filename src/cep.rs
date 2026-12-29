use crate::{CadenaIncongruente, Error, Fecha, Hora, Monto};
use roxmltree::{Document, Node};
use std::str::FromStr;

/// La clase de cuenta de una de las partes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum TipoCuenta {
    /// Una tarjeta de débito (3).
    Tarjeta,
    /// Un número de teléfono celular (10).
    Celular,
    /// Una CLABE (40).
    Clabe,
    /// Otra clave del catálogo del SPEI.
    Otra(u8),
}

impl From<u8> for TipoCuenta {
    fn from(clave: u8) -> Self {
        match clave {
            3 => Self::Tarjeta,
            10 => Self::Celular,
            40 => Self::Clabe,
            otra => Self::Otra(otra),
        }
    }
}

/// Quien envía o quien recibe el pago.
///
/// Los datos que Banxico marca como «NA» o «ND» se devuelven como `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Parte {
    banco: String,
    nombre: Option<String>,
    tipo_cuenta: Option<TipoCuenta>,
    cuenta: Option<String>,
    rfc: Option<String>,
}

impl Parte {
    fn leer(nodo: Node<'_, '_>, banco: &'static str) -> Result<Self, Error> {
        let tipo = atributo(nodo, "TipoCuenta")?;
        let tipo_cuenta = match presente(tipo) {
            None | Some("-1") => None,
            Some(clave) => {
                let clave: u8 = clave.parse().map_err(|_| invalido("TipoCuenta", clave))?;
                Some(clave.into())
            }
        };
        let opcional = |nombre| Ok(presente(atributo(nodo, nombre)?).map(str::to_owned));
        Ok(Self {
            banco: atributo(nodo, banco)?.to_owned(),
            nombre: opcional("Nombre")?,
            tipo_cuenta,
            cuenta: opcional("Cuenta")?,
            rfc: opcional("RFC")?,
        })
    }

    /// El nombre del banco o institución.
    #[must_use]
    pub fn banco(&self) -> &str {
        &self.banco
    }

    /// El nombre del titular.
    #[must_use]
    pub fn nombre(&self) -> Option<&str> {
        self.nombre.as_deref()
    }

    /// La clase de cuenta.
    #[must_use]
    pub fn tipo_cuenta(&self) -> Option<TipoCuenta> {
        self.tipo_cuenta
    }

    /// El número de cuenta, tarjeta o celular.
    #[must_use]
    pub fn cuenta(&self) -> Option<&str> {
        self.cuenta.as_deref()
    }

    /// El RFC. Algunos bancos ponen aquí la CURP.
    #[must_use]
    pub fn rfc(&self) -> Option<&str> {
        self.rfc.as_deref()
    }
}

/// Un Comprobante Electrónico de Pago.
///
/// Se obtiene del XML con [`str::parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Cep {
    clave_rastreo: String,
    monto: Monto,
    iva: Monto,
    concepto: String,
    tipo_pago: u8,
    fecha_operacion: Fecha,
    fecha_abono: Fecha,
    hora_abono: Hora,
    ordenante: Parte,
    beneficiario: Parte,
    clave_spei: String,
    numero_certificado: String,
    sello: String,
    cadena_original: String,
    #[cfg_attr(feature = "serde", serde(skip))]
    incongruencia: Option<CadenaIncongruente>,
}

impl Cep {
    /// La clave que identifica la transferencia.
    #[must_use]
    pub fn clave_rastreo(&self) -> &str {
        &self.clave_rastreo
    }

    /// La cantidad pagada.
    #[must_use]
    pub fn monto(&self) -> Monto {
        self.monto
    }

    /// El IVA que declaró quien envía. Casi siempre es cero.
    #[must_use]
    pub fn iva(&self) -> Monto {
        self.iva
    }

    /// El concepto del pago.
    #[must_use]
    pub fn concepto(&self) -> &str {
        &self.concepto
    }

    /// La clave del tipo de pago. El 1 es una transferencia de tercero a
    /// tercero.
    #[must_use]
    pub fn tipo_pago(&self) -> u8 {
        self.tipo_pago
    }

    /// El día de operación del SPEI, que empieza la tarde anterior.
    #[must_use]
    pub fn fecha_operacion(&self) -> Fecha {
        self.fecha_operacion
    }

    /// El día en que el dinero llegó a la cuenta.
    #[must_use]
    pub fn fecha_abono(&self) -> Fecha {
        self.fecha_abono
    }

    /// La hora en que el dinero llegó a la cuenta.
    #[must_use]
    pub fn hora_abono(&self) -> Hora {
        self.hora_abono
    }

    /// Quien envía.
    #[must_use]
    pub fn ordenante(&self) -> &Parte {
        &self.ordenante
    }

    /// Quien recibe.
    #[must_use]
    pub fn beneficiario(&self) -> &Parte {
        &self.beneficiario
    }

    /// La clave en el SPEI de la institución que recibe.
    #[must_use]
    pub fn clave_spei(&self) -> &str {
        &self.clave_spei
    }

    /// El número del certificado con el que se firmó el comprobante.
    #[must_use]
    pub fn numero_certificado(&self) -> &str {
        &self.numero_certificado
    }

    /// El sello digital, en base64.
    #[must_use]
    pub fn sello(&self) -> &str {
        &self.sello
    }

    /// Los datos sobre los que se calculó el sello.
    #[must_use]
    pub fn cadena_original(&self) -> &str {
        &self.cadena_original
    }

    /// Revisa que los datos coincidan con la cadena original.
    ///
    /// Detecta que alguien cambió, por ejemplo, la cantidad sin cambiar la
    /// cadena. No prueba que el documento sea auténtico: quien lo falsifique con
    /// cuidado cambiará ambas.
    ///
    /// # Errors
    ///
    /// Devuelve el primer dato que no coincide.
    pub fn verificar_cadena(&self) -> Result<(), CadenaIncongruente> {
        self.incongruencia.clone().map_or(Ok(()), Err)
    }
}

impl FromStr for Cep {
    type Err = Error;

    fn from_str(xml: &str) -> Result<Self, Self::Err> {
        let xml = xml.trim_start_matches('\u{feff}').trim_start();
        let documento = Document::parse(xml).map_err(|e| Error::Xml(e.to_string()))?;
        let raiz = documento.root_element();
        let parte = |nombre| raiz.children().find(|n| n.has_tag_name(nombre));
        let (Some(ordenante), Some(beneficiario)) = (parte("Ordenante"), parte("Beneficiario"))
        else {
            return Err(Error::NoEsCep);
        };
        if !raiz.has_tag_name("SPEI_Tercero") {
            return Err(Error::NoEsCep);
        }

        let cadena = atributo(raiz, "cadenaCDA")?;
        let mut campos = cadena.strip_prefix("||").unwrap_or(cadena).split('|');
        let mut campo = || campos.next().unwrap_or_default();
        let (tipo_pago, _operacion, fecha_abono) = (campo(), campo(), campo());

        Ok(Self {
            clave_rastreo: atributo(raiz, "claveRastreo")?.to_owned(),
            monto: leer(beneficiario, "MontoPago")?,
            iva: leer(beneficiario, "IVA")?,
            concepto: atributo(beneficiario, "Concepto")?.to_owned(),
            tipo_pago: tipo_pago
                .parse()
                .map_err(|_| invalido("cadenaCDA", cadena))?,
            fecha_operacion: leer(raiz, "FechaOperacion")?,
            fecha_abono: Fecha::desde_compacta(fecha_abono)
                .map_err(|_| invalido("cadenaCDA", cadena))?,
            hora_abono: leer(raiz, "Hora")?,
            ordenante: Parte::leer(ordenante, "BancoEmisor")?,
            beneficiario: Parte::leer(beneficiario, "BancoReceptor")?,
            clave_spei: atributo(raiz, "ClaveSPEI")?.to_owned(),
            numero_certificado: atributo(raiz, "numeroCertificado")?.to_owned(),
            sello: atributo(raiz, "sello")?.to_owned(),
            cadena_original: cadena.to_owned(),
            incongruencia: comparar_cadena(raiz, ordenante, beneficiario)?,
        })
    }
}

/// Recorre la cadena original y busca el primer dato que no coincide.
///
/// Los datos se buscan uno tras otro, en lugar de separarla por `|`, porque un
/// nombre o un concepto también puede contener ese carácter.
fn comparar_cadena(
    raiz: Node<'_, '_>,
    ordenante: Node<'_, '_>,
    beneficiario: Node<'_, '_>,
) -> Result<Option<CadenaIncongruente>, Error> {
    let cadena = atributo(raiz, "cadenaCDA")?;
    let incongruente = |campo| Ok(Some(CadenaIncongruente { campo }));
    let Some(resto) = cadena.strip_prefix("||") else {
        return incongruente("cadenaCDA");
    };

    // El tipo de pago y la fecha de abono solo existen en la cadena.
    let Some((_tipo, resto)) = resto.split_once('|') else {
        return incongruente("cadenaCDA");
    };
    let operacion = leer::<Fecha>(raiz, "FechaOperacion")?.compacta();
    let Some(resto) = quitar(resto, &operacion) else {
        return incongruente("FechaOperacion");
    };
    let Some((_abono, resto)) = resto.split_once('|') else {
        return incongruente("cadenaCDA");
    };
    let Some(mut resto) = quitar(resto, &leer::<Hora>(raiz, "Hora")?.compacta()) else {
        return incongruente("Hora");
    };

    let datos = [
        (raiz, "ClaveSPEI"),
        (ordenante, "BancoEmisor"),
        (ordenante, "Nombre"),
        (ordenante, "TipoCuenta"),
        (ordenante, "Cuenta"),
        (ordenante, "RFC"),
        (beneficiario, "BancoReceptor"),
        (beneficiario, "Nombre"),
        (beneficiario, "TipoCuenta"),
        (beneficiario, "Cuenta"),
        (beneficiario, "RFC"),
        (beneficiario, "Concepto"),
        (beneficiario, "IVA"),
        (beneficiario, "MontoPago"),
    ];
    for (nodo, nombre) in datos {
        let valor = match (nombre, atributo(nodo, nombre)?) {
            ("TipoCuenta", "-1") => "NA",
            ("TipoCuenta", valor) => {
                // La cadena escribe `06` donde el atributo dice `6`.
                resto = resto.trim_start_matches('0');
                valor.trim_start_matches('0')
            }
            (_, valor) => valor,
        };
        match quitar(resto, valor) {
            Some(siguiente) => resto = siguiente,
            None => return incongruente(nombre),
        }
    }

    let Some(resto) = resto.strip_suffix(atributo(raiz, "sello")?) else {
        return incongruente("sello");
    };
    let certificado = format!("|{}||", atributo(raiz, "numeroCertificado")?);
    if resto.ends_with(&certificado) {
        Ok(None)
    } else {
        incongruente("numeroCertificado")
    }
}

/// Quita un dato y el separador que lo sigue.
fn quitar<'a>(resto: &'a str, dato: &str) -> Option<&'a str> {
    resto.strip_prefix(dato)?.strip_prefix('|')
}

fn presente(valor: &str) -> Option<&str> {
    (!matches!(valor.trim(), "" | "NA" | "ND")).then_some(valor)
}

fn atributo<'a>(nodo: Node<'a, '_>, nombre: &'static str) -> Result<&'a str, Error> {
    nodo.attribute(nombre).ok_or(Error::Falta(nombre))
}

fn leer<T: FromStr>(nodo: Node<'_, '_>, nombre: &'static str) -> Result<T, Error> {
    let valor = atributo(nodo, nombre)?;
    valor.parse().map_err(|_| invalido(nombre, valor))
}

fn invalido(atributo: &'static str, valor: &str) -> Error {
    Error::Invalido {
        atributo,
        valor: valor.to_owned(),
    }
}
