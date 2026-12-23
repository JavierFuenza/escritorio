use protocolo::{codificar, decodificar, Error, Mensaje, Mensaje::*, MAXIMO};

fn todos() -> Vec<Mensaje> {
    vec![
        Hola { version: 1, nombre: "visor ñ".into() },
        Ventana { ancho: 1024, alto: 580 },
        Listo { x: 1, y: 2, ancho: 3, alto: 4 },
        Mostrado,
        Tecla { codigo: 70000, pulsada: true },
        Puntero { x: 5, y: 6, botones: 1 },
        Foco { activo: false },
        Titulo { texto: String::new() },
        Capturar { activo: true },
        Cerrar,
    ]
}

#[test]
fn ida_y_vuelta() {
    for m in todos() {
        let b = codificar(&m).unwrap();
        assert_eq!(decodificar(&b), Ok(Some((m, b.len()))));
    }
}

#[test]
fn los_bytes_son_estos() {
    assert_eq!(codificar(&Ventana { ancho: 1024, alto: 580 }).unwrap(), [5, 0, 0, 0, 2, 0, 4, 68, 2]);
    assert_eq!(codificar(&Cerrar).unwrap(), [1, 0, 0, 0, 10]);
}

#[test]
fn a_medias_espera_mas_bytes() {
    let b = codificar(&Hola { version: 1, nombre: "a".into() }).unwrap();
    for n in 0..b.len() {
        assert_eq!(decodificar(&b[..n]), Ok(None), "{n}");
    }
}

#[test]
fn dos_mensajes_seguidos() {
    let mut b = codificar(&Mostrado).unwrap();
    b.extend(codificar(&Cerrar).unwrap());
    let (m, n) = decodificar(&b).unwrap().unwrap();
    assert_eq!(m, Mostrado);
    assert_eq!(decodificar(&b[n..]).unwrap().unwrap().0, Cerrar);
}

#[test]
fn compatible_con_versiones_nuevas() {
    assert_eq!(decodificar(&[1, 0, 0, 0, 200]), Ok(Some((Desconocido { tipo: 200 }, 5))));
    assert_eq!(decodificar(&[3, 0, 0, 0, 7, 1, 99]), Ok(Some((Foco { activo: true }, 7))));
}

#[test]
fn rechaza_lo_malo() {
    assert_eq!(decodificar(&[0, 0, 0, 0]), Err(Error::Largo));
    assert_eq!(decodificar(&[255, 255, 255, 255]), Err(Error::Largo));
    assert_eq!(decodificar(&[2, 0, 0, 0, 2, 0]), Err(Error::Incompleto));
    assert_eq!(decodificar(&[2, 0, 0, 0, 8, 255]), Err(Error::Texto));
    assert_eq!(codificar(&Titulo { texto: "a".repeat(MAXIMO) }), Err(Error::Largo));
}
