# banxico-cep

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![crates.io downloads](https://img.shields.io/crates/d/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![docs.rs](https://img.shields.io/docsrs/banxico-cep?style=social&logo=docsdotrs)](https://docs.rs/banxico-cep)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/banxico-cep/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/banxico-cep/actions/workflows/ci.yml)

Lisez le XML d'un CEP, le reçu officiel d'un virement bancaire SPEI mexicain, et
rapprochez-le du paiement que vous attendiez.

L'API et sa documentation sont en espagnol, comme les termes du reçu lui-même.

## Utilisation

Téléchargez le reçu au format XML depuis le
[portail de Banxico](https://www.banxico.org.mx/cep/), puis :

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

## Ce qu'il propose

- **Chaque champ du reçu** avec son propre type : des montants en centimes, des
  dates validées, et `None` là où Banxico écrit « NA ».
- **Un rapprochement** qui indique exactement ce qui ne correspond pas.
- **Une vérification de la chaîne originale**, qui révèle un XML modifié sans
  précaution.
- **La validation de la CLABE**, chiffre de contrôle compris.
- **Une seule dépendance**, l'analyseur XML, qui ne développe pas les entités.

## Avant de l'utiliser

- **Il n'interroge pas le portail.** Le portail demande un code de sécurité et
  limite le nombre de requêtes. Cette crate ne contourne pas cela.
- **Il ne vérifie pas le sceau numérique.** Ne faites confiance qu'à un XML que
  vous avez téléchargé vous-même depuis le portail, jamais à un XML envoyé par
  la personne qui affirme avoir payé.
- **Un paiement peut être présenté deux fois.** Conservez les clés de suivi que
  vous avez déjà acceptées.

## Fonctionnalités

| Fonctionnalité | Ajoute |
|---|---|
| `serde` | `Serialize` pour les types publics |

## Version minimale de Rust prise en charge

Rust 1.88.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/banxico-cep/discussions) pour
vos questions.

## Licence

[banxico-cep](https://github.com/fernandodilland/banxico-cep) est distribué sous
la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Ce projet n'est pas affilié à Banco de México.
