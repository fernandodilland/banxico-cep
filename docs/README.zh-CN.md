# banxico-cep

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![crates.io downloads](https://img.shields.io/crates/d/banxico-cep?style=social&logo=rust)](https://crates.io/crates/banxico-cep)
[![docs.rs](https://img.shields.io/docsrs/banxico-cep?style=social&logo=docsdotrs)](https://docs.rs/banxico-cep)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/banxico-cep/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/banxico-cep/actions/workflows/ci.yml)

读取 CEP（墨西哥 SPEI 银行转账的官方回单）的 XML，并将它与你预期的付款进行对账。

和回单本身的术语一样，API 及其文档使用西班牙语。

## 用法

从 [Banxico 的门户网站](https://www.banxico.org.mx/cep/)以 XML 格式下载回单，然后：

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

## 它提供什么

- **回单的每个字段**都有自己的类型：以分为单位的金额、经过校验的日期，以及在 Banxico 写 "NA" 的地方返回 `None`。
- **对账**，准确指出哪里不匹配。
- **原始字符串校验**，能发现被粗心改动过的 XML。
- **CLABE 校验**，包括校验位。
- **只有一个依赖**，即 XML 解析器，它不会展开实体。

## 使用之前

- **它不会查询门户网站**。门户网站要求输入安全码，并限制查询次数。本 crate 不会绕过这些限制。
- **它不验证数字印章**。只信任你自己从门户网站下载的 XML，绝不要信任声称已付款的人发来的 XML。
- **同一笔付款可能被出示两次**。请保存你已经接受过的追踪码。

## Features

| Feature | 添加的内容 |
|---|---|
| `serde` | 为公开类型实现 `Serialize` |

## 最低支持的 Rust 版本

Rust 1.88。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/banxico-cep/discussions) 提问。

## 许可证

[banxico-cep](https://github.com/fernandodilland/banxico-cep) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。

本项目与 Banco de México 没有任何关联。
