use arbol::{Arbol, Modo::*, Rect};

const AREA: Rect = Rect { x: 0, y: 20, ancho: 1024, alto: 580 };

fn r(x: u32, y: u32, ancho: u32, alto: u32) -> Rect {
    Rect { x, y, ancho, alto }
}

#[test]
fn reparte_los_grupos_anidados() {
    let mut a = Arbol::default();
    a.agregar(1);
    a.agregar(2);
    a.dividir(Vertical);
    a.agregar(3);
    assert_eq!(
        a.posiciones(AREA, 4, 20),
        [(1, r(0, 20, 510, 580)), (2, r(514, 20, 510, 288)), (3, r(514, 312, 510, 288))]
    );
}

#[test]
fn en_pestanas_solo_la_del_foco_bajo_los_titulos() {
    let mut a = Arbol::default();
    a.agregar(1);
    a.agregar(2);
    a.cambiar_modo(Pestanas);
    assert_eq!(a.posiciones(AREA, 4, 20), [(2, r(0, 40, 1024, 560))]);
}

#[test]
fn sin_espacio_no_falla() {
    let mut a = Arbol::default();
    a.agregar(1);
    a.agregar(2);
    assert!(a.posiciones(r(0, 0, 1, 1), 4, 20).is_empty());
    a.cambiar_modo(Apilado);
    assert_eq!(a.posiciones(r(0, 0, 10, 5), 4, 20), [(2, r(0, 5, 10, 0))]);
}
