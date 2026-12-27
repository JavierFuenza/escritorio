//! Lo que muestra la barra: batería, red y servidor.
//!
//! La batería sale de `/sys`. La red la escribe el servicio de red en
//! `run/murta/red` (formato de `estado_red`, del repositorio `sistema`) y el
//! servidor lo escribe el panel en `run/murta/servidor`:
//!
//! ```text
//! version=1
//! estado=ok | caido | viejo
//! minutos=12        (solo con `viejo`: hace cuánto se supo)
//! ```

use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bateria {
    pub carga: u8,
    pub cargando: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Red {
    Ninguna,
    Cable,
    /// Barras de señal, de 1 a 3.
    Wifi(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Servidor {
    Bien,
    Caido,
    /// Último estado conocido, de hace estos minutos.
    Viejo(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Estado {
    /// `None` si el equipo no informa una batería.
    pub bateria: Option<Bateria>,
    pub red: Red,
    /// `None` si todavía no se sabe nada del servidor.
    pub servidor: Option<Servidor>,
}

impl Default for Estado {
    fn default() -> Self {
        Estado {
            bateria: None,
            red: Red::Ninguna,
            servidor: None,
        }
    }
}

/// Lee un archivo corto; lo que pase de 1 KiB se ignora.
fn corto(ruta: &Path) -> Option<String> {
    let mut s = String::new();
    std::fs::File::open(ruta)
        .ok()?
        .take(1024)
        .read_to_string(&mut s)
        .ok()?;
    Some(s)
}

fn bateria(raiz: &Path) -> Option<Bateria> {
    let fuentes = std::fs::read_dir(raiz.join("sys/class/power_supply")).ok()?;
    fuentes.flatten().find_map(|f| {
        let dir = f.path();
        if corto(&dir.join("type"))?.trim() != "Battery" {
            return None;
        }
        let carga: u8 = corto(&dir.join("capacity"))?.trim().parse().ok()?;
        let cargando = corto(&dir.join("status")).is_some_and(|s| s.trim() == "Charging");
        Some(Bateria {
            carga: carga.min(100),
            cargando,
        })
    })
}

fn red(raiz: &Path) -> Red {
    let leido = corto(&raiz.join("run/murta/red")).map(|t| estado_red::leer(&t));
    match leido {
        Some(Ok(estado_red::Estado::Cable)) => Red::Cable,
        Some(Ok(estado_red::Estado::Wifi { senal, .. })) => Red::Wifi(match senal {
            0..=33 => 1,
            34..=66 => 2,
            _ => 3,
        }),
        _ => Red::Ninguna,
    }
}

fn servidor(raiz: &Path) -> Option<Servidor> {
    let texto = corto(&raiz.join("run/murta/servidor"))?;
    let valor = |clave: &str| {
        texto
            .lines()
            .filter_map(|l| l.split_once('='))
            .find_map(|(c, v)| (c == clave).then_some(v))
    };
    if valor("version")? != "1" {
        return None;
    }
    match valor("estado")? {
        "ok" => Some(Servidor::Bien),
        "caido" => Some(Servidor::Caido),
        "viejo" => valor("minutos")?.parse().ok().map(Servidor::Viejo),
        _ => None,
    }
}

/// Lee el estado; `raiz` es `/`, salvo en las pruebas.
pub fn leer(raiz: &Path) -> Estado {
    Estado {
        bateria: bateria(raiz),
        red: red(raiz),
        servidor: servidor(raiz),
    }
}
