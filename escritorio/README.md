# escritorio

Primer escritorio que se puede abrir. Las ventanas son de prueba, sin terminal.

Necesita DRM/KMS (`/dev/dri/card0`) y permiso para leer `/dev/input`.

```sh
cargo +1.82.0 build --release --target i686-unknown-linux-musl
```

Puede correr como primer programa de un equipo virtual (`rdinit=/init`), con el
binario copiado como `init` en un initramfs y un kernel con `DRM_BOCHS` e
`INPUT_EVDEV`. Con `murta.mod=alt` en la línea del kernel, Alt hace de `Mod`.

Todavía no hace: cambiar tamaños, enfocar el grupo, flotar ventanas, brillo ni
recargar la configuración. Al pedirlo, la barra dice «todavía no».
