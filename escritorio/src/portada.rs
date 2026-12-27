//! Dibuja la pantalla de contraseña, según la maqueta aprobada.

use arbol::Rect;
use terminal::letra::Letra;

use crate::barra::Reloj;
use crate::estado::Estado;
use crate::pintura::{Lienzo, AVISO, FONDO, FRUTO, HOJA, MAL, TENUE, TEXTO};

const LOGO: &str = include_str!("../marca/logo.txt");
const NOMBRE: &str = include_str!("../marca/nombre.txt");

/// Lo que cambia en la pantalla.
pub struct Portada {
    pub largo: usize,
    pub error: bool,
    pub mayusculas: bool,
}

/// `#` es el fruto y `+` las hojas; cada punto se agranda `k` veces.
fn grilla(l: &mut Lienzo, g: &str, y: u32, k: u32) {
    let ancho = g.lines().map(str::len).max().unwrap_or(0) as u32;
    let x = (l.ancho / 2).saturating_sub(ancho * k / 2);
    for (j, fila) in g.lines().enumerate() {
        for (i, c) in fila.chars().enumerate() {
            let color = match c {
                '#' => FRUTO,
                '+' => HOJA,
                _ => continue,
            };
            let punto = Rect {
                x: x + i as u32 * k,
                y: y + j as u32 * k,
                ancho: k,
                alto: k,
            };
            l.rellenar(punto, color);
        }
    }
}

fn centrado(l: &mut Lienzo, letra: &mut Letra, y: u32, s: &str, color: u32) {
    let ancho = s.chars().count() as u32 * letra.ancho;
    let x = (l.ancho / 2).saturating_sub(ancho / 2);
    l.texto(letra, x, y, l.ancho, s, color);
}

pub fn dibujar(l: &mut Lienzo, letra: &mut Letra, p: &Portada, estado: &Estado, reloj: &Reloj) {
    let (ancho, alto) = (l.ancho, l.alto);
    l.rellenar(Rect { x: 0, y: 0, ancho, alto }, FONDO);
    // La maqueta es de 600 puntos de alto; en otra pantalla se centra.
    let arriba = alto.saturating_sub(600) / 2;
    grilla(l, LOGO, arriba + 96, 8);
    grilla(l, NOMBRE, arriba + 232, 5);

    let color = if p.error { MAL } else { FRUTO };
    let x = (ancho / 2).saturating_sub(160);
    let y = arriba + 320;
    for r in [
        Rect { x, y, ancho: 320, alto: 2 },
        Rect { x, y: y + 34, ancho: 320, alto: 2 },
        Rect { x, y, ancho: 2, alto: 36 },
        Rect { x: x + 318, y, ancho: 2, alto: 36 },
    ] {
        l.rellenar(r, color);
    }
    if p.error {
        centrado(l, letra, arriba + 372, "Contraseña incorrecta. Espera 2 s.", MAL);
    } else {
        // Las muy largas no crecen más allá de la caja.
        let puntos = p.largo.min(20) as u32;
        for i in 0..puntos {
            let punto = Rect { x: x + 14 + i * 14, y: y + 14, ancho: 8, alto: 8 };
            l.rellenar(punto, TEXTO);
        }
        let cursor = Rect { x: x + 14 + puntos * 14, y: y + 8, ancho: 9, alto: 20 };
        l.rellenar(cursor, FRUTO);
        centrado(l, letra, arriba + 372, "Contraseña y después Intro", TENUE);
    }

    let pie = alto.saturating_sub(30);
    let fecha = format!("{}  {}", reloj.fecha, reloj.hora);
    l.texto(letra, 16, pie, ancho / 2, &fecha, HOJA);
    let bateria = estado.bateria.map(|b| {
        let mas = if b.cargando { "+" } else { "" };
        format!("bat {mas}{} %", b.carga)
    });
    let mut derecha = ancho.saturating_sub(16);
    if let Some(b) = bateria {
        derecha = derecha.saturating_sub(b.chars().count() as u32 * letra.ancho);
        l.texto(letra, derecha, pie, ancho, &b, HOJA);
        derecha = derecha.saturating_sub(3 * letra.ancho);
    }
    if p.mayusculas {
        let s = "Mayús bloqueadas";
        let x = derecha.saturating_sub(s.chars().count() as u32 * letra.ancho);
        l.texto(letra, x, pie, ancho, s, AVISO);
    }
}
