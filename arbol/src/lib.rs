//! Árbol de ventanas: grupos con modo y, en las hojas, ventanas.

use reparto::{repartir, Direccion};
pub use reparto::Rect;

pub type Id = u32;

/// Máximo de ventanas que caben en un árbol.
const MAX_VENTANAS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    Horizontal,
    Vertical,
    Pestanas,
    Apilado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lado {
    Izquierda,
    Derecha,
    Arriba,
    Abajo,
}

/// Un grupo con `modo` se mueve en el lado `lado`: horizontal y pestañas
/// hacia izquierda y derecha; vertical y apilado hacia arriba y abajo.
fn coincide(modo: Modo, lado: Lado) -> bool {
    matches!(
        (modo, lado),
        (Modo::Horizontal | Modo::Pestanas, Lado::Izquierda | Lado::Derecha)
            | (Modo::Vertical | Modo::Apilado, Lado::Arriba | Lado::Abajo)
    )
}

/// Derecha y abajo avanzan; izquierda y arriba retroceden.
fn avanza(lado: Lado) -> bool {
    matches!(lado, Lado::Derecha | Lado::Abajo)
}

/// Índice del vecino de `i` en el sentido indicado, si existe.
fn vecino(i: usize, len: usize, avanza: bool) -> Option<usize> {
    if avanza {
        (i + 1 < len).then_some(i + 1)
    } else {
        i.checked_sub(1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Nodo {
    Ventana(Id),
    Grupo(Grupo),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Grupo {
    modo: Modo,
    hijos: Vec<Nodo>,
}

#[derive(Debug, Clone)]
pub struct Arbol {
    raiz: Grupo,
    foco: Option<Id>,
}

impl Default for Arbol {
    fn default() -> Self {
        Arbol {
            raiz: Grupo {
                modo: Modo::Horizontal,
                hijos: Vec::new(),
            },
            foco: None,
        }
    }
}

impl Nodo {
    /// Agrega a `out` los ids de las ventanas de este nodo, de izquierda a derecha.
    fn ventanas(&self, out: &mut Vec<Id>) {
        match self {
            Nodo::Ventana(id) => out.push(*id),
            Nodo::Grupo(g) => g.ventanas(out),
        }
    }

    fn ids(&self) -> Vec<Id> {
        let mut v = Vec::new();
        self.ventanas(&mut v);
        v
    }
}

impl Nodo {
    fn posiciones(&self, area: Rect, espacio: u32, titulo: u32, foco: Option<Id>, out: &mut Vec<(Id, Rect)>) {
        match self {
            Nodo::Ventana(id) => out.push((*id, area)),
            Nodo::Grupo(g) => g.posiciones(area, espacio, titulo, foco, out),
        }
    }

    fn visibles(&self, foco: Option<Id>, out: &mut Vec<Id>) {
        match self {
            Nodo::Ventana(id) => out.push(*id),
            Nodo::Grupo(g) => g.visibles(foco, out),
        }
    }
}

impl Grupo {
    fn ventanas(&self, out: &mut Vec<Id>) {
        for h in &self.hijos {
            h.ventanas(out);
        }
    }

    /// Busca `id` y devuelve el camino de índices desde este grupo.
    fn buscar(&self, id: Id, ruta: &mut Vec<usize>) -> bool {
        for (i, h) in self.hijos.iter().enumerate() {
            ruta.push(i);
            match h {
                Nodo::Ventana(x) if *x == id => return true,
                Nodo::Ventana(_) => {}
                Nodo::Grupo(g) => {
                    if g.buscar(id, ruta) {
                        return true;
                    }
                }
            }
            ruta.pop();
        }
        false
    }

    /// Quita los grupos que quedaron vacíos, en todos los niveles.
    fn podar(&mut self) {
        self.hijos.retain_mut(|h| match h {
            Nodo::Ventana(_) => true,
            Nodo::Grupo(g) => {
                g.podar();
                !g.hijos.is_empty()
            }
        });
    }

    /// Ventanas que se ven: en horizontal y vertical, todos los hijos; en
    /// pestañas y apilado, solo el hijo con el foco o, si no lo hay, el primero.
    fn visibles(&self, foco: Option<Id>, out: &mut Vec<Id>) {
        match self.modo {
            Modo::Horizontal | Modo::Vertical => {
                for h in &self.hijos {
                    h.visibles(foco, out);
                }
            }
            Modo::Pestanas | Modo::Apilado => {
                let con_foco = self.hijos.iter().find(|h| {
                    foco.is_some_and(|f| h.ids().contains(&f))
                });
                if let Some(h) = con_foco.or(self.hijos.first()) {
                    h.visibles(foco, out);
                }
            }
        }
    }

    fn posiciones(&self, area: Rect, espacio: u32, titulo: u32, foco: Option<Id>, out: &mut Vec<(Id, Rect)>) {
        let dir = match self.modo {
            Modo::Horizontal => Direccion::Horizontal,
            Modo::Vertical => Direccion::Vertical,
            Modo::Pestanas | Modo::Apilado => {
                let con_foco = self.hijos.iter().find(|h| foco.is_some_and(|f| h.ids().contains(&f)));
                if let Some(h) = con_foco.or(self.hijos.first()) {
                    let franja = titulo.min(area.alto);
                    let dentro = Rect { y: area.y.saturating_add(franja), alto: area.alto - franja, ..area };
                    h.posiciones(dentro, espacio, titulo, foco, out);
                }
                return;
            }
        };
        let n = u32::try_from(self.hijos.len()).unwrap_or(u32::MAX);
        // Si no caben, no se muestra ninguna de este grupo.
        let Some(partes) = repartir(area, n, dir, espacio) else {
            return;
        };
        for (h, parte) in self.hijos.iter().zip(partes) {
            h.posiciones(parte, espacio, titulo, foco, out);
        }
    }

    fn forma(&self, foco: Option<Id>, out: &mut String) {
        out.push(match self.modo {
            Modo::Horizontal => 'H',
            Modo::Vertical => 'V',
            Modo::Pestanas => 'P',
            Modo::Apilado => 'A',
        });
        out.push('[');
        for (i, h) in self.hijos.iter().enumerate() {
            if i > 0 {
                out.push(' ');
            }
            match h {
                Nodo::Ventana(id) => {
                    out.push_str(&id.to_string());
                    if foco == Some(*id) {
                        out.push('*');
                    }
                }
                Nodo::Grupo(g) => g.forma(foco, out),
            }
        }
        out.push(']');
    }
}

impl Arbol {
    /// Grupo que está en el camino `ruta` (vacío = raíz).
    fn grupo_en(&self, ruta: &[usize]) -> &Grupo {
        let mut g = &self.raiz;
        for &i in ruta {
            let Nodo::Grupo(sub) = &g.hijos[i] else {
                unreachable!("la ruta siempre pasa por grupos")
            };
            g = sub;
        }
        g
    }

    fn grupo_en_mut(&mut self, ruta: &[usize]) -> &mut Grupo {
        let mut g = &mut self.raiz;
        for &i in ruta {
            let Nodo::Grupo(sub) = &mut g.hijos[i] else {
                unreachable!("la ruta siempre pasa por grupos")
            };
            g = sub;
        }
        g
    }

    fn ruta(&self, id: Id) -> Option<Vec<usize>> {
        let mut ruta = Vec::new();
        if self.raiz.buscar(id, &mut ruta) {
            Some(ruta)
        } else {
            None
        }
    }

    /// Una ventana puede entrar si no existe ya y el árbol no está lleno.
    fn admite(&self, id: Id) -> bool {
        self.ruta(id).is_none() && self.ventanas().len() < MAX_VENTANAS
    }

    /// Qué ventana toma el foco al quitar la del camino `padre` + `idx`,
    /// si la quitada tenía hermanos en su grupo.
    fn hermano_al_quitar(&self, padre: &[usize], idx: usize) -> Option<Id> {
        let g = self.grupo_en(padre);
        if idx > 0 {
            g.hijos[idx - 1].ids().last().copied()
        } else {
            g.hijos.get(1)?.ids().first().copied()
        }
    }

    pub fn agregar(&mut self, id: Id) -> bool {
        if !self.admite(id) {
            return false;
        }
        match self.foco.and_then(|f| self.ruta(f)) {
            Some(p) => {
                let (padre, hoja) = p.split_at(p.len() - 1);
                let g = self.grupo_en_mut(padre);
                g.hijos.insert(hoja[0] + 1, Nodo::Ventana(id));
            }
            None => self.raiz.hijos.push(Nodo::Ventana(id)),
        }
        self.foco = Some(id);
        true
    }

    pub fn quitar(&mut self, id: Id) -> bool {
        let Some(p) = self.ruta(id) else {
            return false;
        };
        let (padre, hoja) = p.split_at(p.len() - 1);
        let idx = hoja[0];
        let hermano = if self.foco == Some(id) {
            self.hermano_al_quitar(padre, idx)
        } else {
            None
        };
        self.grupo_en_mut(padre).hijos.remove(idx);
        self.raiz.podar();
        if self.foco == Some(id) {
            // Sin hermano (el grupo quedó vacío): la primera ventana del árbol.
            self.foco = hermano.or_else(|| self.ventanas().first().copied());
        }
        true
    }

    pub fn enfocar_ventana(&mut self, id: Id) -> bool {
        if self.ruta(id).is_some() {
            self.foco = Some(id);
            true
        } else {
            false
        }
    }

    pub fn foco(&self) -> Option<Id> {
        self.foco
    }

    pub fn ventanas(&self) -> Vec<Id> {
        let mut v = Vec::new();
        self.raiz.ventanas(&mut v);
        v
    }

    pub fn dividir(&mut self, modo: Modo) {
        let Some(p) = self.foco.and_then(|f| self.ruta(f)) else {
            self.raiz.modo = modo;
            return;
        };
        let (padre, hoja) = p.split_at(p.len() - 1);
        let idx = hoja[0];
        let g = self.grupo_en_mut(padre);
        if g.hijos.len() == 1 {
            g.modo = modo;
        } else {
            let ventana = g.hijos.remove(idx);
            g.hijos.insert(
                idx,
                Nodo::Grupo(Grupo {
                    modo,
                    hijos: vec![ventana],
                }),
            );
        }
    }

    pub fn enfocar(&mut self, lado: Lado) -> bool {
        let Some(p) = self.foco.and_then(|f| self.ruta(f)) else {
            return false;
        };
        let avanza = avanza(lado);
        for k in (0..p.len()).rev() {
            let g = self.grupo_en(&p[..k]);
            if !coincide(g.modo, lado) {
                continue;
            }
            let Some(j) = vecino(p[k], g.hijos.len(), avanza) else {
                continue;
            };
            let ids = g.hijos[j].ids();
            let nuevo = if avanza { ids.first() } else { ids.last() };
            self.foco = nuevo.copied();
            return true;
        }
        false
    }

    pub fn mover(&mut self, lado: Lado) -> bool {
        let Some(f) = self.foco else {
            return false;
        };
        let Some(p) = self.ruta(f) else {
            return false;
        };
        let avanza = avanza(lado);
        let hoja = p.len() - 1;
        for k in (0..p.len()).rev() {
            let (modo, len) = {
                let g = self.grupo_en(&p[..k]);
                (g.modo, g.hijos.len())
            };
            if !coincide(modo, lado) {
                continue;
            }
            let i = p[k];
            if k < hoja {
                // Grupo más arriba: la ventana sale de su rama y queda junto a ella.
                self.grupo_en_mut(&p[..hoja]).hijos.remove(p[hoja]);
                let pos = if avanza { i + 1 } else { i };
                self.grupo_en_mut(&p[..k])
                    .hijos
                    .insert(pos, Nodo::Ventana(f));
                self.raiz.podar();
                return true;
            }
            // Grupo propio: con vecino, cambia de lugar o entra en él.
            let Some(j) = vecino(i, len, avanza) else {
                continue;
            };
            let g = self.grupo_en_mut(&p[..k]);
            if matches!(g.hijos[j], Nodo::Ventana(_)) {
                g.hijos.swap(i, j);
            } else {
                let ventana = g.hijos.remove(i);
                let nuevo_idx = if j > i { j - 1 } else { j };
                let Nodo::Grupo(destino) = &mut g.hijos[nuevo_idx] else {
                    unreachable!("el vecino es un grupo")
                };
                if avanza {
                    destino.hijos.insert(0, ventana);
                } else {
                    destino.hijos.push(ventana);
                }
            }
            self.raiz.podar();
            return true;
        }
        false
    }

    /// Grupo que contiene la ventana enfocada; sin foco, la raíz.
    fn grupo_del_foco_mut(&mut self) -> &mut Grupo {
        let ruta = self.foco.and_then(|f| self.ruta(f)).unwrap_or_default();
        let padre = &ruta[..ruta.len().saturating_sub(1)];
        self.grupo_en_mut(padre)
    }

    pub fn cambiar_modo(&mut self, modo: Modo) {
        self.grupo_del_foco_mut().modo = modo;
    }

    pub fn alternar_division(&mut self) {
        let g = self.grupo_del_foco_mut();
        g.modo = if g.modo == Modo::Horizontal {
            Modo::Vertical
        } else {
            Modo::Horizontal
        };
    }

    pub fn visibles(&self) -> Vec<Id> {
        let mut out = Vec::new();
        self.raiz.visibles(self.foco, &mut out);
        out
    }

    /// Dónde va cada ventana que se ve, dentro de `area`, dejando `espacio`
    /// píxeles entre ventanas. En pestañas y apilado, la franja de títulos ocupa
    /// `titulo` píxeles arriba del grupo.
    pub fn posiciones(&self, area: Rect, espacio: u32, titulo: u32) -> Vec<(Id, Rect)> {
        let mut out = Vec::new();
        self.raiz.posiciones(area, espacio, titulo, self.foco, &mut out);
        out
    }

    pub fn forma(&self) -> String {
        let mut s = String::new();
        self.raiz.forma(self.foco, &mut s);
        s
    }
}

/// Cantidad de escritorios, numerados del 0 al 9.
const ESCRITORIOS: usize = 10;

pub struct Escritorios {
    arboles: Vec<Arbol>,
    actual: usize,
}

impl Default for Escritorios {
    fn default() -> Self {
        Escritorios {
            arboles: (0..ESCRITORIOS).map(|_| Arbol::default()).collect(),
            actual: 0,
        }
    }
}

impl Escritorios {
    pub fn actual(&self) -> usize {
        self.actual
    }

    /// El árbol del escritorio actual.
    pub fn arbol(&mut self) -> &mut Arbol {
        &mut self.arboles[self.actual]
    }

    pub fn ir(&mut self, n: usize) -> bool {
        if n >= ESCRITORIOS {
            return false;
        }
        self.actual = n;
        true
    }

    /// Lleva la ventana enfocada al escritorio `n`, sin cambiar de escritorio.
    pub fn llevar(&mut self, n: usize) -> bool {
        if n >= ESCRITORIOS || n == self.actual {
            return false;
        }
        let Some(f) = self.arboles[self.actual].foco() else {
            return false;
        };
        if !self.arboles[n].admite(f) {
            return false;
        }
        let origen = self.actual;
        self.arboles[origen].quitar(f);
        let ok = self.arboles[n].agregar(f);
        if !ok {
            // No debería pasar: `admite` ya lo comprobó. Así la ventana no se pierde.
            self.arboles[origen].agregar(f);
        }
        ok
    }

    /// Escritorios con ventanas, más el actual, en orden.
    pub fn ocupados(&self) -> Vec<usize> {
        (0..ESCRITORIOS)
            .filter(|&n| n == self.actual || !self.arboles[n].ventanas().is_empty())
            .collect()
    }
}
