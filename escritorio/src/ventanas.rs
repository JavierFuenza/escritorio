//! Los programas que corren en las ventanas.

use std::collections::BTreeMap;
use std::process::Command;

use escritorio::modelo::Modelo;
use escritorio::pintura::{interior, Contenido, Lienzo};
use terminal::letra::Letra;
use terminal::pintura::{Zona, VERDE};
use terminal::{entrada, Aviso, Terminal};

#[derive(Default)]
pub struct Ventanas {
    terminales: BTreeMap<u32, Terminal>,
    portapapeles: String,
}

fn consola() -> Command {
    let programa = std::env::var("SHELL").unwrap_or_else(|_| {
        let bash = "/bin/bash";
        if std::path::Path::new(bash).exists() {
            bash.into()
        } else {
            "/bin/sh".into()
        }
    });
    let mut c = Command::new(programa);
    // Consola de entrada, para que lea /etc/profile.
    c.arg("-l");
    c.env("TERM", "xterm-256color").env("COLORTERM", "truecolor");
    if let Some(casa) = std::env::var_os("HOME") {
        c.current_dir(casa);
    }
    c
}

impl Ventanas {
    /// Abre y cierra programas según lo que cambió en el modelo.
    pub fn sincronizar(&mut self, m: &mut Modelo, letra: &Letra) -> bool {
        let mut cambio = false;
        for id in std::mem::take(&mut m.cerradas) {
            cambio |= self.terminales.remove(&id).is_some();
        }
        for id in std::mem::take(&mut m.nuevas) {
            // Medida provisoria hasta saber cuánto mide la ventana.
            let columnas = (m.area().ancho / letra.ancho) as u16;
            let filas = (m.area().alto / letra.alto) as u16;
            match Terminal::nueva(consola(), columnas, filas) {
                Ok(t) => {
                    self.terminales.insert(id, t);
                }
                Err(e) => {
                    m.terminada(id);
                    m.aviso = format!("no se pudo abrir la terminal: {e}");
                }
            }
            cambio = true;
        }
        // Ajusta cada ventana visible a su lugar.
        let mut visibles = m.posiciones();
        if let Some(id) = m.rapida.visible_id() {
            visibles.push((id, rapida::centrar(m.area())));
        }
        for (id, r) in visibles {
            if let Some(t) = self.terminales.get_mut(&id) {
                let z = interior(r, m.config.borde);
                t.cambiar_tamano((z.ancho / letra.ancho) as u16, (z.alto / letra.alto) as u16);
            }
        }
        cambio
    }

    /// Lo que hay que esperar con `poll` además del teclado.
    pub fn esperas(&self) -> impl Iterator<Item = libc::pollfd> + '_ {
        self.terminales.values().map(|t| libc::pollfd {
            fd: t.descriptor(),
            events: libc::POLLIN | if t.por_enviar() { libc::POLLOUT } else { 0 },
            revents: 0,
        })
    }

    /// Lee lo que escribieron los programas. Devuelve `true` si hay que pintar.
    pub fn leer(&mut self, m: &mut Modelo) -> bool {
        let mut pintar = false;
        let mut terminadas = Vec::new();
        for (&id, t) in &mut self.terminales {
            let mut listo = libc::pollfd {
                fd: t.descriptor(),
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: un solo elemento válido y sin esperar.
            if unsafe { libc::poll(&mut listo, 1, 0) } > 0 {
                if !t.leer() {
                    terminadas.push(id);
                }
                pintar = true;
            }
            t.vaciar();
            pintar |= t.revisar_plazo();
            for aviso in t.atender(|i| VERDE.rgb(i)) {
                match aviso {
                    Aviso::Campana => m.aviso = format!("la ventana {id} avisa"),
                    Aviso::Copiar(s) => self.portapapeles = s,
                }
                pintar = true;
            }
        }
        for id in terminadas {
            m.terminada(id);
        }
        pintar
    }

    fn activa(&mut self, m: &mut Modelo) -> Option<&mut Terminal> {
        let id = m.activa()?;
        self.terminales.get_mut(&id)
    }

    pub fn teclear(&mut self, m: &mut Modelo, teclas: Vec<(entrada::Tecla, entrada::Modificadores)>) {
        let mut copiado = None;
        if let Some(t) = self.activa(m) {
            for (tecla, mods) in teclas {
                if t.copiando() {
                    copiado = t.tecla_copia(tecla, mods).or(copiado);
                } else {
                    let datos = entrada::bytes(tecla, mods, t.modo());
                    t.teclear(&datos);
                }
            }
        }
        if let Some(s) = copiado {
            self.portapapeles = s;
            m.aviso = "copiado".into();
        }
    }

    pub fn copiar(&mut self, m: &mut Modelo) {
        if let Some(t) = self.activa(m) {
            t.abrir_copia();
        }
    }

    pub fn buscar(&mut self, m: &mut Modelo) {
        if let Some(t) = self.activa(m) {
            t.abrir_busqueda();
        }
    }

    /// El modo copiar de la ventana activa, para la barra.
    pub fn estado(&mut self, m: &mut Modelo) -> Option<String> {
        self.activa(m).and_then(|t| t.estado_copia())
    }

    pub fn pegar(&mut self, m: &mut Modelo) {
        let texto = self.portapapeles.clone();
        if let Some(t) = self.activa(m) {
            t.pegar(&texto);
        }
    }

    pub fn historial(&mut self, m: &mut Modelo, atras: bool) {
        if let Some(t) = self.activa(m) {
            t.historial(atras);
        }
    }
}

impl Contenido for Ventanas {
    fn pintar(
        &mut self,
        id: u32,
        lienzo: &mut Lienzo,
        zona: Zona,
        letra: &mut Letra,
        con_foco: bool,
    ) {
        if let Some(t) = self.terminales.get(&id) {
            t.pintar(&mut lienzo.puntos, lienzo.ancho, zona, letra, &VERDE, con_foco);
        }
    }
}
