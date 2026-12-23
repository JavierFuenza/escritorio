pub use reparto::Rect;

/// Ventana rápida: cabe una sola, que se guarda escondida y se muestra o esconde con una tecla.
#[derive(Default)]
pub struct Rapida {
    guardada: Option<u32>,
    visible: bool,
}

impl Rapida {
    /// Guarda la ventana `id`, escondida. Devuelve `false` si ya hay una guardada.
    pub fn guardar(&mut self, id: u32) -> bool {
        if self.guardada.is_some() {
            return false;
        }
        self.guardada = Some(id);
        self.visible = false;
        true
    }

    /// Muestra o esconde la ventana guardada. Sin ventana no hace nada.
    /// Devuelve `visible_id()`.
    pub fn alternar(&mut self) -> Option<u32> {
        if self.guardada.is_some() {
            self.visible = !self.visible;
        }
        self.visible_id()
    }

    /// El `id` de la ventana si está visible.
    pub fn visible_id(&self) -> Option<u32> {
        if self.visible { self.guardada } else { None }
    }

    /// Retira la ventana guardada y devuelve su `id`, esté visible o no.
    pub fn sacar(&mut self) -> Option<u32> {
        self.visible = false;
        self.guardada.take()
    }

    /// Retira la ventana si es la guardada; si no, no hace nada.
    pub fn cerrada(&mut self, id: u32) {
        if self.guardada == Some(id) {
            self.guardada = None;
            self.visible = false;
        }
    }
}

/// 80 % del ancho y 60 % del alto (redondeado hacia abajo), centrado en `pantalla`.
/// Las posiciones que no quepan en un `u32` se quedan en el máximo.
pub fn centrar(pantalla: Rect) -> Rect {
    let ancho = (u64::from(pantalla.ancho) * 80 / 100) as u32;
    let alto = (u64::from(pantalla.alto) * 60 / 100) as u32;
    let x = u64::from(pantalla.x) + (u64::from(pantalla.ancho) - u64::from(ancho)) / 2;
    let y = u64::from(pantalla.y) + (u64::from(pantalla.alto) - u64::from(alto)) / 2;
    Rect {
        x: u32::try_from(x).unwrap_or(u32::MAX),
        y: u32::try_from(y).unwrap_or(u32::MAX),
        ancho,
        alto,
    }
}
