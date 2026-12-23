use pesos::{ajustar, iguales, largos};

#[test]
fn partes_iguales_que_suman_1000() {
    assert_eq!(iguales(1), [1000]);
    assert_eq!(iguales(3), [334, 333, 333]);
    assert_eq!(iguales(20).iter().sum::<u32>(), 1000);
    assert!(iguales(0).is_empty());
    assert!(iguales(21).is_empty());
}

#[test]
fn agranda_a_costa_de_la_siguiente() {
    let mut p = vec![500, 500];
    assert!(ajustar(&mut p, 0, 100));
    assert_eq!(p, [600, 400]);
    assert!(ajustar(&mut p, 0, -200));
    assert_eq!(p, [400, 600]);
}

#[test]
fn la_ultima_usa_la_anterior() {
    let mut p = vec![334, 333, 333];
    assert!(ajustar(&mut p, 2, 100));
    assert_eq!(p, [334, 233, 433]);
}

#[test]
fn respeta_el_minimo() {
    let mut p = vec![500, 500];
    assert!(ajustar(&mut p, 0, i32::MAX));
    assert_eq!(p, [950, 50]);
    assert!(!ajustar(&mut p, 0, 10));
    assert!(ajustar(&mut p, 0, i32::MIN));
    assert_eq!(p, [50, 950]);
}

#[test]
fn no_hace_nada_si_no_corresponde() {
    assert!(!ajustar(&mut [1000], 0, 100));
    assert!(!ajustar(&mut [500, 500], 2, 100));
    assert!(!ajustar(&mut [500, 500], 0, 0));
}

#[test]
fn convierte_pesos_en_pixeles_sin_perder_ninguno() {
    assert_eq!(largos(1024, &[500, 500]), [512, 512]);
    assert_eq!(largos(1024, &[334, 333, 333]), [343, 341, 340]);
    assert_eq!(largos(u32::MAX, &[1, 1]).iter().map(|&x| u64::from(x)).sum::<u64>(), u64::from(u32::MAX));
    assert!(largos(100, &[]).is_empty());
    assert!(largos(100, &[0, 0]).is_empty());
}
