# Specs de `escritorio`

Cada archivo es una sola funcionalidad de MurtaOS, con sus pruebas.

| Spec | Archivo | Depende de |
| --- | --- | --- |
| 6.01 | [6.01-reparto.md](6.01-reparto.md) | nada |
| 6.02 | [6.02-arbol.md](6.02-arbol.md) | nada |
| 6.03 | [6.03-foco.md](6.03-foco.md) | 6.02 |
| 6.04 | [6.04-pestanas.md](6.04-pestanas.md) | 6.02 |
| 6.05 | [6.05-escritorios.md](6.05-escritorios.md) | 6.02 |
| 6.06 | [6.06-tamano.md](6.06-tamano.md) | nada |
| 6.07 | [6.07-rapida.md](6.07-rapida.md) | 6.01 |
| 6.08 | [6.08-configuracion.md](6.08-configuracion.md) | nada |
| 6.09 | [6.09-atajos.md](6.09-atajos.md) | 6.08 |
| 6.10 | [6.10-protocolo.md](6.10-protocolo.md) | nada |

## Al escribir un spec nuevo

Salió de probar los primeros cuatro con Haiku.

- Decir en qué orden se revisan los errores.
- Poner un tope a los números y tamaños que llegan de afuera.
- Validar todo nombre o ruta que después se use en el disco.
- Decir qué hacer con lo que falta, lo vacío y el código de ejemplo de `cargo new`.
- Probar el spec con una solución propia antes de entregarlo.
- Fijar la versión de Rust: la de Buildroot es la 1.82.

## Falta especificar

Salió de revisar estos specs entre sí. Ninguno lo cubre todavía.

- Usar los pesos de 6.06 al calcular posiciones (`Arbol::posiciones` hoy reparte en partes iguales).
- Títulos de todas las pestañas y del apilado.
- Terminal: selección con el panel táctil, contraseña al volver de la suspensión.
- Que el sistema arranque `murta-red` y `murta-servidor` antes del escritorio.
- Guardar los pesos de cada grupo en el árbol, y el modo para cambiar tamaños.
- Pantalla completa.
- Enfocar el grupo que contiene la ventana.
- Quitar los grupos con un solo hijo, que se pueden anidar sin límite.
