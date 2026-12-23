//! Dibuja el escritorio en una imagen en memoria, un `u32` por punto (0x00RRGGBB).

use crate::modelo::{Modelo, BARRA};
use arbol::Rect;
use config::Color;
use font8x8::legacy::{BASIC_LEGACY, LATIN_LEGACY};

const FONDO: u32 = 0x07_14_0c;
const FRUTO: u32 = 0x4b_e3_7a;
const HOJA: u32 = 0x2f_9e_55;
const APAGADO: u32 = 0x1c_3a_28;

pub struct Lienzo {
    pub ancho: u32,
    pub alto: u32,
    pub puntos: Vec<u32>,
}

impl Lienzo {
    pub fn nuevo(ancho: u32, alto: u32) -> Self {
        Lienzo {
            ancho,
            alto,
            puntos: vec![FONDO; ancho as usize * alto as usize],
        }
    }

    pub fn rellenar(&mut self, r: Rect, color: u32) {
        let x1 = r.x.min(self.ancho);
        let x2 = r.x.saturating_add(r.ancho).min(self.ancho);
        let y2 = r.y.saturating_add(r.alto).min(self.alto);
        for y in r.y.min(self.alto)..y2 {
            let fila = y as usize * self.ancho as usize;
            self.puntos[fila + x1 as usize..fila + x2 as usize].fill(color);
        }
    }

    fn borde(&mut self, r: Rect, grosor: u32, color: u32) {
        let g = grosor.min(r.ancho / 2).min(r.alto / 2);
        self.rellenar(Rect { alto: g, ..r }, color);
        self.rellenar(Rect { y: r.y + r.alto - g, alto: g, ..r }, color);
        self.rellenar(Rect { ancho: g, ..r }, color);
        self.rellenar(Rect { x: r.x + r.ancho - g, ancho: g, ..r }, color);
    }

    /// Escribe con letras de 8 × 8 puntos, al doble de alto. Corta lo que no cabe.
    pub fn texto(&mut self, x: u32, y: u32, hasta: u32, texto: &str, color: u32) {
        for (i, c) in texto.chars().enumerate() {
            let cx = x.saturating_add(i as u32 * 8);
            if cx + 8 > hasta.min(self.ancho) {
                break;
            }
            for (fila, bits) in glifo(c).iter().enumerate() {
                for col in 0..8 {
                    if bits & (1 << col) != 0 {
                        let punto = Rect { x: cx + col, y: y + fila as u32 * 2, ancho: 1, alto: 2 };
                        self.rellenar(punto, color);
                    }
                }
            }
        }
    }
}

fn glifo(c: char) -> [u8; 8] {
    match u32::from(c) {
        n @ 0..=127 => BASIC_LEGACY[n as usize],
        n @ 160..=255 => LATIN_LEGACY[n as usize - 160],
        _ => BASIC_LEGACY[usize::from(b'?')],
    }
}

fn rgb(c: &Color) -> u32 {
    u32::from(c.r) << 16 | u32::from(c.g) << 8 | u32::from(c.b)
}

fn ventana(l: &mut Lienzo, m: &Modelo, id: u32, r: Rect, con_foco: bool) {
    let marco = match (&m.config.color_foco, con_foco) {
        (Some(c), true) => rgb(&c[0]),
        (None, true) => FRUTO,
        (_, false) => APAGADO,
    };
    l.rellenar(r, FONDO);
    l.borde(r, m.config.borde.max(1), marco);
    let fin = r.x + r.ancho.saturating_sub(4);
    if r.alto >= 40 {
        l.texto(r.x + 8, r.y + 8, fin, &format!("ventana {id}"), if con_foco { FRUTO } else { HOJA });
    }
    if r.alto >= 70 {
        l.texto(r.x + 8, r.y + 32, fin, "todavía sin terminal", HOJA);
    }
}

pub fn dibujar(l: &mut Lienzo, m: &mut Modelo, hora: &str) {
    let posiciones = m.posiciones();
    l.rellenar(Rect { x: 0, y: 0, ancho: l.ancho, alto: l.alto }, FONDO);

    // Barra: escritorios, aviso y hora.
    l.rellenar(Rect { x: 0, y: 0, ancho: l.ancho, alto: BARRA }, APAGADO);
    let actual = m.escritorios.actual();
    let mut x = 4;
    for n in m.escritorios.ocupados() {
        if n == actual {
            l.rellenar(Rect { x, y: 0, ancho: 24, alto: BARRA }, FRUTO);
        }
        l.texto(x + 8, 2, l.ancho, &n.to_string(), if n == actual { FONDO } else { FRUTO });
        x += 28;
    }
    l.texto(x + 16, 2, l.ancho.saturating_sub(64), &m.aviso, FRUTO);
    l.texto(l.ancho.saturating_sub(48), 2, l.ancho, hora, FRUTO);

    let arbol = m.escritorios.arbol();
    let foco = arbol.foco();
    let total = arbol.ventanas().len();
    let tapadas = total > posiciones.len();
    let flotante = m.rapida.visible_id();

    for &(id, r) in &posiciones {
        ventana(l, m, id, r, foco == Some(id) && flotante.is_none());
        // Si hay ventanas tapadas (pestañas o apilado), la franja lo dice.
        if tapadas && !m.completa && r.y >= 2 * BARRA {
            l.texto(r.x + 8, r.y - BARRA + 2, r.x + r.ancho, &format!("ventana {id} de {total} en pestañas"), HOJA);
        }
    }
    if posiciones.is_empty() && flotante.is_none() {
        let y = l.alto / 2;
        l.texto(l.ancho / 2 - 24, y - 40, l.ancho, "MurtaOS", FRUTO);
        l.texto(l.ancho / 2 - 120, y, l.ancho, "Mod+Intro abre una ventana", HOJA);
        l.texto(l.ancho / 2 - 120, y + 24, l.ancho, "Mod+Mayús+E sale", HOJA);
    }
    if let Some(id) = flotante {
        let r = rapida::centrar(m.area());
        ventana(l, m, id, r, true);
    }
}
