# banxico-cep

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![crates.io downloads](https://img.shields.io/crates/d/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![docs.rs](https://img.shields.io/docsrs/banxico-cep?style=social&logo=docsdotrs)](https://docs.rs/banxico-cep)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/banxico-cep/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/banxico-cep/actions/workflows/ci.yml)

Lies das XML eines CEP, des offiziellen Belegs einer mexikanischen
SPEI-Banküberweisung, und gleiche es mit der Zahlung ab, die du erwartet hast.

Die API und ihre Dokumentation sind auf Spanisch, wie die Begriffe des Belegs
selbst.

## Verwendung

Lade den Beleg vom [Portal von Banxico](https://www.banxico.org.mx/cep/) als XML
herunter, und dann:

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

## Was es bietet

- **Jedes Feld des Belegs** mit eigenem Typ: Beträge in Centavos, validierte
  Datumsangaben und `None`, wo Banxico „NA“ schreibt.
- **Abgleich**, der genau sagt, was nicht übereinstimmt.
- **Eine Prüfung der Originalzeichenkette**, die ein unbedacht bearbeitetes XML
  aufdeckt.
- **CLABE-Validierung**, einschließlich der Prüfziffer.
- **Eine einzige Abhängigkeit**, den XML-Parser, der keine Entities expandiert.

## Bevor du es verwendest

- **Es fragt das Portal nicht ab.** Das Portal verlangt einen Sicherheitscode und
  begrenzt die Zahl der Abfragen. Dieses Crate umgeht das nicht.
- **Es prüft das digitale Siegel nicht.** Vertraue nur einem XML, das du selbst
  vom Portal heruntergeladen hast, niemals einem, das dir jemand schickt, der
  behauptet, bezahlt zu haben.
- **Eine Zahlung kann zweimal vorgelegt werden.** Bewahre die Tracking-Codes auf,
  die du bereits akzeptiert hast.

## Features

| Feature | Ergänzt |
|---|---|
| `serde` | `Serialize` für die öffentlichen Typen |

## Minimal unterstützte Rust-Version

Rust 1.88.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/banxico-cep/discussions) für
Fragen.

## Lizenz

[banxico-cep](https://github.com/fernandodilland/banxico-cep) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Dieses Projekt steht in keiner Verbindung zum Banco de México.
