# banxico-cep

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![crates.io downloads](https://img.shields.io/crates/d/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![docs.rs](https://img.shields.io/docsrs/banxico-cep?style=social&logo=docsdotrs)](https://docs.rs/banxico-cep)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/banxico-cep/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/banxico-cep/actions/workflows/ci.yml)

Leia o XML de um CEP, o comprovante oficial de uma transferência bancária SPEI
do México, e faça a conciliação com o pagamento que você esperava.

A API e sua documentação estão em espanhol, assim como os termos do próprio
comprovante.

## Uso

Baixe o comprovante no [portal do Banxico](https://www.banxico.org.mx/cep/) como
XML e depois:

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

## O que ele oferece

- **Todos os campos do comprovante**, cada um com seu próprio tipo: valores em
  centavos, datas validadas e `None` onde o Banxico escreve "NA".
- **Conciliação** que diz exatamente o que não confere.
- **Uma verificação da cadeia original**, que revela um XML editado sem cuidado.
- **Validação de CLABE**, incluindo o dígito verificador.
- **Uma única dependência**, o parser de XML, que não expande entidades.

## Antes de usar

- **Ele não consulta o portal.** O portal pede um código de segurança e limita o
  número de consultas. Este crate não contorna isso.
- **Ele não verifica o selo digital.** Confie apenas em um XML que você mesmo
  baixou do portal, nunca em um enviado por quem afirma ter pago.
- **Um pagamento pode ser apresentado duas vezes.** Guarde as chaves de
  rastreamento que você já aceitou.

## Features

| Feature | O que adiciona |
|---|---|
| `serde` | `Serialize` para os tipos públicos |

## Versão mínima de Rust suportada

Rust 1.88.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/banxico-cep/discussions) para
perguntas.

## Licença

O [banxico-cep](https://github.com/fernandodilland/banxico-cep) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Este projeto não é afiliado ao Banco de México.
