pub const TOTAL: u32 = 1000;
pub const MINIMO: u32 = 50;

const MAXIMO_PARTES: u32 = 20;

/// Reparte `TOTAL` en `n` partes; lo que sobra va de a uno a las primeras.
/// Con `n` en 0 o mayor que 20 devuelve una lista vacía.
pub fn iguales(n: u32) -> Vec<u32> {
    if n == 0 || n > MAXIMO_PARTES {
        return Vec::new();
    }
    let base = TOTAL / n;
    let resto = TOTAL % n;
    (0..n).map(|i| base + u32::from(i < resto)).collect()
}

/// Suma `delta` al peso `i` y se lo resta a la siguiente (a la anterior si `i` es la última).
/// Ningún peso baja de `MINIMO`: se hace solo lo posible.
/// Devuelve `false` si no cambió nada.
pub fn ajustar(pesos: &mut [u32], i: usize, delta: i32) -> bool {
    if pesos.len() < 2 || i >= pesos.len() || delta == 0 {
        return false;
    }
    let otro = if i + 1 < pesos.len() { i + 1 } else { i - 1 };
    let actual = i64::from(pesos[i]);
    let vecino = i64::from(pesos[otro]);
    let minimo = i64::from(MINIMO);

    // Cuánto puede subir `i` (lo que el vecino puede ceder) o bajar (lo que `i` puede ceder).
    let subida_max = (vecino - minimo).max(0);
    let bajada_max = (actual - minimo).max(0);
    let mut cambio = i64::from(delta);
    if cambio > 0 {
        cambio = cambio.min(subida_max);
    } else {
        cambio = cambio.max(-bajada_max);
    }
    if cambio == 0 {
        return false;
    }

    pesos[i] = u32::try_from(actual + cambio).unwrap_or(u32::MAX);
    pesos[otro] = u32::try_from(vecino - cambio).unwrap_or(u32::MAX);
    true
}

/// Convierte pesos en píxeles: `total * peso / suma` (hacia abajo); los píxeles que sobran
/// van de a uno a los primeros. Sin pesos o con suma 0, devuelve una lista vacía.
pub fn largos(total: u32, pesos: &[u32]) -> Vec<u32> {
    let suma: u64 = pesos.iter().map(|&p| u64::from(p)).sum();
    if pesos.is_empty() || suma == 0 {
        return Vec::new();
    }
    let total64 = u64::from(total);
    let mut sobrante = total64;
    let mut medidas: Vec<u64> = pesos
        .iter()
        .map(|&p| {
            let l = total64 * u64::from(p) / suma;
            sobrante -= l;
            l
        })
        .collect();
    for m in medidas.iter_mut().take(usize::try_from(sobrante).unwrap_or(usize::MAX)) {
        *m += 1;
    }
    medidas
        .into_iter()
        .map(|m| u32::try_from(m).unwrap_or(u32::MAX))
        .collect()
}
