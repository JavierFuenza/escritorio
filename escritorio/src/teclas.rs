//! Convierte los códigos de tecla de Linux en los nombres que usa la configuración.

/// Teclas modificadoras apretadas.
#[derive(Default)]
pub struct Teclas {
    shift: u8,
    logo: u8,
    control: u8,
    alt: u8,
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
            100 => self.alt = bit(2, self.alt),
            125 => self.logo = bit(1, self.logo),
            126 => self.logo = bit(2, self.logo),
            _ if valor != 0 => {
                let nombre = nombre(codigo)?;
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
}

fn nombre(codigo: u16) -> Option<&'static str> {
    const FILA_1: [&str; 10] = ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"];
    const FILA_2: [&str; 9] = ["a", "s", "d", "f", "g", "h", "j", "k", "l"];
    const FILA_3: [&str; 7] = ["z", "x", "c", "v", "b", "n", "m"];
    const NUMEROS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
    let i = usize::from(codigo);
    Some(match codigo {
        2..=11 => NUMEROS[i - 2],
        12 => "minus",
        16..=25 => FILA_1[i - 16],
        28 => "Return",
        30..=38 => FILA_2[i - 30],
        44..=50 => FILA_3[i - 44],
        57 => "space",
        103 => "Up",
        105 => "Left",
        106 => "Right",
        108 => "Down",
        224 => "XF86MonBrightnessDown",
        225 => "XF86MonBrightnessUp",
        _ => return None,
    })
}
