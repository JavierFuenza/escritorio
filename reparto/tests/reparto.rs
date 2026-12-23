use reparto::{repartir, Direccion::*, Rect};

fn r(x: u32, y: u32, ancho: u32, alto: u32) -> Rect { Rect { x, y, ancho, alto } }
const PANTALLA: Rect = Rect { x: 0, y: 0, ancho: 1024, alto: 600 };

#[test]
fn sin_ventanas() { assert_eq!(repartir(PANTALLA, 0, Horizontal, 4), Some(vec![])); }

#[test]
fn una_ventana_usa_todo() { assert_eq!(repartir(PANTALLA, 1, Horizontal, 4), Some(vec![PANTALLA])); }

#[test]
fn tres_con_pixel_sobrante() {
    assert_eq!(repartir(PANTALLA, 3, Horizontal, 0),
        Some(vec![r(0, 0, 342, 600), r(342, 0, 341, 600), r(683, 0, 341, 600)]));
}

#[test]
fn dos_con_espacio() {
    assert_eq!(repartir(PANTALLA, 2, Horizontal, 4),
        Some(vec![r(0, 0, 510, 600), r(514, 0, 510, 600)]));
}

#[test]
fn vertical_bajo_la_barra() {
    assert_eq!(repartir(r(0, 20, 1024, 580), 3, Vertical, 4),
        Some(vec![r(0, 20, 1024, 191), r(0, 215, 1024, 191), r(0, 410, 1024, 190)]));
}

#[test]
fn rechaza_valores_extremos() {
    let enorme = r(0, 0, u32::MAX, 600);
    assert_eq!(repartir(enorme, u32::MAX, Horizontal, 0), None);
    assert_eq!(repartir(enorme, 65, Horizontal, 0), None);
    assert_eq!(repartir(r(u32::MAX, 0, 10, 10), 2, Horizontal, 0), None);
    assert_eq!(repartir(PANTALLA, 3, Horizontal, u32::MAX), None);
}

#[test]
fn no_caben() {
    assert_eq!(repartir(r(0, 0, 3, 600), 4, Horizontal, 0), None);
    assert_eq!(repartir(r(0, 0, 5, 600), 4, Horizontal, 2), None);
}
