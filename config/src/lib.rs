use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub atajos: BTreeMap<String, String>,
    pub pestanas: bool,
    pub espacio: u32,
    pub borde: u32,
    pub color_foco: Option<[Color; 3]>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Aviso {
    /// Línea donde empieza en 1.
    pub linea: usize,
    pub motivo: Motivo,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Motivo {
    Desconocida,
    Incompleta,
    Numero,
    Color,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DemasiadoGrande;

const MAXIMO_BYTES: usize = 65536;
const MAXIMO_VARIABLES: usize = 100;
const MAXIMO_VALOR: usize = 256;
const MAXIMO_AVISOS: usize = 100;
const MAXIMO_NUMERO: u32 = 64;

/// Lee un texto con la forma de escribir de Sway.
///
/// Las líneas con error no cambian nada y agregan un aviso; las demás se leen igual.
pub fn leer(texto: &str) -> Result<(Config, Vec<Aviso>), DemasiadoGrande> {
    if texto.len() > MAXIMO_BYTES {
        return Err(DemasiadoGrande);
    }
    let mut config = Config::default();
    let mut variables: HashMap<String, String> = HashMap::new();
    let mut avisos = Vec::new();

    for (indice, linea) in texto.lines().enumerate() {
        let numero = indice + 1;
        let limpia = linea.trim();
        if limpia.is_empty() || limpia.starts_with('#') {
            continue;
        }
        if let Err(motivo) = leer_linea(limpia, &mut config, &mut variables) {
            if avisos.len() < MAXIMO_AVISOS {
                avisos.push(Aviso { linea: numero, motivo });
            }
        }
    }
    Ok((config, avisos))
}

fn leer_linea(
    limpia: &str,
    config: &mut Config,
    variables: &mut HashMap<String, String>,
) -> Result<(), Motivo> {
    let primera = limpia.split_whitespace().next().unwrap_or("");
    if primera == "set" {
        return leer_set(&limpia[3..], variables);
    }

    let palabras: Vec<String> = limpia
        .split_whitespace()
        .map(|p| sustituir(p, variables))
        .collect();
    let (orden, args) = match palabras.split_first() {
        Some((o, a)) => (o.as_str(), a),
        None => return Err(Motivo::Incompleta),
    };

    match orden {
        "bindsym" => {
            if args.len() < 2 {
                return Err(Motivo::Incompleta);
            }
            let tecla = args[0].clone();
            let accion = args[1..].join(" ");
            config.atajos.insert(tecla, accion);
            Ok(())
        }
        "workspace_layout" => match args {
            [] => Err(Motivo::Incompleta),
            [valor] => match valor.as_str() {
                "tabbed" => {
                    config.pestanas = true;
                    Ok(())
                }
                "default" => {
                    config.pestanas = false;
                    Ok(())
                }
                _ => Err(Motivo::Desconocida),
            },
            _ => Err(Motivo::Desconocida),
        },
        "gaps" => match args {
            [] | [_] => Err(Motivo::Incompleta),
            [variante, n] if variante == "inner" => {
                config.espacio = numero(n)?;
                Ok(())
            }
            _ => Err(Motivo::Desconocida),
        },
        "default_border" => match args {
            [] | [_] => Err(Motivo::Incompleta),
            [variante, n] if variante == "pixel" => {
                config.borde = numero(n)?;
                Ok(())
            }
            _ => Err(Motivo::Desconocida),
        },
        "client.focused" => match args {
            [] | [_] | [_, _] => Err(Motivo::Incompleta),
            [a, b, c] => {
                config.color_foco = Some([color(a)?, color(b)?, color(c)?]);
                Ok(())
            }
            _ => Err(Motivo::Desconocida),
        },
        _ => Err(Motivo::Desconocida),
    }
}

/// `set $nombre valor...`: el valor es el resto de la línea.
fn leer_set(resto: &str, variables: &mut HashMap<String, String>) -> Result<(), Motivo> {
    let resto = resto.trim_start();
    let (nombre, valor) = resto.split_once(char::is_whitespace).unwrap_or((resto, ""));
    let valor = valor.trim();
    if !nombre.starts_with('$') || nombre.len() < 2 {
        return Err(Motivo::Incompleta);
    }
    if valor.is_empty() {
        return Err(Motivo::Incompleta);
    }
    if valor.chars().count() > MAXIMO_VALOR {
        return Err(Motivo::Desconocida);
    }
    if !variables.contains_key(nombre) && variables.len() >= MAXIMO_VARIABLES {
        return Err(Motivo::Desconocida);
    }
    variables.insert(nombre.to_string(), valor.to_string());
    Ok(())
}

/// Reemplaza cada trozo (separado por `+`) que sea exactamente una variable definida.
fn sustituir(palabra: &str, variables: &HashMap<String, String>) -> String {
    palabra
        .split('+')
        .map(|trozo| match variables.get(trozo) {
            Some(valor) => valor.as_str(),
            None => trozo,
        })
        .collect::<Vec<_>>()
        .join("+")
}

fn numero(texto: &str) -> Result<u32, Motivo> {
    match texto.parse::<u32>() {
        Ok(n) if n <= MAXIMO_NUMERO => Ok(n),
        _ => Err(Motivo::Numero),
    }
}

fn color(texto: &str) -> Result<Color, Motivo> {
    let hex = texto.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()));
    let hex = hex.ok_or(Motivo::Color)?;
    let canal = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| Motivo::Color);
    Ok(Color {
        r: canal(0)?,
        g: canal(2)?,
        b: canal(4)?,
    })
}
