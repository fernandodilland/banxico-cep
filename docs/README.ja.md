# banxico-cep

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![crates.io downloads](https://img.shields.io/crates/d/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![docs.rs](https://img.shields.io/docsrs/banxico-cep?style=social&logo=docsdotrs)](https://docs.rs/banxico-cep)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/banxico-cep/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/banxico-cep/actions/workflows/ci.yml)

メキシコの SPEI 銀行送金の公式な受領証である CEP の XML を読み込み、想定していた支払いと照合します。

受領証自体の用語に合わせて、API とそのドキュメントはスペイン語です。

## 使い方

[Banxico のポータル](https://www.banxico.org.mx/cep/)から受領証を XML 形式でダウンロードしてから、次のようにします。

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

## 提供する機能

- **受領証のすべてのフィールド**を、それぞれ専用の型で扱えます。金額はセント単位、日付は検証済みで、Banxico が "NA" と記載する箇所は `None` になります。
- **照合**では、一致しない項目を正確に示します。
- **原文文字列 (cadena original) の検査**により、不注意に編集された XML を検出できます。
- **CLABE の検証**を行います。チェックディジットも対象です。
- **依存クレートは 1 つだけ**です。XML パーサーで、エンティティは展開しません。

## 使う前に

- **ポータルへの問い合わせは行いません。** ポータルはセキュリティコードの入力を求め、問い合わせ回数を制限しています。このクレートはその制限を回避しません。
- **電子印鑑 (sello digital) は検証しません。** 信頼するのは自分でポータルからダウンロードした XML だけにしてください。支払ったと主張する相手から送られたものは信頼しないでください。
- **同じ支払いが 2 回提示される可能性があります。** 受け付け済みの追跡コードは保存しておいてください。

## フィーチャー

| フィーチャー | 追加されるもの |
|---|---|
| `serde` | 公開型の `Serialize` |

## サポートする最小の Rust バージョン

Rust 1.88 です。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/banxico-cep/discussions) をご利用ください。

## ライセンス

[banxico-cep](https://github.com/fernandodilland/banxico-cep) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

このプロジェクトは Banco de México とは提携していません。
