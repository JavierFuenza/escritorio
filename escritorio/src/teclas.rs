//! Convierte los códigos de tecla de Linux en atajos y en texto.

use terminal::entrada::{Modificadores, Tecla};

/// Distribución del teclado para escribir.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Distribucion {
    #[default]
    Latinoamericana,
    Estadounidense,
}

/// Estado del teclado.
#[derive(Default)]
pub struct Teclas {
    shift: u8,
    logo: u8,
    control: u8,
    alt: u8,
    altgr: bool,
    mayusculas: bool,
    /// Tilde o diéresis que espera su letra.
    muerta: Option<char>,
    pub distribucion: Distribucion,
    /// Usar Alt como `Mod4`, para probar en un equipo virtual.
    pub alt_como_mod: bool,
}

impl Teclas {
    /// `valor`: 0 soltar, 1 apretar, 2 repetir. Devuelve la combinación a ejecutar.
    pub fn evento(&mut self, codigo: u16, valor: i32) -> Option<String> {
        let bit = |lado: u8, actual: u8| if valor == 0 { actual & !lado } else { actual | lado };
        match codigo {
            42 => self.shift = bit(1, self.shift),
            54 => self.shift = bit(2, self.shift),
            29 => self.control = bit(1, self.control),
            97 => self.control = bit(2, self.control),
            56 => self.alt = bit(1, self.alt),
            100 if self.distribucion == Distribucion::Latinoamericana => self.altgr = valor != 0,
            100 => self.alt = bit(2, self.alt),
            125 => self.logo = bit(1, self.logo),
            126 => self.logo = bit(2, self.logo),
            58 if valor == 1 => self.mayusculas = !self.mayusculas,
            _ if valor != 0 => {
                let nombre = nombre(codigo, self.distribucion)?;
                let mut s = String::new();
                let modificador = if self.alt_como_mod { self.alt } else { self.logo };
                if modificador != 0 {
                    s.push_str("Mod4+");
                }
                if self.control != 0 {
                    s.push_str("Ctrl+");
                }
                if self.shift != 0 {
                    s.push_str("Shift+");
                }
                s.push_str(nombre);
                return Some(s);
            }
            _ => {}
        }
        None
    }

    pub fn bloqueo_de_mayusculas(&self) -> bool {
        self.mayusculas
    }

    /// Lo que escribe una tecla que no fue un atajo. Puede ser nada (una tilde
    /// que espera su letra) o dos cosas (la tilde sola y el carácter).
    pub fn escribir(&mut self, codigo: u16) -> Vec<(Tecla, Modificadores)> {
        let m = Modificadores {
            shift: self.shift != 0,
            alt: self.alt != 0,
            control: self.control != 0,
        };
        if let Some(t) = especial(codigo) {
            self.muerta = None;
            return vec![(t, m)];
        }
        // Con Control o Alt la combinación usa la letra sin mayúscula ni AltGr.
        let con_mando = m.control || m.alt;
        let Some(c) = caracter(
            codigo,
            self.distribucion,
            m.shift && !con_mando,
            self.altgr,
        ) else {
            return Vec::new();
        };
        let c = match c {
            Caracter::Muerta(t) if !con_mando => {
                return match self.muerta.replace(t) {
                    Some(antes) => {
                        self.muerta = None;
                        vec![(Tecla::Letra(antes), m)]
                    }
                    None => Vec::new(),
                };
            }
            Caracter::Muerta(t) => t,
            Caracter::Normal(c) if self.mayusculas && c.is_alphabetic() => {
                let mayuscula = c.to_uppercase().next().unwrap_or(c);
                if m.shift {
                    c.to_lowercase().next().unwrap_or(c)
                } else {
                    mayuscula
                }
            }
            Caracter::Normal(c) => c,
        };
        match self.muerta.take() {
            None => vec![(Tecla::Letra(c), m)],
            Some(t) if c == ' ' => vec![(Tecla::Letra(t), m)],
            Some(t) => match acentuar(t, c) {
                Some(a) => vec![(Tecla::Letra(a), m)],
                None => vec![(Tecla::Letra(t), m), (Tecla::Letra(c), m)],
            },
        }
    }
}

enum Caracter {
    Normal(char),
    Muerta(char),
}

fn acentuar(tilde: char, c: char) -> Option<char> {
    let (de, a) = match tilde {
        '´' => ("aeiouAEIOU", "áéíóúÁÉÍÓÚ"),
        '¨' => ("aeiouAEIOU", "äëïöüÄËÏÖÜ"),
        '`' => ("aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
        '^' => ("aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
        _ => return None,
    };
    de.chars().position(|x| x == c).and_then(|i| a.chars().nth(i))
}

fn especial(codigo: u16) -> Option<Tecla> {
    Some(match codigo {
        1 => Tecla::Escape,
        14 => Tecla::Retroceso,
        15 => Tecla::Tabulador,
        28 | 96 => Tecla::Intro,
        59..=68 => Tecla::Funcion((codigo - 58) as u8),
        87 => Tecla::Funcion(11),
        88 => Tecla::Funcion(12),
        102 => Tecla::Inicio,
        103 => Tecla::Arriba,
        104 => Tecla::RePag,
        105 => Tecla::Izquierda,
        106 => Tecla::Derecha,
        107 => Tecla::Fin,
        108 => Tecla::Abajo,
        109 => Tecla::AvPag,
        110 => Tecla::Insertar,
        111 => Tecla::Suprimir,
        _ => return None,
    })
}

fn caracter(codigo: u16, d: Distribucion, shift: bool, altgr: bool) -> Option<Caracter> {
    use Caracter::{Muerta, Normal};
    let latam = d == Distribucion::Latinoamericana;
    if altgr {
        return match codigo {
            16 => Some(Normal('@')),
            27 => Some(Normal('~')),
            40 => Some(Muerta('^')),
            43 => Some(Muerta('`')),
            12 => Some(Normal('\\')),
            41 => Some(Normal('¬')),
            _ => None,
        };
    }
    if latam && codigo == 26 {
        return Some(Muerta(if shift { '¨' } else { '´' }));
    }
    // Cada par es la tecla sola y con Mayús.
    let (inicio, pares): (u16, &str) = match (codigo, latam) {
        (2..=13, false) => (2, "1!2@3#4$5%6^7&8*9(0)-_=+"),
        (2..=13, true) => (2, "1!2\"3#4$5%6&7/8(9)0='?¿¡"),
        (16..=27, false) => (16, "qQwWeErRtTyYuUiIoOpP[{]}"),
        (16..=25, true) => (16, "qQwWeErRtTyYuUiIoOpP"),
        (27, true) => (27, "+*"),
        (30..=41, false) => (30, "aAsSdDfFgGhHjJkKlL;:'\"`~"),
        (30..=41, true) => (30, "aAsSdDfFgGhHjJkKlLñÑ{[|°"),
        (43, false) => (43, "\\|"),
        (43, true) => (43, "}]"),
        (44..=53, false) => (44, "zZxXcCvVbBnNmM,<.>/?"),
        (44..=53, true) => (44, "zZxXcCvVbBnNmM,;.:-_"),
        (57, _) => (57, "  "),
        (86, _) => (86, "<>"),
        _ => return None,
    };
    pares
        .chars()
        .nth(usize::from(codigo - inicio) * 2 + usize::from(shift))
        .map(Normal)
}

fn nombre(codigo: u16, d: Distribucion) -> Option<&'static str> {
    const FILA_1: [&str; 10] = ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"];
    const FILA_2: [&str; 9] = ["a", "s", "d", "f", "g", "h", "j", "k", "l"];
    const FILA_3: [&str; 7] = ["z", "x", "c", "v", "b", "n", "m"];
    const NUMEROS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
    let i = usize::from(codigo);
    let latam = d == Distribucion::Latinoamericana;
    Some(match codigo {
        2..=11 => NUMEROS[i - 2],
        // El signo menos cambia de lugar entre las dos distribuciones.
        12 if !latam => "minus",
        53 if latam => "minus",
        13 if !latam => "plus",
        27 if latam => "plus",
        16..=25 => FILA_1[i - 16],
        28 => "Return",
        30..=38 => FILA_2[i - 30],
        44..=50 => FILA_3[i - 44],
        57 => "space",
        103 => "Up",
        104 => "Prior",
        105 => "Left",
        106 => "Right",
        108 => "Down",
        109 => "Next",
        224 => "XF86MonBrightnessDown",
        225 => "XF86MonBrightnessUp",
        _ => return None,
    })
}
