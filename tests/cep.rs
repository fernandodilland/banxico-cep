//! Lectura y conciliación con un CEP inventado, igual en forma a los de Banxico.
use banxico_cep::{
    Cep, Diferencia, Error, Fecha, Hora, Monto, PagoEsperado, TipoCuenta, es_clabe_valida,
};
use proptest::prelude::*;

const XML: &str = include_str!("datos/cep.xml");

fn cep() -> Cep {
    XML.parse().unwrap()
}

#[test]
fn lee_todos_los_datos() {
    let cep = cep();
    assert_eq!(cep.clave_rastreo(), "EJEMPLO20261214001");
    assert_eq!(cep.monto().centavos(), 341_490);
    assert_eq!(cep.iva(), Monto::default());
    assert_eq!(cep.concepto(), "FACTURA 1042");
    assert_eq!(cep.tipo_pago(), 1);
    assert_eq!(cep.fecha_operacion().to_string(), "2026-12-15");
    assert_eq!(cep.fecha_abono().to_string(), "2026-12-14");
    assert_eq!(cep.hora_abono().to_string(), "18:02:30");
    assert_eq!(cep.clave_spei(), "90646");
    assert_eq!(cep.numero_certificado(), "00001000000500000001");
    assert!(cep.cadena_original().ends_with(cep.sello()));

    let ordenante = cep.ordenante();
    assert_eq!(ordenante.banco(), "BANCO UNO");
    assert_eq!(ordenante.nombre(), Some("Comercial Ejemplo & Asociados"));
    assert_eq!(ordenante.tipo_cuenta(), Some(TipoCuenta::Clabe));
    assert_eq!(ordenante.rfc(), Some("CEJ010101AB1"));
    assert!(es_clabe_valida(ordenante.cuenta().unwrap()));
}

#[test]
fn los_datos_no_disponibles_quedan_vacios() {
    let xml = XML
        .replace(
            "Nombre=\"Comercial Ejemplo &amp; Asociados\" TipoCuenta=\"40\"",
            "Nombre=\"NA\" TipoCuenta=\"-1\"",
        )
        .replace("RFC=\"CEJ010101AB1\"", "RFC=\"ND\"");
    let cep: Cep = xml.parse().unwrap();
    assert_eq!(cep.ordenante().nombre(), None);
    assert_eq!(cep.ordenante().tipo_cuenta(), None);
    assert_eq!(cep.ordenante().rfc(), None);
}

#[test]
fn concilia_solo_lo_que_se_indica() {
    let cep = cep();
    let monto = cep.monto();
    let cuenta = |parte: &banxico_cep::Parte| parte.cuenta().unwrap().to_owned();
    let completo = PagoEsperado::new(monto)
        .clave_rastreo(cep.clave_rastreo())
        .cuenta_beneficiario(cuenta(cep.beneficiario()))
        .cuenta_ordenante(cuenta(cep.ordenante()))
        .fecha_operacion(cep.fecha_operacion());
    assert_eq!(cep.conciliar(&completo), []);
    assert_eq!(cep.conciliar(&PagoEsperado::new(monto)), []);

    let distinto = PagoEsperado::new(Monto::desde_centavos(1))
        .clave_rastreo("ejemplo20261214001")
        .cuenta_beneficiario("1")
        .cuenta_ordenante("2")
        .fecha_operacion(cep.fecha_abono());
    assert_eq!(
        cep.conciliar(&distinto),
        [
            Diferencia::Monto,
            Diferencia::ClaveRastreo,
            Diferencia::CuentaBeneficiario,
            Diferencia::CuentaOrdenante,
            Diferencia::FechaOperacion,
        ]
    );
}

#[test]
fn una_cuenta_que_falta_no_coincide() {
    let cep: Cep = XML
        .replace("Cuenta=\"012180000000000044\"", "Cuenta=\"NA\"")
        .parse()
        .unwrap();
    let esperado = PagoEsperado::new(cep.monto()).cuenta_beneficiario("NA");
    assert_eq!(cep.conciliar(&esperado), [Diferencia::CuentaBeneficiario]);
}

#[test]
fn delata_los_datos_que_no_coinciden_con_la_cadena() {
    assert_eq!(cep().verificar_cadena(), Ok(()));
    for (campo, antes, despues) in [
        ("MontoPago", "MontoPago=\"3414.9\"", "MontoPago=\"93414.9\""),
        (
            "Cuenta",
            " Cuenta=\"012180000000000044\"",
            " Cuenta=\"012180000000000053\"",
        ),
        (
            "Concepto",
            "Concepto=\"FACTURA 1042\"",
            "Concepto=\"FACTURA 1043\"",
        ),
        ("Hora", "Hora=\"18:02:30\"", "Hora=\"18:02:31\""),
        (
            "FechaOperacion",
            "FechaOperacion=\"2026-12-15\"",
            "FechaOperacion=\"2026-12-16\"",
        ),
        ("sello", " sello=\"", " sello=\"A"),
        (
            "numeroCertificado",
            "numeroCertificado=\"0",
            "numeroCertificado=\"1",
        ),
    ] {
        assert!(XML.contains(antes), "{campo}");
        let cep: Cep = XML.replace(antes, despues).parse().unwrap();
        assert_eq!(cep.verificar_cadena().unwrap_err().campo(), campo);
    }
}

#[test]
fn un_separador_dentro_del_concepto_no_confunde() {
    let cep: Cep = XML.replace("FACTURA 1042", "FACTURA|1042").parse().unwrap();
    assert_eq!(cep.concepto(), "FACTURA|1042");
    assert_eq!(cep.verificar_cadena(), Ok(()));
}

#[test]
fn explica_por_que_no_se_puede_leer() {
    assert!(matches!(
        "<!DOCTYPE html><p>Error<br>".parse::<Cep>(),
        Err(Error::Xml(_))
    ));
    assert_eq!("<html/>".parse::<Cep>(), Err(Error::NoEsCep));
    let sin_clave = XML.replace("claveRastreo", "otra").parse::<Cep>();
    assert_eq!(sin_clave, Err(Error::Falta("claveRastreo")));
    let error = XML
        .replace("MontoPago=\"3414.9\"", "MontoPago=\"mil\"")
        .parse::<Cep>()
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "el atributo MontoPago del CEP no es válido: \"mil\""
    );
}

#[test]
fn no_expande_entidades() {
    let xml = format!(
        "<!DOCTYPE a [<!ENTITY x \"y\">]>{}",
        XML.split_once("?>").unwrap().1
    );
    assert!(matches!(xml.parse::<Cep>(), Err(Error::Xml(_))));
}

#[test]
fn acepta_la_marca_de_orden_de_bytes() {
    assert!(format!("\u{feff}{XML}").parse::<Cep>().is_ok());
}

#[test]
fn las_fechas_y_horas_deben_existir() {
    assert!(Fecha::new(2028, 2, 29).is_ok());
    for mala in [
        "2026-02-29",
        "2026-13-01",
        "2026-00-10",
        "2026-1-1",
        "15-12-2026",
        "",
    ] {
        assert!(mala.parse::<Fecha>().is_err(), "{mala}");
    }
    for mala in ["24:00:00", "10:60:00", "1:00:00", "10:00"] {
        assert!(mala.parse::<Hora>().is_err(), "{mala}");
    }
}

#[test]
fn las_cantidades_ambiguas_se_rechazan() {
    for mala in [
        "",
        ".5",
        "5.",
        "1,000.00",
        "-1",
        "+1",
        "1.234",
        "1e3",
        " 1",
        "99999999999999999999",
    ] {
        assert!(mala.parse::<Monto>().is_err(), "{mala}");
    }
    assert_eq!("7".parse(), Ok(Monto::desde_centavos(700)));
}

#[cfg(feature = "serde")]
#[test]
fn se_puede_serializar() {
    let json = serde_json::to_value(cep()).unwrap();
    assert_eq!(json["monto"], 341_490);
    assert_eq!(json["fecha_abono"], "2026-12-14");
    assert_eq!(json["ordenante"]["tipo_cuenta"], "clabe");
}

proptest! {
    #[test]
    fn el_monto_se_lee_como_se_escribe(centavos: u64) {
        let monto = Monto::desde_centavos(centavos);
        prop_assert_eq!(monto.to_string().parse(), Ok(monto));
    }

    #[test]
    fn cambiar_un_digito_invalida_la_clabe(posicion in 0_usize..18, cambio in 1_u8..10) {
        let mut clabe = b"012180000000000044".to_vec();
        clabe[posicion] = b'0' + (clabe[posicion] - b'0' + cambio) % 10;
        prop_assert!(!es_clabe_valida(std::str::from_utf8(&clabe).unwrap()));
    }

    #[test]
    fn ninguna_entrada_provoca_un_panico(texto in ".{0,200}", corte in 0_usize..1000) {
        let _ = texto.parse::<Cep>();
        let _ = XML.replace("3414.9", &texto).parse::<Cep>();
        let _ = XML.chars().take(corte).collect::<String>().parse::<Cep>();
    }
}
