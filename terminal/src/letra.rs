//! Letras suavizadas. Cada una se dibuja una vez y se guarda.

use std::collections::HashMap;

use fontdue::{Font, FontSettings, Metrics};

const NORMAL: &[u8] = include_bytes!("../letra/DejaVuSansMono.ttf");
const NEGRITA: &[u8] = include_bytes!("../letra/DejaVuSansMono-Bold.ttf");
pub const TAMANO: u32 = 16;

pub struct Letra {
    fuentes: [Font; 2],
    pub tamano: u32,
    /// Ancho y alto de cada casilla, en puntos.
    pub ancho: u32,
    pub alto: u32,
    pub(crate) base: i32,
    guardadas: HashMap<(char, bool), (Metrics, Vec<u8>)>,
}

impl Letra {
    pub fn nueva(tamano: u32) -> Self {
        let tamano = tamano.clamp(10, 32);
        let cargar = |datos: &[u8]| {
            Font::from_bytes(datos, FontSettings::default()).expect("la letra incluida es válida")
        };
        let fuentes = [cargar(NORMAL), cargar(NEGRITA)];
        let px = tamano as f32;
        let ancho = fuentes[0].metrics('M', px).advance_width.round().max(1.0) as u32;
        let (alto, base) = fuentes[0].horizontal_line_metrics(px).map_or(
            (tamano + 3, tamano as i32),
            |l| (l.new_line_size.ceil() as u32, l.ascent.round() as i32),
        );
        Letra {
            fuentes,
            tamano,
            ancho,
            alto,
            base,
            guardadas: HashMap::new(),
        }
    }

    pub(crate) fn glifo(&mut self, c: char, negrita: bool) -> &(Metrics, Vec<u8>) {
        // Un archivo binario mostrado por error no debe llenar la memoria.
        if self.guardadas.len() > 4096 {
            self.guardadas.clear();
        }
        let fuente = &self.fuentes[usize::from(negrita)];
        let px = self.tamano as f32;
        self.guardadas
            .entry((c, negrita))
            .or_insert_with(|| fuente.rasterize(c, px))
    }
}
