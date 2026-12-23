use arbol::Escritorios;

#[test]
fn empieza_en_el_0_y_cambia() {
    let mut e = Escritorios::default();
    assert_eq!(e.actual(), 0);
    assert!(e.ir(9));
    assert!(!e.ir(10));
    assert_eq!(e.actual(), 9);
}

#[test]
fn cada_escritorio_tiene_sus_ventanas() {
    let mut e = Escritorios::default();
    e.arbol().agregar(1);
    e.ir(3);
    e.arbol().agregar(2);
    assert_eq!(e.arbol().ventanas(), [2]);
    e.ir(0);
    assert_eq!(e.arbol().ventanas(), [1]);
}

#[test]
fn lleva_la_ventana_sin_cambiar_de_escritorio() {
    let mut e = Escritorios::default();
    e.arbol().agregar(1);
    e.arbol().agregar(2);
    assert!(e.llevar(5));
    assert_eq!(e.actual(), 0);
    assert_eq!(e.arbol().ventanas(), [1]);
    e.ir(5);
    assert_eq!(e.arbol().foco(), Some(2));
}

#[test]
fn no_lleva_nada_si_no_corresponde() {
    let mut e = Escritorios::default();
    assert!(!e.llevar(1));
    e.arbol().agregar(1);
    assert!(!e.llevar(0));
    assert!(!e.llevar(10));
    assert_eq!(e.arbol().ventanas(), [1]);
}

#[test]
fn si_el_destino_esta_lleno_la_ventana_no_se_pierde() {
    let mut e = Escritorios::default();
    e.ir(1);
    for i in 1..=20 {
        e.arbol().agregar(i);
    }
    e.ir(0);
    e.arbol().agregar(99);
    assert!(!e.llevar(1));
    assert_eq!(e.arbol().ventanas(), [99]);
}

#[test]
fn ocupados_son_los_con_ventanas_y_el_actual() {
    let mut e = Escritorios::default();
    e.arbol().agregar(1);
    e.ir(4);
    assert_eq!(e.ocupados(), [0, 4]);
    e.ir(0);
    assert_eq!(e.ocupados(), [0]);
}
