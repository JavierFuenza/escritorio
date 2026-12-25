//! Modo copiar: moverse por la pantalla y el historial con el teclado, marcar,
//! copiar y buscar. Mientras está abierto, las teclas no llegan al programa.

use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Boundary, Direction, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::search::{Match, RegexSearch};
use alacritty_terminal::term::TermMode;
use alacritty_terminal::vi_mode::ViMotion;

use crate::entrada::{Modificadores, Tecla};
use crate::Terminal;

/// Largo máximo de lo que se busca.
const LARGO: usize = 200;

#[derive(Default)]
pub(crate) struct Busqueda {
    texto: String,
    hallado: Option<Match>,
    /// Desde dónde se busca mientras se escribe.
    origen: Point,
}

impl Terminal {
    pub fn copiando(&self) -> bool {
        self.modo().contains(TermMode::VI)
    }

    pub fn abrir_copia(&mut self) {
        if !self.copiando() {
            self.term.toggle_vi_mode();
        }
    }

    pub fn abrir_busqueda(&mut self) {
        self.abrir_copia();
        // Parte desde la última línea que se ve, hacia atrás.
        let corrido = self.term.grid().display_offset() as i32;
        let abajo = self.term.screen_lines() as i32 - 1 - corrido;
        let origen = Point::new(abajo.into(), self.term.last_column());
        self.term.selection = None;
        self.marca = None;
        self.busqueda = Some(Busqueda {
            origen,
            ..Busqueda::default()
        });
    }

    fn cerrar_copia(&mut self) {
        self.busqueda = None;
        self.marca = None;
        self.term.selection = None;
        if self.copiando() {
            self.term.toggle_vi_mode();
        }
        self.term.scroll_display(Scroll::Bottom);
    }

    /// Texto corto para la barra mientras se copia o se busca.
    pub fn estado_copia(&self) -> Option<String> {
        if !self.copiando() {
            return None;
        }
        Some(match &self.busqueda {
            Some(b) if !b.texto.is_empty() && b.hallado.is_none() => {
                format!("buscar: {}  (no está)", b.texto)
            }
            Some(b) => format!("buscar: {}  Intro: antes, Tab: copiar, Esc: salir", b.texto),
            None => "copiar: v marca, Intro copia, / busca, Esc sale".into(),
        })
    }

    /// Una tecla en modo copiar. Devuelve el texto copiado, si lo hubo.
    pub fn tecla_copia(&mut self, tecla: Tecla, m: Modificadores) -> Option<String> {
        if self.busqueda.is_some() {
            self.tecla_busqueda(tecla, m);
            return None;
        }
        let movimiento = match tecla {
            Tecla::Arriba | Tecla::Letra('k') => ViMotion::Up,
            Tecla::Abajo | Tecla::Letra('j') => ViMotion::Down,
            Tecla::Izquierda | Tecla::Letra('h') => ViMotion::Left,
            Tecla::Derecha | Tecla::Letra('l') => ViMotion::Right,
            Tecla::Inicio | Tecla::Letra('0') => ViMotion::First,
            Tecla::Fin | Tecla::Letra('$') => ViMotion::Last,
            Tecla::Letra('w') => ViMotion::WordRight,
            Tecla::Letra('b') => ViMotion::WordLeft,
            Tecla::Escape | Tecla::Letra('q') => {
                self.cerrar_copia();
                return None;
            }
            Tecla::Letra('v') => {
                self.marcar(SelectionType::Simple);
                return None;
            }
            Tecla::Letra('V') => {
                self.marcar(SelectionType::Lines);
                return None;
            }
            Tecla::Letra('/') => {
                self.abrir_busqueda();
                return None;
            }
            Tecla::Intro | Tecla::Letra('y') => {
                let copiado = self.term.selection_to_string().filter(|s| !s.is_empty());
                self.cerrar_copia();
                return copiado;
            }
            Tecla::RePag => {
                self.pagina(true);
                return None;
            }
            Tecla::AvPag => {
                self.pagina(false);
                return None;
            }
            Tecla::Letra('g') => {
                let arriba = Point::new(self.term.topmost_line(), 0.into());
                self.term.vi_goto_point(arriba);
                self.extender();
                return None;
            }
            Tecla::Letra('G') => {
                let abajo = Point::new(self.term.bottommost_line(), 0.into());
                self.term.vi_goto_point(abajo);
                self.extender();
                return None;
            }
            _ => return None,
        };
        self.term.vi_motion(movimiento);
        self.extender();
        None
    }

    fn pagina(&mut self, atras: bool) {
        self.historial(atras);
        self.extender();
    }

    fn marcar(&mut self, tipo: SelectionType) {
        if self.marca == Some(tipo) {
            self.marca = None;
            self.term.selection = None;
            return;
        }
        let aqui = self.term.vi_mode_cursor.point;
        let mut s = Selection::new(tipo, aqui, Side::Left);
        s.update(aqui, Side::Right);
        s.include_all();
        self.term.selection = Some(s);
        self.marca = Some(tipo);
    }

    /// Lleva el final de lo marcado hasta el cursor. Lo hallado por la búsqueda
    /// se desmarca al moverse.
    fn extender(&mut self) {
        if self.marca.is_none() {
            self.term.selection = None;
            return;
        }
        let aqui = self.term.vi_mode_cursor.point;
        if let Some(s) = &mut self.term.selection {
            s.update(aqui, Side::Right);
            s.include_all();
        }
    }

    fn tecla_busqueda(&mut self, tecla: Tecla, m: Modificadores) {
        let Some(mut b) = self.busqueda.take() else {
            return;
        };
        match tecla {
            Tecla::Escape => {
                self.cerrar_copia();
                return;
            }
            // Deja el cursor en lo hallado, ya marcado, para copiarlo o seguir.
            Tecla::Tabulador => return,
            Tecla::Intro => {
                if let Some(h) = &b.hallado {
                    let (desde, direccion) = if m.shift {
                        (
                            h.end().add(&self.term, Boundary::None, 1),
                            Direction::Right,
                        )
                    } else {
                        (
                            h.start().sub(&self.term, Boundary::None, 1),
                            Direction::Left,
                        )
                    };
                    b.hallado = self.hallar(&b.texto, desde, direccion);
                }
            }
            Tecla::Retroceso => {
                b.texto.pop();
                b.hallado = self.hallar(&b.texto, b.origen, Direction::Left);
            }
            Tecla::Letra(c) if !m.control && !m.alt && b.texto.len() < LARGO => {
                b.texto.push(c);
                b.hallado = self.hallar(&b.texto, b.origen, Direction::Left);
            }
            _ => {}
        }
        self.busqueda = Some(b);
    }

    /// Busca el texto tal cual (sin distinguir mayúsculas si va en minúsculas)
    /// y, si está, lo marca y lo deja a la vista.
    fn hallar(&mut self, texto: &str, desde: Point, direccion: Direction) -> Option<Match> {
        self.term.selection = None;
        if texto.is_empty() {
            return None;
        }
        let literal: String = texto
            .chars()
            .flat_map(|c| {
                let especial = "\\.+*?()|[]{}^$#&-~".contains(c);
                especial.then_some('\\').into_iter().chain([c])
            })
            .collect();
        let mut regex = RegexSearch::new(&literal).ok()?;
        let hallado = self
            .term
            .search_next(&mut regex, desde, direccion, Side::Left, None)?;
        self.term.vi_goto_point(*hallado.start());
        let mut s = Selection::new(SelectionType::Simple, *hallado.start(), Side::Left);
        s.update(*hallado.end(), Side::Right);
        self.term.selection = Some(s);
        Some(hallado)
    }
}
