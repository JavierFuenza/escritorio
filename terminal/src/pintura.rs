//! Dibuja una terminal sobre una imagen de `u32` (0x00RRGGBB).

use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::color::Colors;
use alacritty_terminal::term::TermMode;
use alacritty_terminal::vte::ansi::{Color, CursorShape, NamedColor, Rgb};

use crate::letra::Letra;
use crate::Terminal;

pub struct Tema {
    pub fondo: u32,
    pub texto: u32,
    pub cursor: u32,
    /// Los 16 colores ANSI.
    pub ansi: [u32; 16],
}

pub const VERDE: Tema = Tema {
    fondo: 0x07140c,
    texto: 0xc9ecd2,
    cursor: 0x4be37a,
    ansi: [
        0x12251a, 0xe86671, 0x4be37a, 0xd9c36a, 0x5fa8d3, 0xc58fd6, 0x56c7b8, 0xc9ecd2,
        0x52705e, 0xff8891, 0x86f5a8, 0xf2df8f, 0x8ac6ea, 0xdfb0ee, 0x86e3d7, 0xf0fff3,
    ],
};

impl Tema {
    /// Color número `i` de la tabla de 256, más texto, fondo y cursor.
    pub fn indice(&self, i: usize) -> u32 {
        match i {
            0..=15 => self.ansi[i],
            16..=231 => {
                let n = i - 16;
                let v = |x: usize| if x == 0 { 0 } else { 55 + 40 * x as u32 };
                v(n / 36) << 16 | v(n / 6 % 6) << 8 | v(n % 6)
            }
            232..=255 => {
                let g = 8 + 10 * (i - 232) as u32;
                g << 16 | g << 8 | g
            }
            257 => self.fondo,
            258 => self.cursor,
            // Variantes apagadas de los ocho primeros.
            259..=266 => mezclar(self.ansi[i - 259], self.fondo, 170),
            268 => mezclar(self.texto, self.fondo, 170),
            _ => self.texto,
        }
    }

    pub fn rgb(&self, i: usize) -> Rgb {
        let c = self.indice(i);
        Rgb {
            r: (c >> 16) as u8,
            g: (c >> 8) as u8,
            b: c as u8,
        }
    }

    fn resolver(&self, color: Color, cambiados: &Colors) -> u32 {
        let de = |r: Rgb| u32::from(r.r) << 16 | u32::from(r.g) << 8 | u32::from(r.b);
        let indice = match color {
            Color::Spec(r) => return de(r),
            Color::Named(n) => n as usize,
            Color::Indexed(i) => usize::from(i),
        };
        cambiados[indice].map_or_else(|| self.indice(indice), de)
    }
}

/// `alfa` de 0 (solo `b`) a 255 (solo `a`).
fn mezclar(a: u32, b: u32, alfa: u8) -> u32 {
    let alfa = u32::from(alfa);
    let canal = |d: u32| (((a >> d) & 0xff) * alfa + ((b >> d) & 0xff) * (255 - alfa)) / 255;
    canal(16) << 16 | canal(8) << 8 | canal(0)
}

/// Lugar de la imagen donde se dibuja.
#[derive(Debug, Clone, Copy)]
pub struct Zona {
    pub x: u32,
    pub y: u32,
    pub ancho: u32,
    pub alto: u32,
}

struct Imagen<'a> {
    puntos: &'a mut [u32],
    ancho: usize,
    zona: Zona,
}

impl Imagen<'_> {
    /// Rectángulo recortado a la zona.
    fn rellenar(&mut self, x: u32, y: u32, ancho: u32, alto: u32, color: u32) {
        let x2 = (x + ancho).min(self.zona.x + self.zona.ancho) as usize;
        let y2 = (y + alto).min(self.zona.y + self.zona.alto);
        for fila in y..y2 {
            let inicio = fila as usize * self.ancho;
            if let Some(f) = self.puntos.get_mut(inicio + x as usize..inicio + x2) {
                f.fill(color);
            }
        }
    }

    /// Dibuja `c` en la casilla cuya esquina es `x`, `y`.
    fn glifo(&mut self, letra: &mut Letra, c: char, negrita: bool, x: u32, y: u32, color: u32) {
        let base = letra.base;
        let (m, mapa) = letra.glifo(c, negrita);
        let x0 = x as i32 + m.xmin;
        let y0 = y as i32 + base - m.height as i32 - m.ymin;
        for (i, &alfa) in mapa.iter().enumerate() {
            if alfa != 0 {
                let (dx, dy) = ((i % m.width) as i32, (i / m.width) as i32);
                self.punto(x0 + dx, y0 + dy, color, alfa);
            }
        }
    }

    fn punto(&mut self, x: i32, y: i32, color: u32, alfa: u8) {
        let z = self.zona;
        if x < z.x as i32 || y < z.y as i32 {
            return;
        }
        let (x, y) = (x as u32, y as u32);
        if x >= z.x + z.ancho || y >= z.y + z.alto {
            return;
        }
        if let Some(p) = self.puntos.get_mut(y as usize * self.ancho + x as usize) {
            *p = mezclar(color, *p, alfa);
        }
    }
}

/// Escribe una línea suelta, para barras y avisos. Corta lo que no cabe.
pub fn texto(
    puntos: &mut [u32],
    ancho: u32,
    zona: Zona,
    letra: &mut Letra,
    (x, y): (u32, u32),
    s: &str,
    color: u32,
) {
    let mut imagen = Imagen {
        puntos,
        ancho: ancho as usize,
        zona,
    };
    let mut cx = x;
    for c in s.chars() {
        if cx + letra.ancho > zona.x + zona.ancho {
            break;
        }
        imagen.glifo(letra, c, false, cx, y, color);
        cx += letra.ancho;
    }
}

impl Terminal {
    /// `ancho` es el de la imagen completa. El cursor va lleno si tiene el foco.
    pub fn pintar(
        &self,
        puntos: &mut [u32],
        ancho: u32,
        zona: Zona,
        letra: &mut Letra,
        tema: &Tema,
        con_foco: bool,
    ) {
        let mut imagen = Imagen {
            puntos,
            ancho: ancho as usize,
            zona,
        };
        imagen.rellenar(zona.x, zona.y, zona.ancho, zona.alto, tema.fondo);
        let contenido = self.term.renderable_content();
        let corrido = contenido.display_offset as i32;
        let cursor = contenido.cursor;
        // En modo copiar el cursor es el de la persona y siempre se ve.
        let copiando = contenido.mode.contains(TermMode::VI);
        let ver_cursor = copiando
            || (contenido.mode.contains(TermMode::SHOW_CURSOR)
                && cursor.shape != CursorShape::Hidden
                && corrido == 0);
        let forma = if copiando {
            CursorShape::Block
        } else {
            cursor.shape
        };
        for celda in contenido.display_iter {
            let f = celda.cell.flags;
            if f.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
                continue;
            }
            let fila = celda.point.line.0 + corrido;
            if fila < 0 {
                continue;
            }
            let x = zona.x + celda.point.column.0 as u32 * letra.ancho;
            let y = zona.y + fila as u32 * letra.alto;
            let ancho_celda = letra.ancho * if f.contains(Flags::WIDE_CHAR) { 2 } else { 1 };

            let mut color = celda.cell.fg;
            if f.contains(Flags::BOLD) {
                // La negrita usa la versión clara de los ocho primeros colores.
                if let Color::Named(n) = color {
                    if (n as usize) < 8 {
                        color = Color::Indexed(n as u8 + 8);
                    }
                }
            }
            let mut frente = tema.resolver(color, contenido.colors);
            let mut fondo = tema.resolver(celda.cell.bg, contenido.colors);
            if f.contains(Flags::DIM) {
                frente = mezclar(frente, fondo, 170);
            }
            if f.contains(Flags::INVERSE) {
                std::mem::swap(&mut frente, &mut fondo);
            }
            if contenido
                .selection
                .is_some_and(|s| s.contains(celda.point))
            {
                std::mem::swap(&mut frente, &mut fondo);
            }
            let bajo_cursor = ver_cursor && celda.point == cursor.point;
            if bajo_cursor && con_foco && forma == CursorShape::Block {
                fondo = tema.resolver(Color::Named(NamedColor::Cursor), contenido.colors);
                frente = tema.fondo;
            }
            if fondo != tema.fondo {
                imagen.rellenar(x, y, ancho_celda, letra.alto, fondo);
            }

            let c = celda.cell.c;
            if c != ' ' && c != '\t' && !f.contains(Flags::HIDDEN) {
                imagen.glifo(letra, c, f.contains(Flags::BOLD), x, y, frente);
            }
            if f.intersects(Flags::ALL_UNDERLINES) {
                imagen.rellenar(x, y + letra.alto.saturating_sub(2), ancho_celda, 1, frente);
            }
            if f.contains(Flags::STRIKEOUT) {
                imagen.rellenar(x, y + letra.alto / 2, ancho_celda, 1, frente);
            }
            if bajo_cursor {
                let cc = tema.resolver(Color::Named(NamedColor::Cursor), contenido.colors);
                let (w, h) = (letra.ancho, letra.alto);
                if !con_foco {
                    imagen.rellenar(x, y, w, 1, cc);
                    imagen.rellenar(x, y + h - 1, w, 1, cc);
                    imagen.rellenar(x, y, 1, h, cc);
                    imagen.rellenar(x + w - 1, y, 1, h, cc);
                } else if forma == CursorShape::Beam {
                    imagen.rellenar(x, y, 2, h, cc);
                } else if forma == CursorShape::Underline {
                    imagen.rellenar(x, y + h - 2, w, 2, cc);
                }
            }
        }
    }
}
