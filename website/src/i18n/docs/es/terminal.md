# Terminal de Tulpa

La pestaña **Tulpa Terminal** del panel inferior es un REPL de `tulpa` en vivo, iniciado en la carpeta del proyecto y acoplado junto a la consola.

## Modos de entrada

| Escribes | Qué pasa |
|---|---|
| cualquier código Tulpa | Se evalúa en el REPL. La entrada de varias líneas continúa con un indicador `...`. |
| `$ <args>` | Ejecuta un comando `tulpa`, por ejemplo `$ check main.rav`, `$ verify lib/pinn.rav`, `$ graph main.rav`. |
| `! <cmd>` | Ejecuta un comando del shell (`$SHELL -c` en Linux/macOS, `cmd /c` en Windows). |
| `:clear` / `clear` / `cls` | Limpia la vista. |
| `:restart` / `:reset` | Reinicia el REPL. |

Mientras se ejecuta una tarea `$` o `!`, todo lo que escribas se envía a su entrada estándar. Cada tarea termina con una línea `── exit N`, en verde si es 0 y en rojo si no.

## Desde el editor

Pulsa **Ctrl+Enter** en el editor para enviar la selección actual al REPL. Es una forma rápida de tantear una estructura o comprobar una conversión de unidades sin ejecutar todo el programa.

⟦CODE 0⟧

El REPL también entiende sus propios comandos: `:log`, `:reset` y `:quit`.
