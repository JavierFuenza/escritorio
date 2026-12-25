use std::process::Command;
use std::time::{Duration, Instant};

use alacritty_terminal::term::TermMode;
use terminal::entrada::{bytes, Modificadores, Tecla};
use terminal::letra::{Letra, TAMANO};
use terminal::pintura::{Zona, VERDE};
use terminal::{Aviso, Terminal};

fn sh(orden: &str) -> Command {
    let mut c = Command::new("/bin/sh");
    c.args(["-c", orden]);
    c
}

/// Lee hasta que el programa termine.
fn hasta_el_final(t: &mut Terminal) {
    let fin = Instant::now() + Duration::from_secs(10);
    while t.leer() {
        t.atender(|i| VERDE.rgb(i));
        assert!(Instant::now() < fin, "el programa no terminó");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn muestra_lo_que_escribe_el_programa() {
    let mut t = Terminal::nueva(sh("printf 'hola\\nmundo ñandú'; stty size"), 40, 5).unwrap();
    hasta_el_final(&mut t);
    assert!(t.texto().starts_with("hola\nmundo ñandú5 40"), "{}", t.texto());
}

#[test]
fn lo_tecleado_llega_al_programa() {
    let mut t = Terminal::nueva(sh("read x; echo \"leí $x\""), 40, 5).unwrap();
    t.teclear(b"murta\r");
    hasta_el_final(&mut t);
    assert!(t.texto().contains("leí murta"), "{}", t.texto());
}

#[test]
fn avisa_la_campana_y_el_copiado() {
    let mut t = Terminal::nueva(sh("true"), 40, 5).unwrap();
    t.procesar(b"\x07\x1b]52;c;aG9sYQ==\x07");
    let avisos = t.atender(|i| VERDE.rgb(i));
    assert_eq!(avisos, [Aviso::Campana, Aviso::Copiar("hola".into())]);
}

#[test]
fn teclas_como_xterm_y_como_kitty() {
    let nada = TermMode::empty();
    let shift = Modificadores { shift: true, ..Default::default() };
    let control = Modificadores { control: true, ..Default::default() };
    let solo = Modificadores::default();
    assert_eq!(bytes(Tecla::Letra('c'), control, nada), b"\x03");
    assert_eq!(bytes(Tecla::Intro, shift, nada), b"\r");
    assert_eq!(bytes(Tecla::Arriba, solo, nada), b"\x1b[A");
    assert_eq!(bytes(Tecla::Arriba, solo, TermMode::APP_CURSOR), b"\x1bOA");
    assert_eq!(bytes(Tecla::Funcion(5), solo, nada), b"\x1b[15~");
    let kitty = TermMode::DISAMBIGUATE_ESC_CODES;
    assert_eq!(bytes(Tecla::Intro, shift, kitty), b"\x1b[13;2u");
    assert_eq!(bytes(Tecla::Letra('c'), control, kitty), b"\x1b[99;5u");
}

#[test]
fn caben_100_columnas_por_30_filas_en_el_nc10() {
    let letra = Letra::nueva(TAMANO);
    // Pantalla de 1024 x 600, menos la barra y el borde.
    assert!(1020 / letra.ancho >= 100, "ancho {}", letra.ancho);
    assert!(576 / letra.alto >= 30, "alto {}", letra.alto);
}

#[test]
fn pinta_sin_salirse_de_su_zona() {
    let mut t = Terminal::nueva(sh("true"), 80, 30).unwrap();
    t.procesar("\x1b[31mÁ─│\x1b[0m".repeat(200).as_bytes());
    let mut puntos = vec![1u32; 100 * 60];
    let zona = Zona { x: 10, y: 10, ancho: 50, alto: 30 };
    t.pintar(&mut puntos, 100, zona, &mut Letra::nueva(TAMANO), &VERDE, true);
    for (i, p) in puntos.iter().enumerate() {
        let (x, y) = (i as u32 % 100, i as u32 / 100);
        let dentro = (10..60).contains(&x) && (10..40).contains(&y);
        assert_eq!(*p != 1, dentro, "punto {x},{y}");
    }
}

/// Una terminal sin programa que escriba, con `lineas` ya en pantalla.
fn con_texto(lineas: &str, columnas: u16, filas: u16) -> Terminal {
    let mut t = Terminal::nueva(sh("true"), columnas, filas).unwrap();
    hasta_el_final(&mut t);
    t.procesar(lineas.replace('\n', "\r\n").as_bytes());
    t
}

fn teclas(t: &mut Terminal, texto: &str) -> Option<String> {
    texto
        .chars()
        .filter_map(|c| {
            let tecla = match c {
                '\n' => Tecla::Intro,
                '\t' => Tecla::Tabulador,
                '\x1b' => Tecla::Escape,
                c => Tecla::Letra(c),
            };
            t.tecla_copia(tecla, Modificadores::default())
        })
        .last()
}

#[test]
fn marca_y_copia_con_el_teclado() {
    let mut t = con_texto("uno dos\ntres ñandú", 40, 5);
    t.abrir_copia();
    // Sube una línea, va al principio y marca hasta el final de la palabra.
    assert_eq!(teclas(&mut t, "k0vll\n"), Some("uno".into()));
    assert!(!t.copiando());
    t.abrir_copia();
    assert_eq!(teclas(&mut t, "Vy"), Some("tres ñandú\n".into()));
}

#[test]
fn busca_en_el_historial_y_copia_lo_hallado() {
    let mut lineas = (0..10_000)
        .map(|i| format!("línea {i}\n"))
        .collect::<Vec<_>>()
        .concat();
    lineas.insert_str(0, "Aguja (1.0) vieja\nAguja (1.0) nueva\n");
    let mut t = con_texto(&lineas, 40, 5);
    t.abrir_busqueda();
    let antes = Instant::now();
    teclas(&mut t, "aguja (1.0)");
    let demora = antes.elapsed();
    assert!(t.texto().contains("nueva"), "{}", t.texto());
    teclas(&mut t, "\n");
    assert!(t.texto().starts_with("Aguja (1.0) vieja"), "{}", t.texto());
    assert_eq!(teclas(&mut t, "\t\n"), Some("Aguja (1.0)".into()));
    assert!(!t.copiando());
    eprintln!("búsqueda, 11 letras sobre 10.000 líneas: {demora:?}");
}

#[test]
fn despues_de_buscar_v_marca_desde_lo_hallado() {
    let mut t = con_texto("murta chilena", 40, 5);
    t.abrir_busqueda();
    teclas(&mut t, "chi\t");
    assert_eq!(teclas(&mut t, "vllllll\n"), Some("chilena".into()));
}

#[test]
fn lo_que_no_esta_se_avisa_y_escape_cierra() {
    let mut t = con_texto("hola", 40, 5);
    t.abrir_busqueda();
    teclas(&mut t, "chao");
    assert!(t.estado_copia().unwrap().contains("no está"));
    teclas(&mut t, "\x1b");
    assert_eq!(t.estado_copia(), None);
}
