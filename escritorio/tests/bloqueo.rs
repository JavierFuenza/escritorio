use std::time::{Duration, Instant};

use escritorio::bloqueo::{resumir, Bloqueo, ESPERA};
use terminal::entrada::Tecla;

fn escribir(b: &mut Bloqueo, s: &str, ahora: Instant) -> bool {
    for c in s.chars() {
        b.tecla(Tecla::Letra(c), ahora);
    }
    b.tecla(Tecla::Intro, ahora)
}

#[test]
fn abre_solo_con_la_contrasena_y_hace_esperar() {
    let resumen = resumir("ñandú 7".as_bytes(), &[7; 16]).unwrap();
    assert!(!resumen.contains("ñandú"));
    let mut b = Bloqueo::nuevo(&resumen);
    let t = Instant::now();
    assert!(!escribir(&mut b, "ñandu 7", t));
    assert!(b.esperando(t));
    // Durante la espera lo escrito se ignora, aunque sea correcto.
    assert!(!escribir(&mut b, "ñandú 7", t + Duration::from_secs(1)));
    assert!(escribir(&mut b, "ñandú 7", t + ESPERA + Duration::from_secs(60)));
}

#[test]
fn retroceso_borra_una_letra_entera_y_un_resumen_malo_no_abre() {
    let mut b = Bloqueo::nuevo("");
    let t = Instant::now();
    b.tecla(Tecla::Letra('a'), t);
    b.tecla(Tecla::Letra('ñ'), t);
    b.tecla(Tecla::Retroceso, t);
    assert_eq!(b.largo(), 1);
    assert!(!b.tecla(Tecla::Intro, t));
    assert_eq!(b.largo(), 0);
}
