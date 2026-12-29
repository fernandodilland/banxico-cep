//! Compara un CEP con la cantidad y la cuenta que se esperaban.
//!
//! ```sh
//! cargo run --example conciliar -- cep.xml 3414.90 012180000000000044
//! ```
use banxico_cep::{Cep, PagoEsperado};
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let argumentos: Vec<_> = env::args().skip(1).collect();
    let [archivo, monto, cuenta] = &argumentos[..] else {
        return Err("uso: conciliar <archivo.xml> <cantidad> <cuenta que recibe>".into());
    };
    let cep: Cep = fs::read_to_string(archivo)?.parse()?;
    cep.verificar_cadena()?;

    let esperado = PagoEsperado::new(monto.parse()?).cuenta_beneficiario(cuenta);
    let diferencias = cep.conciliar(&esperado);
    if diferencias.is_empty() {
        println!("El pago {} coincide.", cep.clave_rastreo());
    }
    for diferencia in diferencias {
        println!("No coincide: {diferencia}.");
    }
    Ok(())
}
