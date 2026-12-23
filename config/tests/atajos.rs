use config::leer;

const ESPERADOS: [(&str, &str); 55] = [
    ("Mod4+Return", "exec terminal"),
    ("Mod4+Shift+q", "kill"),
    ("Mod4+d", "exec buscador"),
    ("Mod4+Shift+c", "reload"),
    ("Mod4+Shift+e", "exit"),
    ("Mod4+h", "focus left"),
    ("Mod4+j", "focus down"),
    ("Mod4+k", "focus up"),
    ("Mod4+l", "focus right"),
    ("Mod4+Left", "focus left"),
    ("Mod4+Down", "focus down"),
    ("Mod4+Up", "focus up"),
    ("Mod4+Right", "focus right"),
    ("Mod4+Shift+h", "move left"),
    ("Mod4+Shift+j", "move down"),
    ("Mod4+Shift+k", "move up"),
    ("Mod4+Shift+l", "move right"),
    ("Mod4+Shift+Left", "move left"),
    ("Mod4+Shift+Down", "move down"),
    ("Mod4+Shift+Up", "move up"),
    ("Mod4+Shift+Right", "move right"),
    ("Mod4+0", "workspace number 0"),
    ("Mod4+1", "workspace number 1"),
    ("Mod4+2", "workspace number 2"),
    ("Mod4+3", "workspace number 3"),
    ("Mod4+4", "workspace number 4"),
    ("Mod4+5", "workspace number 5"),
    ("Mod4+6", "workspace number 6"),
    ("Mod4+7", "workspace number 7"),
    ("Mod4+8", "workspace number 8"),
    ("Mod4+9", "workspace number 9"),
    ("Mod4+Shift+0", "move container to workspace number 0"),
    ("Mod4+Shift+1", "move container to workspace number 1"),
    ("Mod4+Shift+2", "move container to workspace number 2"),
    ("Mod4+Shift+3", "move container to workspace number 3"),
    ("Mod4+Shift+4", "move container to workspace number 4"),
    ("Mod4+Shift+5", "move container to workspace number 5"),
    ("Mod4+Shift+6", "move container to workspace number 6"),
    ("Mod4+Shift+7", "move container to workspace number 7"),
    ("Mod4+Shift+8", "move container to workspace number 8"),
    ("Mod4+Shift+9", "move container to workspace number 9"),
    ("Mod4+b", "splith"),
    ("Mod4+v", "splitv"),
    ("Mod4+s", "layout stacking"),
    ("Mod4+w", "layout tabbed"),
    ("Mod4+e", "layout toggle split"),
    ("Mod4+f", "fullscreen toggle"),
    ("Mod4+a", "focus parent"),
    ("Mod4+r", "mode resize"),
    ("Mod4+Shift+minus", "move scratchpad"),
    ("Mod4+minus", "scratchpad show"),
    ("Mod4+Shift+space", "floating toggle"),
    ("Mod4+space", "focus mode_toggle"),
    ("XF86MonBrightnessDown", "exec brillo bajar"),
    ("XF86MonBrightnessUp", "exec brillo subir"),
];

#[test]
fn el_archivo_por_defecto_trae_exactamente_estos_atajos() {
    let (c, avisos) = leer(include_str!("../por_defecto.conf")).unwrap();
    assert!(avisos.is_empty(), "{avisos:?}");
    for (tecla, orden) in ESPERADOS {
        assert_eq!(c.atajos.get(tecla).map(String::as_str), Some(orden), "{tecla}");
    }
    assert_eq!(c.atajos.len(), ESPERADOS.len());
}
