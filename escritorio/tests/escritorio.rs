use escritorio::modelo::Modelo;
use escritorio::pintura::{dibujar, Lienzo};
use escritorio::teclas::Teclas;

fn modelo() -> Modelo {
    let (config, avisos) = config::leer(include_str!("../../config/por_defecto.conf")).unwrap();
    assert!(avisos.is_empty());
    Modelo::nuevo(config, 1024, 600)
}

#[test]
fn las_teclas_llegan_a_los_atajos() {
    let mut m = modelo();
    let mut t = Teclas::default();
    assert_eq!(t.evento(125, 1), None);
    let c = t.evento(28, 1).unwrap();
    assert_eq!(c, "Mod4+Return");
    assert!(m.atajo(&c));
    assert_eq!(m.posiciones().len(), 1);
    t.evento(42, 1);
    assert_eq!(t.evento(16, 1).unwrap(), "Mod4+Shift+q");
    t.evento(125, 0);
    t.evento(42, 0);
    assert_eq!(t.evento(16, 1).unwrap(), "q");
}

#[test]
fn todos_los_atajos_por_defecto_se_pueden_escribir_o_avisan() {
    let claves: Vec<String> = modelo().config.atajos.keys().cloned().collect();
    for tecla in claves {
        let mut m = modelo();
        m.atajo("Mod4+Return");
        assert!(m.atajo(&tecla), "{tecla}");
        let mut lienzo = Lienzo::nuevo(1024, 600);
        dibujar(&mut lienzo, &mut m, "12:00");
    }
}

#[test]
fn guardar_y_mostrar_la_ventana_rapida() {
    let mut m = modelo();
    m.atajo("Mod4+Return");
    m.atajo("Mod4+Shift+minus");
    assert!(m.posiciones().is_empty());
    m.atajo("Mod4+minus");
    assert_eq!(m.rapida.visible_id(), Some(1));
    m.atajo("Mod4+Shift+q");
    assert_eq!(m.rapida.visible_id(), None);
}

#[test]
fn con_muchas_ventanas_y_pantallas_raras_no_falla() {
    for (w, h) in [(1, 1), (64, 30), (1024, 600)] {
        let mut m = modelo();
        let mut lienzo = Lienzo::nuevo(w.max(320), h.max(200));
        for _ in 0..30 {
            m.atajo("Mod4+Return");
            m.atajo("Mod4+v");
            dibujar(&mut lienzo, &mut m, "12:00");
        }
    }
}
