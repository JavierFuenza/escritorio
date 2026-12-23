pub const MAXIMO: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mensaje {
    Hola { version: u16, nombre: String },
    Ventana { ancho: u16, alto: u16 },
    Listo { x: u16, y: u16, ancho: u16, alto: u16 },
    Mostrado,
    Tecla { codigo: u32, pulsada: bool },
    Puntero { x: u16, y: u16, botones: u8 },
    Foco { activo: bool },
    Titulo { texto: String },
    Capturar { activo: bool },
    Cerrar,
    Desconocido { tipo: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Largo,
    Incompleto,
    Texto,
}

const HOLA: u8 = 1;
const VENTANA: u8 = 2;
const LISTO: u8 = 3;
const MOSTRADO: u8 = 4;
const TECLA: u8 = 5;
const PUNTERO: u8 = 6;
const FOCO: u8 = 7;
const TITULO: u8 = 8;
const CAPTURAR: u8 = 9;
const CERRAR: u8 = 10;

/// Convierte un mensaje en bytes: largo (u32 little-endian, cuenta el tipo y los campos),
/// tipo (u8) y campos.
pub fn codificar(m: &Mensaje) -> Result<Vec<u8>, Error> {
    let mut cuerpo = Vec::new();
    let tipo = match m {
        Mensaje::Hola { version, nombre } => {
            cuerpo.extend_from_slice(&version.to_le_bytes());
            cuerpo.extend_from_slice(nombre.as_bytes());
            HOLA
        }
        Mensaje::Ventana { ancho, alto } => {
            cuerpo.extend_from_slice(&ancho.to_le_bytes());
            cuerpo.extend_from_slice(&alto.to_le_bytes());
            VENTANA
        }
        Mensaje::Listo { x, y, ancho, alto } => {
            for v in [x, y, ancho, alto] {
                cuerpo.extend_from_slice(&v.to_le_bytes());
            }
            LISTO
        }
        Mensaje::Mostrado => MOSTRADO,
        Mensaje::Tecla { codigo, pulsada } => {
            cuerpo.extend_from_slice(&codigo.to_le_bytes());
            cuerpo.push(u8::from(*pulsada));
            TECLA
        }
        Mensaje::Puntero { x, y, botones } => {
            cuerpo.extend_from_slice(&x.to_le_bytes());
            cuerpo.extend_from_slice(&y.to_le_bytes());
            cuerpo.push(*botones);
            PUNTERO
        }
        Mensaje::Foco { activo } => {
            cuerpo.push(u8::from(*activo));
            FOCO
        }
        Mensaje::Titulo { texto } => {
            cuerpo.extend_from_slice(texto.as_bytes());
            TITULO
        }
        Mensaje::Capturar { activo } => {
            cuerpo.push(u8::from(*activo));
            CAPTURAR
        }
        Mensaje::Cerrar => CERRAR,
        Mensaje::Desconocido { tipo } => *tipo,
    };

    let largo = 1 + cuerpo.len();
    if largo > MAXIMO {
        return Err(Error::Largo);
    }
    let largo32 = u32::try_from(largo).map_err(|_| Error::Largo)?;
    let mut salida = Vec::with_capacity(4 + largo);
    salida.extend_from_slice(&largo32.to_le_bytes());
    salida.push(tipo);
    salida.extend_from_slice(&cuerpo);
    Ok(salida)
}

/// Lee un mensaje al principio de `bytes`. Devuelve el mensaje y cuántos bytes usó,
/// o `Ok(None)` si todavía faltan bytes.
pub fn decodificar(bytes: &[u8]) -> Result<Option<(Mensaje, usize)>, Error> {
    let Some(cabecera) = bytes.get(..4) else {
        return Ok(None);
    };
    let largo = u32::from_le_bytes([cabecera[0], cabecera[1], cabecera[2], cabecera[3]]);
    if largo == 0 || largo > MAXIMO as u32 {
        return Err(Error::Largo);
    }
    let usados = 4 + largo as usize;
    let Some(marco) = bytes.get(4..usados) else {
        return Ok(None);
    };
    let (&tipo, mut campos) = marco.split_first().ok_or(Error::Largo)?;
    let mensaje = match tipo {
        HOLA => Mensaje::Hola {
            version: leer_u16(&mut campos)?,
            nombre: leer_texto(campos)?,
        },
        VENTANA => Mensaje::Ventana {
            ancho: leer_u16(&mut campos)?,
            alto: leer_u16(&mut campos)?,
        },
        LISTO => Mensaje::Listo {
            x: leer_u16(&mut campos)?,
            y: leer_u16(&mut campos)?,
            ancho: leer_u16(&mut campos)?,
            alto: leer_u16(&mut campos)?,
        },
        MOSTRADO => Mensaje::Mostrado,
        TECLA => Mensaje::Tecla {
            codigo: leer_u32(&mut campos)?,
            pulsada: leer_bool(&mut campos)?,
        },
        PUNTERO => Mensaje::Puntero {
            x: leer_u16(&mut campos)?,
            y: leer_u16(&mut campos)?,
            botones: leer_u8(&mut campos)?,
        },
        FOCO => Mensaje::Foco {
            activo: leer_bool(&mut campos)?,
        },
        TITULO => Mensaje::Titulo {
            texto: leer_texto(campos)?,
        },
        CAPTURAR => Mensaje::Capturar {
            activo: leer_bool(&mut campos)?,
        },
        CERRAR => Mensaje::Cerrar,
        otro => Mensaje::Desconocido { tipo: otro },
    };
    Ok(Some((mensaje, usados)))
}

/// Toma `n` bytes del principio de `campos`, o `Incompleto` si no alcanzan.
fn tomar<'a>(campos: &mut &'a [u8], n: usize) -> Result<&'a [u8], Error> {
    if campos.len() < n {
        return Err(Error::Incompleto);
    }
    let (inicio, resto) = campos.split_at(n);
    *campos = resto;
    Ok(inicio)
}

fn leer_u8(campos: &mut &[u8]) -> Result<u8, Error> {
    Ok(tomar(campos, 1)?[0])
}

fn leer_u16(campos: &mut &[u8]) -> Result<u16, Error> {
    let b: [u8; 2] = tomar(campos, 2)?.try_into().map_err(|_| Error::Incompleto)?;
    Ok(u16::from_le_bytes(b))
}

fn leer_u32(campos: &mut &[u8]) -> Result<u32, Error> {
    let b: [u8; 4] = tomar(campos, 4)?.try_into().map_err(|_| Error::Incompleto)?;
    Ok(u32::from_le_bytes(b))
}

fn leer_bool(campos: &mut &[u8]) -> Result<bool, Error> {
    Ok(leer_u8(campos)? != 0)
}

/// El texto ocupa el resto de los campos.
fn leer_texto(campos: &[u8]) -> Result<String, Error> {
    String::from_utf8(campos.to_vec()).map_err(|_| Error::Texto)
}
