//! La pantalla de contraseña. Mientras está, ninguna tecla llega a otra parte.

use std::time::{Duration, Instant};

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use terminal::entrada::Tecla;

/// Lo que hay que esperar después de una contraseña mala.
pub const ESPERA: Duration = Duration::from_secs(2);
/// Largo máximo en bytes.
const LARGO: usize = 128;

pub struct Bloqueo {
    /// El resumen guardado, en formato PHC.
    resumen: String,
    escrita: Vec<u8>,
    hasta: Option<Instant>,
}

/// Borra el contenido antes de soltarlo, para que no quede en memoria.
fn borrar(v: &mut Vec<u8>) {
    v.fill(0);
    std::hint::black_box(v.as_ptr());
    v.clear();
}

impl Bloqueo {
    pub fn nuevo(resumen: &str) -> Self {
        Bloqueo {
            resumen: resumen.trim().to_string(),
            // Con la capacidad fija no quedan copias al crecer.
            escrita: Vec::with_capacity(LARGO + 4),
            hasta: None,
        }
    }

    /// Cuántos caracteres van escritos.
    pub fn largo(&self) -> usize {
        std::str::from_utf8(&self.escrita).map_or(0, |s| s.chars().count())
    }

    /// Se está cumpliendo la espera por una contraseña mala.
    pub fn esperando(&self, ahora: Instant) -> bool {
        self.hasta.is_some_and(|h| ahora < h)
    }

    /// Una tecla. Devuelve `true` si la contraseña era correcta.
    pub fn tecla(&mut self, tecla: Tecla, ahora: Instant) -> bool {
        if self.esperando(ahora) {
            return false;
        }
        match tecla {
            Tecla::Letra(c) if self.escrita.len() < LARGO => {
                let mut b = [0; 4];
                self.escrita
                    .extend_from_slice(c.encode_utf8(&mut b).as_bytes());
            }
            Tecla::Retroceso => {
                while self.escrita.pop().is_some_and(|b| b & 0xc0 == 0x80) {}
            }
            Tecla::Escape => borrar(&mut self.escrita),
            Tecla::Intro if !self.escrita.is_empty() => {
                let inicio = Instant::now();
                // Un resumen que no se entiende deja la pantalla cerrada.
                let bien = PasswordHash::new(&self.resumen).is_ok_and(|h| {
                    Argon2::default()
                        .verify_password(&self.escrita, &h)
                        .is_ok()
                });
                borrar(&mut self.escrita);
                if !bien {
                    // La espera se cuenta desde que termina la comprobación,
                    // que en un equipo lento puede tardar más que ella.
                    self.hasta = Some(ahora + inicio.elapsed() + ESPERA);
                }
                return bien;
            }
            _ => {}
        }
        false
    }
}

/// El resumen que se guarda de una contraseña. `sal` son 16 bytes al azar.
pub fn resumir(clave: &[u8], sal: &[u8; 16]) -> Option<String> {
    let sal = SaltString::encode_b64(sal).ok()?;
    let h = Argon2::default().hash_password(clave, &sal).ok()?;
    Some(h.to_string())
}
