use arbol::{Arbol, Modo::*};

fn ejemplo() -> Arbol {
    let mut a = Arbol::default();
    a.agregar(1);
    a.agregar(2);
    a.dividir(Vertical);
    a.agregar(3);
    a
}

#[test]
fn en_division_se_ven_todas() {
    assert_eq!(ejemplo().visibles(), [1, 2, 3]);
}

#[test]
fn cambia_el_modo_del_grupo_del_foco() {
    let mut a = ejemplo();
    a.cambiar_modo(Pestanas);
    assert_eq!(a.forma(), "H[1 P[2 3*]]");
    assert_eq!(a.visibles(), [1, 3]);
}

#[test]
fn apilado_en_la_raiz_muestra_la_rama_del_foco() {
    let mut a = ejemplo();
    a.enfocar_ventana(1);
    a.cambiar_modo(Apilado);
    assert_eq!(a.visibles(), [1]);
    a.enfocar_ventana(2);
    assert_eq!(a.visibles(), [2, 3]);
}

#[test]
fn alterna_entre_horizontal_y_vertical() {
    let mut a = ejemplo();
    a.alternar_division();
    assert_eq!(a.forma(), "H[1 H[2 3*]]");
    a.cambiar_modo(Pestanas);
    a.alternar_division();
    assert_eq!(a.forma(), "H[1 H[2 3*]]");
}

#[test]
fn sin_ventanas_no_falla() {
    let mut a = Arbol::default();
    a.cambiar_modo(Pestanas);
    assert_eq!(a.forma(), "P[]");
    assert!(a.visibles().is_empty());
}
