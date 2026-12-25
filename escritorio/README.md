# escritorio

El escritorio, con una terminal (`../terminal`) en cada ventana.

| Teclas | Qué hacen |
|---|---|
| Mod+Intro | Abre una terminal |
| Mayús+RePág y Mayús+AvPág | Recorren el historial |
| Ctrl+Mayús+V | Pega |
| Ctrl+Mayús+Espacio | Modo copiar: flechas mueven, v marca, Intro copia, Esc sale |
| Ctrl+Mayús+F | Busca en el historial: Intro sigue hacia atrás, Tab pasa a copiar |
| Ctrl más y Ctrl menos | Cambian el tamaño de la letra |

El teclado es latinoamericano; con `murta.teclado=us` en la línea del kernel,
estadounidense.

Necesita DRM/KMS (`/dev/dri/card0`) y permiso para leer `/dev/input`.

```sh
cargo +1.82.0 build --release --target i686-unknown-linux-musl
```

Puede correr como primer programa de un equipo virtual (`rdinit=/init`), con el
binario copiado como `init` en un initramfs y un kernel con `DRM_BOCHS` e
`INPUT_EVDEV`. Con `murta.mod=alt` en la línea del kernel, Alt hace de `Mod`.

Todavía no hace: cambiar tamaños, enfocar el grupo, flotar ventanas, brillo ni
recargar la configuración. Al pedirlo, la barra dice «todavía no».
