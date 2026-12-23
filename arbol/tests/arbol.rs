use arbol::{Arbol, Modo::*};

fn con(ids: &[u32]) -> Arbol {
    let mut a = Arbol::default();
    for &i in ids {
        assert!(a.agregar(i));
    }
    a
}

#[test]
fn agrega_a_la_derecha_del_foco() {
    let mut a = Arbol::default();
    assert_eq!(a.forma(), "H[]");
    a.agregar(1);
    a.agregar(2);
    assert_eq!(a.forma(), "H[1 2*]");
    assert!(a.enfocar_ventana(1));
    a.agregar(3);
    assert_eq!(a.forma(), "H[1 3* 2]");
    assert_eq!(a.ventanas(), [1, 3, 2]);
}

#[test]
fn no_repite_ni_enfoca_lo_que_no_existe() {
    let mut a = con(&[1]);
    assert!(!a.agregar(1));
    assert!(!a.enfocar_ventana(9));
    assert!(!a.quitar(9));
    assert_eq!(a.forma(), "H[1*]");
}

#[test]
fn caben_20_ventanas() {
    let mut a = Arbol::default();
    for i in 1..=20 {
        assert!(a.agregar(i));
    }
    assert!(!a.agregar(21));
    assert_eq!(a.ventanas().len(), 20);
    assert_eq!(a.foco(), Some(20));
}

#[test]
fn al_quitar_el_foco_pasa_a_la_anterior() {
    let mut a = con(&[1, 2, 3]);
    a.quitar(3);
    assert_eq!(a.forma(), "H[1 2*]");
    a.enfocar_ventana(1);
    a.quitar(1);
    assert_eq!(a.forma(), "H[2*]");
    a.quitar(2);
    assert_eq!(a.forma(), "H[]");
    assert_eq!(a.foco(), None);
}

#[test]
fn quitar_otra_no_mueve_el_foco() {
    let mut a = con(&[1, 2]);
    a.quitar(1);
    assert_eq!(a.foco(), Some(2));
}

#[test]
fn dividir_crea_un_grupo_y_desaparece_vacio() {
    let mut a = con(&[1, 2]);
    a.dividir(Vertical);
    a.agregar(3);
    assert_eq!(a.forma(), "H[1 V[2 3*]]");
    a.quitar(3);
    a.quitar(2);
    assert_eq!(a.forma(), "H[1*]");
}

#[test]
fn con_una_sola_ventana_dividir_solo_cambia_el_modo() {
    let mut a = con(&[1]);
    a.dividir(Vertical);
    assert_eq!(a.forma(), "V[1*]");
    a.agregar(2);
    assert_eq!(a.forma(), "V[1 2*]");
}
