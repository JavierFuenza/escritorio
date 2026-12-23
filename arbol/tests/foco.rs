use arbol::{Arbol, Lado::*, Modo::*};

// H[1 V[2 3*]]
fn ejemplo() -> Arbol {
    let mut a = Arbol::default();
    a.agregar(1);
    a.agregar(2);
    a.dividir(Vertical);
    a.agregar(3);
    a
}

#[test]
fn enfoca_dentro_del_grupo_y_hacia_afuera() {
    let mut a = ejemplo();
    assert!(a.enfocar(Arriba));
    assert_eq!(a.foco(), Some(2));
    assert!(a.enfocar(Izquierda));
    assert_eq!(a.foco(), Some(1));
    assert!(a.enfocar(Derecha));
    assert_eq!(a.foco(), Some(2));
}

#[test]
fn en_el_borde_no_hace_nada() {
    let mut a = ejemplo();
    assert!(!a.enfocar(Abajo));
    assert!(!a.enfocar(Derecha));
    assert!(!a.mover(Abajo));
    assert_eq!(a.forma(), "H[1 V[2 3*]]");
    assert!(!Arbol::default().enfocar(Arriba));
}

#[test]
fn mueve_cambiando_de_lugar() {
    let mut a = ejemplo();
    assert!(a.mover(Arriba));
    assert_eq!(a.forma(), "H[1 V[3* 2]]");
}

#[test]
fn mueve_hacia_afuera_de_un_grupo() {
    let mut a = ejemplo();
    assert!(a.mover(Izquierda));
    assert_eq!(a.forma(), "H[1 3* V[2]]");

    let mut a = ejemplo();
    assert!(a.mover(Derecha));
    assert_eq!(a.forma(), "H[1 V[2] 3*]");
}

#[test]
fn mueve_hacia_adentro_de_un_grupo() {
    let mut a = ejemplo();
    a.enfocar_ventana(1);
    assert!(a.mover(Derecha));
    assert_eq!(a.forma(), "H[V[1* 2 3]]");
}
