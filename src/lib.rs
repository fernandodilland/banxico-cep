//! Lee el XML del Comprobante Electrónico de Pago (CEP) del SPEI y lo concilia
//! con el pago que se esperaba.
//!
//! Banxico publica un CEP por cada transferencia SPEI abonada. Quien vende o
//! cobra por transferencia lo usa para confirmar que el dinero llegó, a la
//! cuenta correcta y por la cantidad correcta. Esta biblioteca hace esa
//! comparación con el XML que entrega el portal:
//!
//! ```
//! use banxico_cep::{Cep, Diferencia, Monto, PagoEsperado};
//!
//! # let xml = include_str!("../tests/datos/cep.xml");
//! let cep: Cep = xml.parse()?;
//! assert_eq!(cep.monto(), Monto::desde_centavos(341_490));
//! assert_eq!(cep.beneficiario().nombre(), Some("María Ejemplo Pérez"));
//!
//! let esperado = PagoEsperado::new(Monto::desde_centavos(341_490))
//!     .clave_rastreo("EJEMPLO20261214001")
//!     .cuenta_beneficiario("012180000000000044");
//! assert!(cep.conciliar(&esperado).is_empty());
//!
//! // Si algo no coincide, dice qué.
//! let otro = PagoEsperado::new(Monto::desde_centavos(500_000));
//! assert_eq!(cep.conciliar(&otro), [Diferencia::Monto]);
//! # Ok::<(), banxico_cep::Error>(())
//! ```
//!
//! # Lo que no hace
//!
//! - **No consulta el portal.** El [portal de Banxico][portal] pide un código de
//!   seguridad y limita las consultas; esta biblioteca no lo evade. El XML se
//!   descarga a mano o llega por otro medio.
//! - **No verifica el sello digital.** [`Cep::verificar_cadena`] revisa que los
//!   datos coincidan con la cadena original del propio documento, lo que delata
//!   una edición descuidada, pero no prueba que el CEP sea auténtico. Confía
//!   solo en un XML que hayas descargado tú mismo del portal, nunca en uno que
//!   te mande quien dice haber pagado.
//!
//! # Opciones
//!
//! - `serde`: `Serialize` para los tipos públicos. El dinero se escribe en
//!   centavos y las fechas como `2026-12-31`.
//!
//! [portal]: https://www.banxico.org.mx/cep/
#![cfg_attr(docsrs, feature(doc_cfg))]

mod cep;
mod clabe;
mod conciliacion;
mod error;
mod fecha;
mod monto;

pub use cep::{Cep, Parte, TipoCuenta};
pub use clabe::es_clabe_valida;
pub use conciliacion::{Diferencia, PagoEsperado};
pub use error::{CadenaIncongruente, Error, FechaInvalida, MontoInvalido};
pub use fecha::{Fecha, Hora};
pub use monto::Monto;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
