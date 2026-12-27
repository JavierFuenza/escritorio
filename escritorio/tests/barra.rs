use std::fs;

use escritorio::estado::{leer, Bateria, Red, Servidor};

#[test]
fn lee_bateria_red_y_servidor_y_aguanta_que_falten() {
    let raiz = std::env::temp_dir().join(format!("murta-barra-{}", std::process::id()));
    let _ = fs::remove_dir_all(&raiz);
    let vacio = leer(&raiz);
    assert_eq!((vacio.bateria, vacio.red, vacio.servidor), (None, Red::Ninguna, None));

    let bat = raiz.join("sys/class/power_supply/BAT0");
    fs::create_dir_all(&bat).unwrap();
    fs::create_dir_all(raiz.join("run/murta")).unwrap();
    fs::write(bat.join("type"), "Battery\n").unwrap();
    fs::write(bat.join("capacity"), "47\n").unwrap();
    fs::write(bat.join("status"), "Charging\n").unwrap();
    fs::write(raiz.join("run/murta/red"), "version=1\ntipo=wifi\nsenal=50\nnombre=casa\n").unwrap();
    fs::write(raiz.join("run/murta/servidor"), "version=1\nestado=viejo\nminutos=12\n").unwrap();
    let e = leer(&raiz);
    assert_eq!(e.bateria, Some(Bateria { carga: 47, cargando: true }));
    assert_eq!(e.red, Red::Wifi(2));
    assert_eq!(e.servidor, Some(Servidor::Viejo(12)));

    fs::write(raiz.join("run/murta/servidor"), "version=2\nestado=ok\n").unwrap();
    assert_eq!(leer(&raiz).servidor, None);
    fs::remove_dir_all(&raiz).unwrap();
}
