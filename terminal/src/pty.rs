//! La pseudoterminal y el proceso que corre en ella.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

fn revisar(r: libc::c_int) -> io::Result<libc::c_int> {
    if r < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(r)
    }
}

pub fn abrir(mut programa: Command, columnas: u16, filas: u16) -> io::Result<(File, Child)> {
    // SAFETY: llamadas sin punteros salvo `nombre`, con su largo correcto.
    let (maestro, ruta) = unsafe {
        let fd = revisar(libc::posix_openpt(
            libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC,
        ))?;
        let maestro = File::from_raw_fd(fd);
        revisar(libc::grantpt(fd))?;
        revisar(libc::unlockpt(fd))?;
        let mut nombre = [0 as libc::c_char; 64];
        if libc::ptsname_r(fd, nombre.as_mut_ptr(), nombre.len()) != 0 {
            return Err(io::Error::last_os_error());
        }
        let ruta = std::ffi::CStr::from_ptr(nombre.as_ptr())
            .to_string_lossy()
            .into_owned();
        (maestro, ruta)
    };
    tamano(&maestro, columnas, filas);
    let esclavo = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(ruta)?;
    programa
        .stdin(Stdio::from(esclavo.try_clone()?))
        .stdout(Stdio::from(esclavo.try_clone()?))
        .stderr(Stdio::from(esclavo));
    // SAFETY: entre `fork` y `exec` solo se llaman funciones seguras ahí.
    unsafe {
        programa.pre_exec(|| {
            revisar(libc::setsid())?;
            revisar(libc::ioctl(0, libc::TIOCSCTTY as _, 0))?;
            Ok(())
        });
    }
    let hijo = programa.spawn()?;
    // SAFETY: `maestro` es un descriptor abierto.
    unsafe { revisar(libc::fcntl(maestro.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK))? };
    Ok((maestro, hijo))
}

/// Avisa el tamaño; el programa recibe `SIGWINCH`.
pub fn tamano(maestro: &File, columnas: u16, filas: u16) {
    let t = libc::winsize {
        ws_row: filas,
        ws_col: columnas,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: `t` vive durante la llamada.
    unsafe { libc::ioctl(maestro.as_raw_fd(), libc::TIOCSWINSZ as _, &t) };
}
