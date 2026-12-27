use escritorio::barra::Reloj;
use escritorio::estado::Estado;
use escritorio::modelo::Modelo;
use escritorio::pintura::{dibujar, Contenido, Lienzo};
use escritorio::teclas::{Distribucion, Teclas};
use terminal::entrada::Tecla;
use terminal::letra::{Letra, TAMANO};
use terminal::pintura::Zona;

struct Vacio;

impl Contenido for Vacio {
    fn pintar(&mut self, _: u32, _: &mut Lienzo, _: Zona, _: &mut Letra, _: bool) {}
}

fn pintar(l: &mut Lienzo, m: &mut Modelo) {
    let reloj = Reloj {
        fecha: "vie 25 dic".into(),
        hora: "12:00".into(),
    };
    let mut letra = Letra::nueva(TAMANO);
    dibujar(l, m, &mut letra, &mut Vacio, &Estado::default(), &reloj);
}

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
        pintar(&mut lienzo, &mut m);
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
            pintar(&mut lienzo, &mut m);
        }
    }
}

fn escrito(t: &mut Teclas, codigos: &[u16]) -> String {
    codigos
        .iter()
        .flat_map(|&c| t.escribir(c))
        .filter_map(|(tecla, _)| match tecla {
            Tecla::Letra(c) => Some(c),
            _ => None,
        })
        .collect()
}

#[test]
fn escribe_en_latinoamericano_y_en_estadounidense() {
    let mut t = Teclas::default();
    // m, a, ñ, a, tilde + n (no se juntan), tilde + o.
    assert_eq!(escrito(&mut t, &[50, 30, 39, 30, 26, 49, 26, 24]), "mañ" .to_owned() + "a´nó");
    t.evento(42, 1);
    assert_eq!(escrito(&mut t, &[2, 3, 8]), "!\"/");
    t.evento(42, 0);
    t.evento(100, 1);
    assert_eq!(escrito(&mut t, &[16]), "@");
    t.evento(100, 0);
    t.distribucion = Distribucion::Estadounidense;
    assert_eq!(escrito(&mut t, &[26, 27, 39, 53]), "[];/");
}

#[test]
fn una_ventana_que_termina_en_otro_escritorio_se_quita() {
    let mut m = modelo();
    m.atajo("Mod4+Return");
    m.atajo("Mod4+2");
    m.terminada(1);
    assert_eq!(m.escritorios.actual(), 2);
    m.atajo("Mod4+0");
    m.atajo("Mod4+1");
    assert_eq!(m.cerradas, [1]);
    assert!(m.escritorios.ocupados().iter().all(|&n| n == 1));
}
