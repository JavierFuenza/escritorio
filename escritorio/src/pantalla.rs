//! La pantalla: un búfer simple de DRM/KMS en el primer monitor conectado.

use std::fs::File;
use std::io;
use std::os::fd::{AsFd, BorrowedFd};

use drm::buffer::{Buffer, DrmFourcc};
use drm::control::{connector, crtc, dumbbuffer::DumbBuffer, framebuffer, ClipRect, Device as _};
use escritorio::pintura::Lienzo;

struct Tarjeta(File);

impl AsFd for Tarjeta {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}
impl drm::Device for Tarjeta {}
impl drm::control::Device for Tarjeta {}

pub struct Pantalla {
    tarjeta: Tarjeta,
    bufer: DumbBuffer,
    fb: framebuffer::Handle,
}

impl Pantalla {
    pub fn abrir() -> io::Result<Self> {
        let archivo = std::fs::OpenOptions::new().read(true).write(true).open("/dev/dri/card0")?;
        let tarjeta = Tarjeta(archivo);
        let recursos = tarjeta.resource_handles()?;
        let monitor = recursos
            .connectors()
            .iter()
            .filter_map(|&c| tarjeta.get_connector(c, true).ok())
            .find(|c| c.state() == connector::State::Connected && !c.modes().is_empty())
            .ok_or_else(|| io::Error::other("no hay ningún monitor conectado"))?;
        // El NC10 es 1024 × 600; si el monitor no lo ofrece, se usa su primer modo.
        let modo = *monitor
            .modes()
            .iter()
            .find(|m| m.size() == (1024, 600))
            .unwrap_or(&monitor.modes()[0]);
        let salida: crtc::Handle = monitor
            .encoders()
            .iter()
            .filter_map(|&e| tarjeta.get_encoder(e).ok())
            .find_map(|e| recursos.filter_crtcs(e.possible_crtcs()).first().copied())
            .ok_or_else(|| io::Error::other("el monitor no tiene salida disponible"))?;

        let (ancho, alto) = modo.size();
        let bufer = tarjeta.create_dumb_buffer((ancho.into(), alto.into()), DrmFourcc::Xrgb8888, 32)?;
        let fb = tarjeta.add_framebuffer(&bufer, 24, 32)?;
        tarjeta.set_crtc(salida, Some(fb), (0, 0), &[monitor.handle()], Some(modo))?;
        Ok(Pantalla { tarjeta, bufer, fb })
    }

    pub fn tamano(&self) -> (u32, u32) {
        self.bufer.size()
    }

    pub fn mostrar(&mut self, lienzo: &Lienzo) -> io::Result<()> {
        let paso = self.bufer.pitch() as usize;
        let (ancho, alto) = self.tamano();
        {
            let mut mapa = self.tarjeta.map_dumb_buffer(&mut self.bufer)?;
            let bytes: &mut [u8] = mapa.as_mut();
            for (y, fila) in lienzo.puntos.chunks_exact(ancho as usize).enumerate() {
                let destino = &mut bytes[y * paso..y * paso + ancho as usize * 4];
                for (d, p) in destino.chunks_exact_mut(4).zip(fila) {
                    d.copy_from_slice(&p.to_le_bytes());
                }
            }
        }
        // Algunos controladores solo actualizan lo que se les avisa; otros no lo admiten.
        let todo = ClipRect::new(0, 0, ancho as u16, alto as u16);
        let _ = self.tarjeta.dirty_framebuffer(self.fb, &[todo]);
        Ok(())
    }
}
