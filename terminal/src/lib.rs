//! Una terminal: un programa en una pseudoterminal y lo que se ve de él.
//! La interpretación de las secuencias es de `alacritty_terminal`; aquí se
//! conectan el proceso, el teclado y el dibujo.

mod copiar;
pub mod entrada;
pub mod letra;
pub mod pintura;
pub mod pty;

use std::cell::RefCell;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::process::Command;
use std::rc::Rc;
use std::time::Instant;

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::term::{Config, TermMode};
use alacritty_terminal::vte::ansi::{Processor, Rgb};
use alacritty_terminal::Term;

pub(crate) struct Eventos(Rc<RefCell<Vec<Event>>>);

impl EventListener for Eventos {
    fn send_event(&self, evento: Event) {
        self.0.borrow_mut().push(evento);
    }
}

#[derive(Clone, Copy)]
struct Tamano {
    columnas: usize,
    filas: usize,
}

impl Dimensions for Tamano {
    fn total_lines(&self) -> usize {
        self.filas
    }
    fn screen_lines(&self) -> usize {
        self.filas
    }
    fn columns(&self) -> usize {
        self.columnas
    }
}

/// Lo que el programa pide hacia afuera.
#[derive(Debug, PartialEq, Eq)]
pub enum Aviso {
    Campana,
    Copiar(String),
}

pub struct Terminal {
    term: Term<Eventos>,
    lector: Processor,
    eventos: Rc<RefCell<Vec<Event>>>,
    maestro: File,
    hijo: std::process::Child,
    tamano: Tamano,
    busqueda: Option<copiar::Busqueda>,
    /// Tipo de marca que la persona empezó con `v` o `V`.
    marca: Option<alacritty_terminal::selection::SelectionType>,
    /// Lo que todavía no cabe en la pseudoterminal.
    pendiente: Vec<u8>,
}

impl Terminal {
    pub fn nueva(programa: Command, columnas: u16, filas: u16) -> io::Result<Self> {
        let tamano = Tamano {
            columnas: usize::from(columnas.max(2)),
            filas: usize::from(filas.max(1)),
        };
        let (maestro, hijo) = pty::abrir(programa, columnas.max(2), filas.max(1))?;
        let eventos = Rc::new(RefCell::new(Vec::new()));
        let config = Config {
            kitty_keyboard: true,
            ..Config::default()
        };
        let term = Term::new(config, &tamano, Eventos(eventos.clone()));
        Ok(Terminal {
            term,
            lector: Processor::new(),
            eventos,
            maestro,
            hijo,
            tamano,
            busqueda: None,
            marca: None,
            pendiente: Vec::new(),
        })
    }

    /// Descriptor para esperar con `poll`.
    pub fn descriptor(&self) -> RawFd {
        self.maestro.as_raw_fd()
    }

    /// Hay texto por enviar que no cupo.
    pub fn por_enviar(&self) -> bool {
        !self.pendiente.is_empty()
    }

    /// Lee lo que haya, hasta 64 KiB para no dejar esperando al teclado.
    /// Devuelve `false` cuando el programa terminó.
    pub fn leer(&mut self) -> bool {
        let mut datos = [0u8; 4096];
        for _ in 0..16 {
            match self.maestro.read(&mut datos) {
                Ok(0) => return false,
                Ok(n) => self.procesar(&datos[..n]),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => return false,
            }
        }
        true
    }

    /// Interpreta bytes como si vinieran del programa.
    pub fn procesar(&mut self, datos: &[u8]) {
        for &b in datos {
            self.lector.advance(&mut self.term, b);
        }
    }

    /// Muestra un dibujo sincronizado que nunca se cerró, pasado su plazo.
    pub fn revisar_plazo(&mut self) -> bool {
        let vencido = self
            .lector
            .sync_timeout()
            .sync_timeout()
            .is_some_and(|t| t <= Instant::now());
        if vencido {
            self.lector.stop_sync(&mut self.term);
        }
        vencido
    }

    /// Contesta las consultas del programa y devuelve lo demás.
    pub fn atender(&mut self, color: impl Fn(usize) -> Rgb) -> Vec<Aviso> {
        let eventos = std::mem::take(&mut *self.eventos.borrow_mut());
        let mut avisos = Vec::new();
        for evento in eventos {
            match evento {
                Event::PtyWrite(s) => self.enviar(s.as_bytes()),
                Event::ColorRequest(i, formato) => self.enviar(formato(color(i)).as_bytes()),
                Event::TextAreaSizeRequest(formato) => {
                    let t = WindowSize {
                        num_lines: self.tamano.filas as u16,
                        num_cols: self.tamano.columnas as u16,
                        cell_width: 0,
                        cell_height: 0,
                    };
                    self.enviar(formato(t).as_bytes());
                }
                Event::Bell => avisos.push(Aviso::Campana),
                Event::ClipboardStore(_, s) => avisos.push(Aviso::Copiar(s)),
                _ => {}
            }
        }
        avisos
    }

    /// Envía bytes al programa sin bloquear.
    pub fn enviar(&mut self, datos: &[u8]) {
        // Un programa que no lee no debe acumular memoria sin límite.
        if self.pendiente.len() + datos.len() <= 1 << 20 {
            self.pendiente.extend_from_slice(datos);
        }
        self.vaciar();
    }

    pub fn vaciar(&mut self) {
        while !self.pendiente.is_empty() {
            match self.maestro.write(&self.pendiente) {
                Ok(0) => break,
                Ok(n) => {
                    self.pendiente.drain(..n);
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
    }

    /// Lo que escribe la persona: vuelve al final del historial.
    pub fn teclear(&mut self, datos: &[u8]) {
        self.term.scroll_display(Scroll::Bottom);
        self.enviar(datos);
    }

    pub fn pegar(&mut self, texto: &str) {
        if self.modo().contains(TermMode::BRACKETED_PASTE) {
            let limpio = texto.replace('\x1b', "");
            self.teclear(format!("\x1b[200~{limpio}\x1b[201~").as_bytes());
        } else {
            self.teclear(texto.replace("\r\n", "\r").replace('\n', "\r").as_bytes());
        }
    }

    pub fn modo(&self) -> TermMode {
        *self.term.mode()
    }

    /// Avanza (`true`) o retrocede media pantalla en el historial.
    pub fn historial(&mut self, atras: bool) {
        let paso = (self.tamano.filas / 2).max(1) as i32;
        self.term
            .scroll_display(Scroll::Delta(if atras { paso } else { -paso }));
    }

    pub fn cambiar_tamano(&mut self, columnas: u16, filas: u16) {
        let nuevo = Tamano {
            columnas: usize::from(columnas.max(2)),
            filas: usize::from(filas.max(1)),
        };
        if nuevo.columnas == self.tamano.columnas && nuevo.filas == self.tamano.filas {
            return;
        }
        self.tamano = nuevo;
        self.term.resize(nuevo);
        pty::tamano(&self.maestro, columnas.max(2), filas.max(1));
    }

    /// Texto visible, una línea por fila. Para las pruebas.
    pub fn texto(&self) -> String {
        let mut filas = vec![String::new(); self.tamano.filas];
        let contenido = self.term.renderable_content();
        let corrido = contenido.display_offset as i32;
        for c in contenido.display_iter {
            let fila = (c.point.line.0 + corrido) as usize;
            if let Some(f) = filas.get_mut(fila) {
                f.push(c.cell.c);
            }
        }
        filas
            .iter()
            .map(|f| f.trim_end())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        // Cerrar la ventana cuelga la sesión, como en cualquier terminal.
        if let Ok(pid) = i32::try_from(self.hijo.id()) {
            if matches!(self.hijo.try_wait(), Ok(None)) {
                // SAFETY: señal al grupo del hijo, que todavía no fue recogido.
                unsafe { libc::kill(-pid, libc::SIGHUP) };
            }
        }
    }
}
