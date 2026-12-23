use rapida::{centrar, Rapida, Rect};

#[test]
fn guarda_y_muestra_y_esconde() {
    let mut r = Rapida::default();
    assert_eq!(r.alternar(), None);
    assert!(r.guardar(7));
    assert_eq!(r.visible_id(), None);
    assert_eq!(r.alternar(), Some(7));
    assert_eq!(r.alternar(), None);
}

#[test]
fn solo_una_a_la_vez() {
    let mut r = Rapida::default();
    r.guardar(1);
    assert!(!r.guardar(2));
    assert_eq!(r.sacar(), Some(1));
    assert_eq!(r.sacar(), None);
    assert!(r.guardar(2));
}

#[test]
fn si_se_cierra_queda_libre() {
    let mut r = Rapida::default();
    r.guardar(1);
    r.alternar();
    r.cerrada(9);
    assert_eq!(r.visible_id(), Some(1));
    r.cerrada(1);
    assert_eq!(r.visible_id(), None);
    assert!(r.guardar(2));
}

#[test]
fn centrada_al_80_por_60() {
    let p = Rect { x: 0, y: 20, ancho: 1024, alto: 580 };
    assert_eq!(centrar(p), Rect { x: 102, y: 136, ancho: 819, alto: 348 });
}

#[test]
fn con_valores_extremos_no_falla() {
    let m = u32::MAX;
    centrar(Rect { x: m, y: m, ancho: m, alto: m });
    assert_eq!(centrar(Rect { x: 0, y: 0, ancho: 0, alto: 0 }), Rect { x: 0, y: 0, ancho: 0, alto: 0 });
}
