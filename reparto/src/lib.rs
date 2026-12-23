#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub ancho: u32,
    pub alto: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direccion {
    Horizontal,
    Vertical,
}

const MAXIMO_VENTANAS: u32 = 64;

/// Reparte `area` entre `n` ventanas en `dir`, dejando `espacio` píxeles entre ellas.
///
/// Orden de revisión: `n == 0` devuelve lista vacía; después `n > 64`;
/// después que el área no se desborde; por último que quepa cada ventana con al menos 1 píxel.
pub fn repartir(area: Rect, n: u32, dir: Direccion, espacio: u32) -> Option<Vec<Rect>> {
    if n == 0 {
        return Some(Vec::new());
    }
    if n > MAXIMO_VENTANAS {
        return None;
    }
    area.x.checked_add(area.ancho)?;
    area.y.checked_add(area.alto)?;

    let (total, separacion_total) = match dir {
        Direccion::Horizontal => (u64::from(area.ancho), u64::from(espacio) * u64::from(n - 1)),
        Direccion::Vertical => (u64::from(area.alto), u64::from(espacio) * u64::from(n - 1)),
    };
    let n64 = u64::from(n);
    if total < separacion_total + n64 {
        return None;
    }
    let disponible = total - separacion_total;
    let base = disponible / n64;
    let resto = disponible % n64;

    let mut rects = Vec::with_capacity(n as usize);
    let mut desplazamiento: u64 = 0;
    for i in 0..n64 {
        let largo = base + u64::from(i < resto);
        // Los desplazamientos quedan dentro del área, que ya se comprobó que cabe en u32.
        let paso = u32::try_from(desplazamiento).ok()?;
        let largo32 = u32::try_from(largo).ok()?;
        let rect = match dir {
            Direccion::Horizontal => Rect {
                x: area.x.checked_add(paso)?,
                y: area.y,
                ancho: largo32,
                alto: area.alto,
            },
            Direccion::Vertical => Rect {
                x: area.x,
                y: area.y.checked_add(paso)?,
                ancho: area.ancho,
                alto: largo32,
            },
        };
        rects.push(rect);
        desplazamiento += largo + u64::from(espacio);
    }
    Some(rects)
}
