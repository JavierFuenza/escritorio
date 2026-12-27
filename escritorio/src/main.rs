//! Programa del escritorio: dibuja con DRM/KMS y lee el teclado de /dev/input.

mod pantalla;
mod ventanas;

use std::fs::File;
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use escritorio::barra::Reloj;
use escritorio::bloqueo::{self, Bloqueo};
use escritorio::estado;
use escritorio::modelo::Modelo;
use escritorio::pintura::{dibujar, Lienzo};
use escritorio::portada::{self, Portada};
use escritorio::teclas::{Distribucion, Teclas};
use terminal::letra::{Letra, TAMANO};
use ventanas::Ventanas;

const POR_DEFECTO: &str = include_str!("../../config/por_defecto.conf");
const EV_KEY: u16 = 1;
const EVIOCGRAB: u32 = 0x4004_4590;
/// El resumen de la contraseña. Sin este archivo no se pide.
const CLAVE: &str = "/etc/murta/clave";

/// `None` si no hay contraseña puesta. Si el archivo está pero no se puede
/// leer, la pantalla queda cerrada.
fn bloqueo() -> Option<Bloqueo> {
    match std::fs::read_to_string(CLAVE) {
        Ok(resumen) => Some(Bloqueo::nuevo(&resumen)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(_) => Some(Bloqueo::nuevo("")),
    }
}

/// `escritorio --clave`: lee una contraseña y escribe el resumen para `CLAVE`.
fn crear_clave() -> io::Result<()> {
    let mut linea = String::new();
    io::stdin().read_line(&mut linea)?;
    let clave = linea.trim_end_matches(['\r', '\n']);
    if clave.is_empty() {
        return Err(io::Error::other("la contraseña no puede estar vacía"));
    }
    let mut sal = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut sal)?;
    let resumen = bloqueo::resumir(clave.as_bytes(), &sal)
        .ok_or_else(|| io::Error::other("no se pudo resumir la contraseña"))?;
    println!("{resumen}");
    Ok(())
}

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

const DIAS: [&str; 7] = ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"];
const MESES: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

fn reloj() -> Reloj {
    // SAFETY: `time` acepta un puntero nulo y `localtime_r` escribe en `partes`.
    unsafe {
        let ahora = libc::time(std::ptr::null_mut());
        let mut partes: libc::tm = std::mem::zeroed();
        libc::localtime_r(&ahora, &mut partes);
        let dia = DIAS.get(partes.tm_wday as usize).unwrap_or(&"");
        let mes = MESES.get(partes.tm_mon as usize).unwrap_or(&"");
        Reloj {
            fecha: format!("{dia} {} {mes}", partes.tm_mday),
            hora: format!("{:02}:{:02}", partes.tm_hour, partes.tm_min),
        }
    }
}

fn teclados() -> Vec<File> {
    (0..32)
        .filter_map(|i| {
            let f = std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(format!("/dev/input/event{i}"))
                .ok()?;
            // Las teclas son solo del escritorio: que la consola de texto no
            // reciba también la contraseña.
            // SAFETY: `EVIOCGRAB` recibe un entero.
            unsafe { libc::ioctl(f.as_raw_fd(), EVIOCGRAB as _, 1) };
            Some(f)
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
    let mut cerrado = bloqueo();
    let mut entradas = teclados();
    if entradas.is_empty() {
        return Err(io::Error::other("no hay teclado que se pueda leer"));
    }

    let mut pintar = true;
    let mut ultima_hora = String::new();
    let mut estado = estado::leer(Path::new("/"));
    let mut visto = Instant::now();
    let mut mostraba_error = false;
    while !modelo.salir {
        pintar |= ventanas.sincronizar(&mut modelo, &letra);
        let ahora = reloj();
        // Batería, red y servidor se miran una vez por segundo.
        if visto.elapsed() >= Duration::from_secs(1) {
            visto = Instant::now();
            let nuevo = estado::leer(Path::new("/"));
            pintar |= nuevo != estado;
            estado = nuevo;
        }
        let error = cerrado
            .as_ref()
            .is_some_and(|b| b.esperando(Instant::now()));
        pintar |= error != mostraba_error;
        mostraba_error = error;
        if pintar || ahora.hora != ultima_hora {
            if let Some(b) = &cerrado {
                let p = Portada {
                    largo: b.largo(),
                    error,
                    mayusculas: teclas.bloqueo_de_mayusculas(),
                };
                portada::dibujar(&mut lienzo, &mut letra, &p, &estado, &ahora);
            } else {
                // El aviso del modo copiar ocupa la barra solo mientras dura.
                let aviso = modelo.aviso.clone();
                if let Some(texto) = ventanas.estado(&mut modelo) {
                    modelo.aviso = texto;
                }
                dibujar(
                    &mut lienzo,
                    &mut modelo,
                    &mut letra,
                    &mut ventanas,
                    &estado,
                    &ahora,
                );
                modelo.aviso = aviso;
            }
            pantalla.mostrar(&lienzo)?;
            ultima_hora = ahora.hora;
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
                // Con la pantalla cerrada no hay atajos: solo la contraseña.
                if let Some(b) = &mut cerrado {
                    let mut abre = false;
                    // Un atajo no escribe nada en la contraseña.
                    if !combinacion.is_some_and(|c| c.starts_with("Mod4+")) {
                        for (tecla, m) in teclas.escribir(codigo) {
                            if !m.control && !m.alt {
                                abre |= b.tecla(tecla, Instant::now());
                            }
                        }
                    }
                    if abre {
                        cerrado = None;
                    }
                    pintar = true;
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
    if std::env::args().nth(1).as_deref() == Some("--clave") {
        if let Err(e) = crear_clave() {
            eprintln!("escritorio: {e}");
            std::process::exit(1);
        }
        return;
    }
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
