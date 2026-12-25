//! Programa del escritorio: dibuja con DRM/KMS y lee el teclado de /dev/input.

mod pantalla;
mod ventanas;

use std::fs::File;
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;

use escritorio::modelo::Modelo;
use escritorio::pintura::{dibujar, Lienzo};
use escritorio::teclas::{Distribucion, Teclas};
use terminal::letra::{Letra, TAMANO};
use ventanas::Ventanas;

const POR_DEFECTO: &str = include_str!("../../config/por_defecto.conf");
const EV_KEY: u16 = 1;

/// Si corre como primer programa del equipo virtual, monta lo que necesita.
fn preparar_como_init() {
    for (tipo, donde) in [
        (c"devtmpfs", c"/dev"),
        (c"proc", c"/proc"),
        (c"sysfs", c"/sys"),
        (c"devpts", c"/dev/pts"),
        (c"tmpfs", c"/tmp"),
    ] {
        // SAFETY: cadenas terminadas en cero y sin datos extra.
        unsafe {
            libc::mkdir(donde.as_ptr(), 0o755);
            libc::mount(tipo.as_ptr(), donde.as_ptr(), tipo.as_ptr(), 0, std::ptr::null());
        }
    }
}

fn hora() -> String {
    // SAFETY: `time` acepta un puntero nulo y `localtime_r` escribe en `partes`.
    unsafe {
        let ahora = libc::time(std::ptr::null_mut());
        let mut partes: libc::tm = std::mem::zeroed();
        libc::localtime_r(&ahora, &mut partes);
        format!("{:02}:{:02}", partes.tm_hour, partes.tm_min)
    }
}

fn teclados() -> Vec<File> {
    (0..32)
        .filter_map(|i| {
            std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(format!("/dev/input/event{i}"))
                .ok()
        })
        .collect()
}

/// Lee los eventos pendientes: (código, valor) de cada tecla.
fn leer_teclas(f: &mut File) -> Vec<(u16, i32)> {
    let largo = std::mem::size_of::<libc::input_event>();
    let mut datos = vec![0u8; largo * 64];
    let Ok(n) = f.read(&mut datos) else {
        return Vec::new();
    };
    datos[..n]
        .chunks_exact(largo)
        .filter_map(|e| {
            // Los últimos 8 bytes son tipo (u16), código (u16) y valor (i32).
            let c = &e[largo - 8..];
            let tipo = u16::from_ne_bytes([c[0], c[1]]);
            let codigo = u16::from_ne_bytes([c[2], c[3]]);
            let valor = i32::from_ne_bytes([c[4], c[5], c[6], c[7]]);
            (tipo == EV_KEY).then_some((codigo, valor))
        })
        .collect()
}

/// El entorno que un primer programa no recibe de nadie.
fn entorno_de_init() {
    std::env::set_var("PATH", "/usr/sbin:/usr/bin:/sbin:/bin");
    std::env::set_var("HOME", "/root");
}

fn correr() -> io::Result<()> {
    let linea = std::fs::read_to_string("/proc/cmdline").unwrap_or_default();
    let ruta = std::env::args().nth(1);
    let texto = match &ruta {
        Some(r) => std::fs::read_to_string(r)?,
        None => POR_DEFECTO.to_string(),
    };
    let (mut config, avisos) = config::leer(&texto)
        .map_err(|_| io::Error::other("el archivo de configuración es demasiado grande"))?;
    if config.borde == 0 {
        config.borde = 2;
    }
    if config.espacio == 0 {
        config.espacio = 4;
    }

    let mut pantalla = pantalla::Pantalla::abrir()?;
    let (ancho, alto) = pantalla.tamano();
    let mut modelo = Modelo::nuevo(config, ancho, alto);
    if let Some(a) = avisos.first() {
        modelo.aviso = format!("configuración, línea {}: no se entiende", a.linea);
    }
    let mut lienzo = Lienzo::nuevo(ancho, alto);
    let mut teclas = Teclas::default();
    teclas.alt_como_mod = linea.split_whitespace().any(|p| p == "murta.mod=alt");
    if linea.split_whitespace().any(|p| p == "murta.teclado=us") {
        teclas.distribucion = Distribucion::Estadounidense;
    }
    let mut letra = Letra::nueva(TAMANO);
    let mut ventanas = Ventanas::default();
    let mut entradas = teclados();
    if entradas.is_empty() {
        return Err(io::Error::other("no hay teclado que se pueda leer"));
    }

    let mut pintar = true;
    let mut ultima_hora = String::new();
    while !modelo.salir {
        pintar |= ventanas.sincronizar(&mut modelo, &letra);
        let ahora = hora();
        if pintar || ahora != ultima_hora {
            // El aviso del modo copiar ocupa la barra solo mientras dura.
            let aviso = modelo.aviso.clone();
            if let Some(estado) = ventanas.estado(&mut modelo) {
                modelo.aviso = estado;
            }
            dibujar(&mut lienzo, &mut modelo, &mut letra, &mut ventanas, &ahora);
            modelo.aviso = aviso;
            pantalla.mostrar(&lienzo)?;
            ultima_hora = ahora;
            pintar = false;
        }
        let mut espera: Vec<libc::pollfd> = entradas
            .iter()
            .map(|f| libc::pollfd { fd: f.as_raw_fd(), events: libc::POLLIN, revents: 0 })
            .chain(ventanas.esperas())
            .collect();
        // Despierta con una tecla, con texto nuevo o cada segundo, para la hora.
        // SAFETY: `espera` es un arreglo válido del largo indicado.
        unsafe { libc::poll(espera.as_mut_ptr(), espera.len() as libc::nfds_t, 1000) };
        for (f, p) in entradas.iter_mut().zip(&espera) {
            if p.revents & libc::POLLIN == 0 {
                continue;
            }
            for (codigo, valor) in leer_teclas(f) {
                let combinacion = teclas.evento(codigo, valor);
                if valor == 0 {
                    continue;
                }
                if let Some(c) = &combinacion {
                    if modelo.atajo(c) {
                        pintar = true;
                        continue;
                    }
                    match c.as_str() {
                        _ if c.starts_with("Mod4+") && !teclas.alt_como_mod => {}
                        "Ctrl+plus" => letra = Letra::nueva(letra.tamano + 1),
                        "Ctrl+minus" => letra = Letra::nueva(letra.tamano - 1),
                        "Ctrl+Shift+v" => ventanas.pegar(&mut modelo),
                        "Ctrl+Shift+space" => ventanas.copiar(&mut modelo),
                        "Ctrl+Shift+f" => ventanas.buscar(&mut modelo),
                        "Shift+Prior" => ventanas.historial(&mut modelo, true),
                        "Shift+Next" => ventanas.historial(&mut modelo, false),
                        _ => ventanas.teclear(&mut modelo, teclas.escribir(codigo)),
                    }
                } else {
                    ventanas.teclear(&mut modelo, teclas.escribir(codigo));
                }
                pintar = true;
            }
        }
        pintar |= ventanas.leer(&mut modelo);
        // Recoge los procesos terminados (como primer programa, también los ajenos).
        // SAFETY: `waitpid` admite un puntero nulo.
        while unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG) } > 0 {}
    }
    Ok(())
}

fn main() {
    let es_init = std::process::id() == 1;
    if es_init {
        preparar_como_init();
        entorno_de_init();
    }
    let resultado = correr();
    if let Err(e) = &resultado {
        eprintln!("escritorio: {e}");
    }
    if es_init {
        std::thread::sleep(std::time::Duration::from_secs(if resultado.is_ok() { 0 } else { 30 }));
        // SAFETY: apaga el equipo virtual; no hay discos montados.
        unsafe { libc::reboot(libc::RB_POWER_OFF) };
    }
    std::process::exit(i32::from(resultado.is_err()));
}
