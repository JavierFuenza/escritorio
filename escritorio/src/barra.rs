//! La barra de arriba: escritorios, aviso y, a la derecha, servidor, red,
//! batería, fecha y hora.

use arbol::Rect;
use terminal::letra::Letra;

use crate::estado::{Estado, Red, Servidor};
use crate::modelo::{Modelo, BARRA};
use crate::pintura::{Lienzo, AVISO, FONDO, FRANJA, FRUTO, MAL, TENUE, TEXTO};

#[derive(Debug, Clone, Default)]
pub struct Reloj {
    /// Por ejemplo `vie 25 dic`.
    pub fecha: String,
    /// Por ejemplo `22:15`.
    pub hora: String,
}

/// Separación entre los datos de la derecha.
const HUECO: u32 = 18;

fn ancho_texto(letra: &Letra, s: &str) -> u32 {
    s.chars().count() as u32 * letra.ancho
}

fn caja(l: &mut Lienzo, x: u32, y: u32, ancho: u32, alto: u32, color: u32) {
    l.rellenar(Rect { x, y, ancho, alto }, color);
}

fn marco(l: &mut Lienzo, x: u32, y: u32, ancho: u32, alto: u32, color: u32) {
    caja(l, x, y, ancho, 1, color);
    caja(l, x, y + alto - 1, ancho, 1, color);
    caja(l, x, y, 1, alto, color);
    caja(l, x + ancho - 1, y, 1, alto, color);
}

fn icono_servidor(l: &mut Lienzo, x: u32, color: u32) {
    for y in [4, 11] {
        marco(l, x, y, 16, 6, color);
        caja(l, x + 3, y + 3, 1, 1, color);
    }
}

fn icono_red(l: &mut Lienzo, x: u32, red: Red, color: u32) {
    if red == Red::Cable {
        // Un enchufe.
        caja(l, x + 4, 4, 2, 4, color);
        caja(l, x + 10, 4, 2, 4, color);
        caja(l, x + 2, 8, 12, 5, color);
        caja(l, x + 7, 13, 2, 4, color);
        return;
    }
    let barras = match red {
        Red::Wifi(n) => u32::from(n),
        _ => 0,
    };
    for i in 0..3 {
        let (bx, by, alto) = (x + i * 6, 12 - i * 4, 5 + i * 4);
        if i < barras {
            caja(l, bx, by, 4, alto, color);
        } else {
            marco(l, bx, by, 4, alto, TENUE);
        }
    }
    if red == Red::Ninguna {
        // Tachado.
        for i in 0..13 {
            caja(l, x + i + 1, 4 + i, 2, 1, color);
        }
    }
}

fn icono_bateria(l: &mut Lienzo, x: u32, carga: u8, color: u32) {
    marco(l, x, 5, 17, 10, color);
    caja(l, x + 17, 8, 2, 4, color);
    let lleno = (u32::from(carga) * 13 / 100).max(1);
    caja(l, x + 2, 7, lleno, 6, color);
}

enum Icono {
    Ninguno,
    Servidor,
    Red(Red),
    Bateria(u8),
}

struct Dato {
    icono: Icono,
    texto: String,
    color: u32,
}

fn datos(estado: &Estado, reloj: &Reloj) -> Vec<Dato> {
    let mut v = Vec::new();
    if let Some(s) = estado.servidor {
        let (texto, color) = match s {
            Servidor::Bien => (String::new(), TEXTO),
            Servidor::Caido => ("caído".into(), MAL),
            Servidor::Viejo(m) if m < 60 => (format!("hace {m} min"), AVISO),
            Servidor::Viejo(m) if m < 48 * 60 => (format!("hace {} h", m / 60), AVISO),
            Servidor::Viejo(m) => (format!("hace {} d", m / (24 * 60)), AVISO),
        };
        v.push(Dato {
            icono: Icono::Servidor,
            texto,
            color,
        });
    }
    v.push(Dato {
        icono: Icono::Red(estado.red),
        texto: String::new(),
        color: if estado.red == Red::Ninguna {
            MAL
        } else {
            TEXTO
        },
    });
    if let Some(b) = estado.bateria {
        let color = if b.cargando {
            FRUTO
        } else if b.carga <= 15 {
            MAL
        } else {
            TEXTO
        };
        let mas = if b.cargando { "+" } else { "" };
        v.push(Dato {
            icono: Icono::Bateria(b.carga),
            texto: format!("{mas}{} %", b.carga),
            color,
        });
    }
    for (texto, color) in [(&reloj.fecha, TEXTO), (&reloj.hora, FRUTO)] {
        v.push(Dato {
            icono: Icono::Ninguno,
            texto: texto.clone(),
            color,
        });
    }
    v
}

fn ancho_dato(letra: &Letra, d: &Dato) -> u32 {
    let icono = match d.icono {
        Icono::Ninguno => return ancho_texto(letra, &d.texto),
        Icono::Servidor => 16,
        Icono::Red(_) => 17,
        Icono::Bateria(_) => 19,
    };
    if d.texto.is_empty() {
        icono
    } else {
        icono + 7 + ancho_texto(letra, &d.texto)
    }
}

pub fn dibujar(
    l: &mut Lienzo,
    m: &mut Modelo,
    letra: &mut Letra,
    estado: &Estado,
    reloj: &Reloj,
) {
    let todo = l.ancho;
    caja(l, 0, 0, todo, BARRA, FRANJA);

    let actual = m.escritorios.actual();
    let mut x = 4;
    for n in m.escritorios.ocupados() {
        if n == actual {
            caja(l, x, 0, 24, BARRA, FRUTO);
        }
        let color = if n == actual { FONDO } else { FRUTO };
        l.texto(letra, x + 7, 1, todo, &n.to_string(), color);
        x += 28;
    }

    let derecha = datos(estado, reloj);
    let ocupado: u32 = derecha.iter().map(|d| ancho_dato(letra, d)).sum::<u32>()
        + HUECO * derecha.len().saturating_sub(1) as u32;
    let mut dx = todo.saturating_sub(ocupado + 8);
    l.texto(letra, x + 16, 1, dx.saturating_sub(HUECO), &m.aviso, FRUTO);
    // En una pantalla muy angosta los datos no caben: se omiten.
    if dx < x {
        return;
    }
    for d in &derecha {
        let ancho = ancho_dato(letra, d);
        let mut tx = dx;
        match d.icono {
            Icono::Ninguno => {}
            Icono::Servidor => icono_servidor(l, dx, d.color),
            Icono::Red(r) => icono_red(l, dx, r, d.color),
            Icono::Bateria(c) => icono_bateria(l, dx, c, d.color),
        }
        if !matches!(d.icono, Icono::Ninguno) && !d.texto.is_empty() {
            tx = dx + ancho - ancho_texto(letra, &d.texto);
        }
        l.texto(letra, tx, 1, todo, &d.texto, d.color);
        dx += ancho + HUECO;
    }
}
