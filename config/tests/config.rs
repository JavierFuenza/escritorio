use config::{leer, Color, Config, DemasiadoGrande, Motivo};

const EJEMPLO: &str = "\
# mi configuración
set $mod Mod4
bindsym $mod+Return exec terminal
bindsym $mod+Shift+q kill
workspace_layout tabbed
gaps inner 4
default_border pixel 2
client.focused #ffb000 #17120a #ffb000
";

#[test]
fn lee_el_ejemplo() {
    let (c, avisos) = leer(EJEMPLO).unwrap();
    assert!(avisos.is_empty());
    assert_eq!(c.atajos["Mod4+Return"], "exec terminal");
    assert_eq!(c.atajos["Mod4+Shift+q"], "kill");
    assert!(c.pestanas);
    assert_eq!((c.espacio, c.borde), (4, 2));
    let naranja = Color { r: 255, g: 176, b: 0 };
    assert_eq!(c.color_foco.unwrap()[0], naranja);
}

#[test]
fn una_linea_mala_no_rompe_las_demas() {
    let texto = "gaps inner 4\nhola\nbindsym x\ngaps inner 999\nclient.focused rojo a b\ndefault_border pixel 1";
    let (c, avisos) = leer(texto).unwrap();
    assert_eq!((c.espacio, c.borde), (4, 1));
    let lo: Vec<_> = avisos.into_iter().map(|a| (a.linea, a.motivo)).collect();
    assert_eq!(lo, [(2, Motivo::Desconocida), (3, Motivo::Incompleta), (4, Motivo::Numero), (5, Motivo::Color)]);
}

#[test]
fn las_variables_se_reemplazan_por_palabra_completa() {
    let (c, _) = leer("set $m Mod4\nset $mod Mod1\nbindsym $mod+a focus $m\n").unwrap();
    assert_eq!(c.atajos["Mod1+a"], "focus Mod4");
}

#[test]
fn el_ultimo_atajo_gana() {
    let (c, _) = leer("bindsym a kill\nbindsym a reload").unwrap();
    assert_eq!(c.atajos["a"], "reload");
}

#[test]
fn vacio_y_enorme() {
    assert_eq!(leer("").unwrap(), (Config::default(), vec![]));
    assert_eq!(leer(&"#".repeat(65537)), Err(DemasiadoGrande));
    assert!(leer(&"x\n".repeat(30000)).unwrap().1.len() == 100);
}
