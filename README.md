# banxico-cep

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![crates.io downloads](https://img.shields.io/crates/d/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![docs.rs](https://img.shields.io/docsrs/banxico-cep?style=social&logo=docsdotrs)](https://docs.rs/banxico-cep)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/banxico-cep/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/banxico-cep/actions/workflows/ci.yml)

Read the XML of a CEP, the official receipt of a Mexican SPEI bank transfer, and
reconcile it with the payment you expected.

The API and its documentation are in Spanish, like the terms of the receipt
itself.

## Usage

Download the receipt from [Banxico's portal](https://www.banxico.org.mx/cep/) as
XML, and then:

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

## What it offers

- **Every field of the receipt** with its own type: amounts in cents, validated
  dates, and `None` where Banxico writes "NA".
- **Reconciliation** that says exactly what does not match.
- **A check of the original chain**, which reveals an XML edited carelessly.
- **CLABE validation**, including the check digit.
- **A single dependency**, the XML parser, which does not expand entities.

## Before you use it

- **It does not query the portal.** The portal asks for a security code and limits
  the number of queries. This crate does not get around that.
- **It does not verify the digital seal.** Trust only an XML that you downloaded
  from the portal yourself, never one sent by whoever claims to have paid.
- **A payment can be presented twice.** Keep the tracking codes you have already
  accepted.

## Features

| Feature | Adds |
|---|---|
| `serde` | `Serialize` for the public types |

## Minimum supported Rust version

Rust 1.88.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/banxico-cep/discussions) for questions.

## License

[banxico-cep](https://github.com/fernandodilland/banxico-cep) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

This project is not affiliated with Banco de México.
