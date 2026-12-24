//! Dibuja el escritorio en una imagen en memoria, un `u32` por punto (0x00RRGGBB).

use crate::modelo::{Modelo, BARRA};
use arbol::Rect;
use config::Color;
use terminal::letra::Letra;
use terminal::pintura::{texto, Zona};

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

    pub fn texto(&mut self, letra: &mut Letra, x: u32, y: u32, hasta: u32, s: &str, color: u32) {
        let zona = Zona {
            x: 0,
            y: 0,
            ancho: hasta.min(self.ancho),
            alto: self.alto,
        };
        texto(&mut self.puntos, self.ancho, zona, letra, (x, y), s, color);
    }
}

fn rgb(c: &Color) -> u32 {
    u32::from(c.r) << 16 | u32::from(c.g) << 8 | u32::from(c.b)
}

/// Lo que va dentro de cada ventana.
pub trait Contenido {
    fn pintar(
        &mut self,
        id: u32,
        lienzo: &mut Lienzo,
        zona: Zona,
        letra: &mut Letra,
        con_foco: bool,
    );
}

fn ventana(
    l: &mut Lienzo,
    m: &Modelo,
    letra: &mut Letra,
    contenido: &mut dyn Contenido,
    id: u32,
    r: Rect,
    con_foco: bool,
) {
    let marco = match (&m.config.color_foco, con_foco) {
        (Some(c), true) => rgb(&c[0]),
        (None, true) => FRUTO,
        (_, false) => APAGADO,
    };
    l.rellenar(r, FONDO);
    l.borde(r, m.config.borde.max(1), marco);
    contenido.pintar(id, l, interior(r, m.config.borde), letra, con_foco);
}

/// El espacio de una ventana dentro de su borde.
pub fn interior(r: Rect, borde: u32) -> Zona {
    let g = borde.max(1);
    Zona {
        x: r.x + g,
        y: r.y + g,
        ancho: r.ancho.saturating_sub(2 * g),
        alto: r.alto.saturating_sub(2 * g),
    }
}

pub fn dibujar(
    l: &mut Lienzo,
    m: &mut Modelo,
    letra: &mut Letra,
    contenido: &mut dyn Contenido,
    hora: &str,
) {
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
        l.texto(letra, x + 8, 1, l.ancho, &n.to_string(), if n == actual { FONDO } else { FRUTO });
        x += 28;
    }
    l.texto(letra, x + 16, 1, l.ancho.saturating_sub(64), &m.aviso, FRUTO);
    l.texto(letra, l.ancho.saturating_sub(58), 1, l.ancho, hora, FRUTO);

    let arbol = m.escritorios.arbol();
    let foco = arbol.foco();
    let total = arbol.ventanas().len();
    let tapadas = total > posiciones.len();
    let flotante = m.rapida.visible_id();

    for &(id, r) in &posiciones {
        ventana(l, m, letra, contenido, id, r, foco == Some(id) && flotante.is_none());
        // Si hay ventanas tapadas (pestañas o apilado), la franja lo dice.
        if tapadas && !m.completa && r.y >= 2 * BARRA {
            l.texto(letra, r.x + 8, r.y - BARRA + 1, r.x + r.ancho, &format!("ventana {id} de {total} en pestañas"), HOJA);
        }
    }
    if posiciones.is_empty() && flotante.is_none() {
        let y = l.alto / 2;
        l.texto(letra, l.ancho / 2 - 34, y - 40, l.ancho, "MurtaOS", FRUTO);
        l.texto(letra, l.ancho / 2 - 130, y, l.ancho, "Mod+Intro abre una ventana", HOJA);
        l.texto(letra, l.ancho / 2 - 130, y + 24, l.ancho, "Mod+Mayús+E sale", HOJA);
    }
    if let Some(id) = flotante {
        let r = rapida::centrar(m.area());
        ventana(l, m, letra, contenido, id, r, true);
    }
}
