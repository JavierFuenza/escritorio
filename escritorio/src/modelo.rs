//! Estado del escritorio y lo que hace cada orden. No toca la pantalla ni el teclado.

use arbol::{Escritorios, Lado, Modo, Rect};
use config::Config;
use rapida::Rapida;

/// Alto de la barra de arriba y de la franja de títulos.
pub const BARRA: u32 = 20;

pub struct Modelo {
    pub escritorios: Escritorios,
    pub config: Config,
    pub rapida: Rapida,
    pub completa: bool,
    pub salir: bool,
    /// Mensaje corto para la barra.
    pub aviso: String,
    /// Ventanas recién abiertas y cerradas, para crear y soltar sus programas.
    pub nuevas: Vec<u32>,
    pub cerradas: Vec<u32>,
    siguiente: u32,
    ancho: u32,
    alto: u32,
}

impl Modelo {
    pub fn nuevo(config: Config, ancho: u32, alto: u32) -> Self {
        Modelo {
            escritorios: Escritorios::default(),
            config,
            rapida: Rapida::default(),
            completa: false,
            salir: false,
            aviso: String::new(),
            nuevas: Vec::new(),
            cerradas: Vec::new(),
            siguiente: 1,
            ancho,
            alto,
        }
    }

    /// Ejecuta el atajo `combinacion`, si existe. Devuelve `true` si existía.
    pub fn atajo(&mut self, combinacion: &str) -> bool {
        let Some(orden) = self.config.atajos.get(combinacion).cloned() else {
            return false;
        };
        self.orden(&orden);
        true
    }

    pub fn orden(&mut self, orden: &str) {
        self.aviso.clear();
        let p: Vec<&str> = orden.split_whitespace().collect();
        match p.as_slice() {
            ["exec", "terminal"] => self.abrir(),
            ["kill"] => self.cerrar(),
            ["focus", l] if lado(l).is_some() => {
                if let Some(l) = lado(l) {
                    self.escritorios.arbol().enfocar(l);
                }
            }
            ["move", l] if lado(l).is_some() => {
                if let Some(l) = lado(l) {
                    self.escritorios.arbol().mover(l);
                }
            }
            ["workspace", "number", n] => {
                if let Ok(n) = n.parse() {
                    self.escritorios.ir(n);
                    self.completa = false;
                }
            }
            ["move", "container", "to", "workspace", "number", n] => {
                if let Ok(n) = n.parse() {
                    self.escritorios.llevar(n);
                }
            }
            ["splith"] => self.escritorios.arbol().dividir(Modo::Horizontal),
            ["splitv"] => self.escritorios.arbol().dividir(Modo::Vertical),
            ["layout", "tabbed"] => self.escritorios.arbol().cambiar_modo(Modo::Pestanas),
            ["layout", "stacking"] => self.escritorios.arbol().cambiar_modo(Modo::Apilado),
            ["layout", "toggle", "split"] => self.escritorios.arbol().alternar_division(),
            ["fullscreen", "toggle"] => self.completa = !self.completa,
            ["move", "scratchpad"] => self.guardar(),
            ["scratchpad", "show"] => {
                self.rapida.alternar();
            }
            ["exit"] => self.salir = true,
            _ => self.aviso = format!("todavía no: {orden}"),
        }
    }

    fn abrir(&mut self) {
        let id = self.siguiente;
        let arbol = self.escritorios.arbol();
        let lleno = !arbol.agregar(id);
        if lleno {
            self.aviso = "no caben más ventanas".into();
            return;
        }
        if self.config.pestanas && self.escritorios.arbol().ventanas().len() == 1 {
            self.escritorios.arbol().cambiar_modo(Modo::Pestanas);
        }
        self.nuevas.push(id);
        self.siguiente = self.siguiente.wrapping_add(1);
    }

    fn cerrar(&mut self) {
        if let Some(id) = self.rapida.visible_id() {
            self.rapida.cerrada(id);
            self.cerradas.push(id);
        } else if let Some(id) = self.escritorios.arbol().foco() {
            self.escritorios.arbol().quitar(id);
            self.cerradas.push(id);
        }
    }

    /// El programa de la ventana `id` terminó: se quita de donde esté.
    pub fn terminada(&mut self, id: u32) {
        self.rapida.cerrada(id);
        let actual = self.escritorios.actual();
        for n in self.escritorios.ocupados() {
            self.escritorios.ir(n);
            self.escritorios.arbol().quitar(id);
        }
        self.escritorios.ir(actual);
        self.cerradas.push(id);
    }

    /// La ventana que recibe lo que se escribe.
    pub fn activa(&mut self) -> Option<u32> {
        match self.rapida.visible_id() {
            Some(id) => Some(id),
            None => self.escritorios.arbol().foco(),
        }
    }

    fn guardar(&mut self) {
        if let Some(id) = self.escritorios.arbol().foco() {
            if self.rapida.guardar(id) {
                self.escritorios.arbol().quitar(id);
            } else {
                self.aviso = "ya hay una ventana guardada".into();
            }
        }
    }

    /// Área para las ventanas, bajo la barra.
    pub fn area(&self) -> Rect {
        Rect {
            x: 0,
            y: BARRA.min(self.alto),
            ancho: self.ancho,
            alto: self.alto.saturating_sub(BARRA),
        }
    }

    /// Ventanas que se ven en el escritorio actual, con su lugar.
    pub fn posiciones(&mut self) -> Vec<(u32, Rect)> {
        let area = self.area();
        let (espacio, completa) = (self.config.espacio, self.completa);
        let arbol = self.escritorios.arbol();
        match arbol.foco() {
            Some(f) if completa => vec![(f, area)],
            _ => arbol.posiciones(area, espacio, BARRA),
        }
    }
}

fn lado(s: &str) -> Option<Lado> {
    match s {
        "left" => Some(Lado::Izquierda),
        "right" => Some(Lado::Derecha),
        "up" => Some(Lado::Arriba),
        "down" => Some(Lado::Abajo),
        _ => None,
    }
}
