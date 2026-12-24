//! Lo que se envía al programa por cada tecla (xterm, y el protocolo de
//! teclado de kitty cuando el programa lo pide).

use alacritty_terminal::term::TermMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tecla {
    Letra(char),
    Intro,
    Retroceso,
    Tabulador,
    Escape,
    Arriba,
    Abajo,
    Izquierda,
    Derecha,
    Inicio,
    Fin,
    RePag,
    AvPag,
    Insertar,
    Suprimir,
    /// F1 a F12.
    Funcion(u8),
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Modificadores {
    pub shift: bool,
    pub alt: bool,
    pub control: bool,
}

impl Modificadores {
    fn numero(self) -> u8 {
        1 + u8::from(self.shift) + 2 * u8::from(self.alt) + 4 * u8::from(self.control)
    }
}

pub fn bytes(tecla: Tecla, m: Modificadores, modo: TermMode) -> Vec<u8> {
    use Tecla::*;
    let n = m.numero();
    let kitty = modo.contains(TermMode::DISAMBIGUATE_ESC_CODES);
    let con_alt = |mut v: Vec<u8>| {
        if m.alt {
            v.insert(0, 0x1b);
        }
        v
    };
    let csi_u = |codigo: u32| {
        if n == 1 {
            format!("\x1b[{codigo}u").into_bytes()
        } else {
            format!("\x1b[{codigo};{n}u").into_bytes()
        }
    };
    let flecha = |letra: char| {
        if n > 1 {
            format!("\x1b[1;{n}{letra}").into_bytes()
        } else if modo.contains(TermMode::APP_CURSOR) {
            format!("\x1bO{letra}").into_bytes()
        } else {
            format!("\x1b[{letra}").into_bytes()
        }
    };
    let virgulilla = |codigo: u8| {
        if n > 1 {
            format!("\x1b[{codigo};{n}~").into_bytes()
        } else {
            format!("\x1b[{codigo}~").into_bytes()
        }
    };
    match tecla {
        Letra(c) if kitty && (m.control || m.alt) => csi_u(u32::from(c.to_ascii_lowercase())),
        Letra(c) if m.control => match c.to_ascii_lowercase() {
            c @ 'a'..='z' => con_alt(vec![c as u8 - b'a' + 1]),
            ' ' | '@' => con_alt(vec![0]),
            '[' => con_alt(vec![0x1b]),
            '\\' => con_alt(vec![0x1c]),
            ']' => con_alt(vec![0x1d]),
            '^' => con_alt(vec![0x1e]),
            '_' | '/' => con_alt(vec![0x1f]),
            c => con_alt(c.to_string().into_bytes()),
        },
        Letra(c) => con_alt(c.to_string().into_bytes()),
        Intro if kitty && n > 1 => csi_u(13),
        Intro => con_alt(vec![b'\r']),
        Tabulador if kitty && n > 1 => csi_u(9),
        Tabulador if m.shift => b"\x1b[Z".to_vec(),
        Tabulador => con_alt(vec![b'\t']),
        Retroceso if kitty && n > 1 => csi_u(127),
        Retroceso => con_alt(vec![if m.control { 0x08 } else { 0x7f }]),
        Escape if kitty => csi_u(27),
        Escape => con_alt(vec![0x1b]),
        Arriba => flecha('A'),
        Abajo => flecha('B'),
        Derecha => flecha('C'),
        Izquierda => flecha('D'),
        Inicio => flecha('H'),
        Fin => flecha('F'),
        Insertar => virgulilla(2),
        Suprimir => virgulilla(3),
        RePag => virgulilla(5),
        AvPag => virgulilla(6),
        Funcion(f @ 1..=4) => {
            let letra = char::from(b'P' + f - 1);
            if n > 1 {
                format!("\x1b[1;{n}{letra}").into_bytes()
            } else {
                format!("\x1bO{letra}").into_bytes()
            }
        }
        Funcion(f) => {
            const CODIGOS: [u8; 8] = [15, 17, 18, 19, 20, 21, 23, 24];
            CODIGOS
                .get(usize::from(f.saturating_sub(5)))
                .map_or_else(Vec::new, |&c| virgulilla(c))
        }
    }
}
