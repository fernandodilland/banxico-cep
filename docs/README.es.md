# banxico-cep

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![crates.io downloads](https://img.shields.io/crates/d/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![docs.rs](https://img.shields.io/docsrs/banxico-cep?style=social&logo=docsdotrs)](https://docs.rs/banxico-cep)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/banxico-cep/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/banxico-cep/actions/workflows/ci.yml)

Lee el XML de un CEP, el comprobante oficial de una transferencia bancaria SPEI
en México, y concílialo con el pago que esperabas.

La API y su documentación están en español, igual que los términos del propio
comprobante.

## Uso

Descarga el comprobante del [portal de Banxico](https://www.banxico.org.mx/cep/)
como XML, y después:

```sh
cargo add banxico-cep
```

```rust,no_run
use banxico_cep::{Cep, Monto, PagoEsperado};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cep: Cep = std::fs::read_to_string("cep.xml")?.parse()?;

    let expected = PagoEsperado::new(Monto::desde_centavos(341_490))
        .clave_rastreo("EJEMPLO20261214001")
        .cuenta_beneficiario("012180000000000044");

    let differences = cep.conciliar(&expected);
    if differences.is_empty() {
        println!("{} paid from {}", cep.monto(), cep.ordenante().banco());
    }
    for difference in differences {
        println!("Does not match: {difference}");
    }
    Ok(())
}
```

## Qué ofrece

- **Todos los campos del comprobante** con su propio tipo: cantidades en centavos,
  fechas validadas y `None` donde Banxico escribe "NA".
- **Conciliación** que dice exactamente qué no coincide.
- **Una revisión de la cadena original**, que delata un XML editado con descuido.
- **Validación de CLABE**, incluido el dígito verificador.
- **Una sola dependencia**, el lector de XML, que no expande entidades.

## Antes de usarlo

- **No consulta el portal.** El portal pide un código de seguridad y limita el
  número de consultas. Esta biblioteca no lo evade.
- **No verifica el sello digital.** Confía solo en un XML que hayas descargado tú
  mismo del portal, nunca en uno que te mande quien dice haber pagado.
- **Un pago puede presentarse dos veces.** Guarda las claves de rastreo que ya
  aceptaste.

## Opciones

| Opción | Agrega |
|---|---|
| `serde` | `Serialize` para los tipos públicos |

## Versión mínima de Rust

Rust 1.88.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero
lee [CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/banxico-cep/discussions) para las preguntas.

## Licencia

[banxico-cep](https://github.com/fernandodilland/banxico-cep) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Este proyecto no tiene relación con el Banco de México.
