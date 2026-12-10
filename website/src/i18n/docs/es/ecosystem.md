# Cómo encaja todo

Todos los productos del ecosistema Tulpa ejecutan el mismo lenguaje. Hay una única implementación de Tulpa, en el repositorio de Tulpa, y cada producto la integra en lugar de reimplementarla:

| Producto | Cómo ejecuta Tulpa |
|---|---|
| **Tulpa** (la CLI) | Binario nativo compilado desde el repositorio de Tulpa, con el intérprete, la VM de bytecode y el backend LLVM |
| **.RAV IDE** | Incluye el binario `tulpa` y se comunica con él mediante `tulpa lsp`, el REPL y el puente de cosimulación |
| **Tulpa Field** | Enlaza el runtime de Tulpa en las apps de Android e iOS, así que funciona sin conexión |
| **TulpaTutor** | Compila el runtime de Tulpa a WebAssembly, así que el curso funciona en el navegador y en las apps sin servidor |
| **Tulpa AI** | Ejecuta `tulpa check`, `run`, `test` y `prove` en un entorno aislado para verificar lo que escribe el modelo |

Así, un programa que funciona en un sitio funciona en los demás, y los ejemplos de esta documentación, de las lecciones de TulpaTutor y de la guía de Tulpa Field se comprueban con la cadena de herramientas real en CI.

## ¿Cuál debo usar?

| Quieres | Usa |
|---|---|
| Aprender el lenguaje desde cero | [TulpaTutor](tutor.md): lecciones, ejercicios y un entorno de pruebas, nada que instalar |
| Escribir y probar software robótico en un ordenador | [.RAV IDE](hermisim.md), o la [CLI](cli.md) con la [extensión del editor](editors.md) |
| Simular un robot con física | La [cosimulación de .RAV IDE](cosimulation.md) en el escritorio, o [Tulpa Field](android-sim.md) en un teléfono |
| Programar los sensores de tu teléfono | [Tulpa Field y el módulo `phone::`](android-phone.md) |
| Compilar firmware para una Pico o un ESP32 | Los [destinos embebidos](embedded.md) de la CLI, o **Build Firmware for Board…** en .RAV IDE |
| Obtener ayuda para escribir o corregir Tulpa | [Tulpa AI](ai.md) |
| Ejecutar comprobaciones en CI | La CLI, más el [ejecutor sin interfaz de .RAV IDE](headless.md) para la cosimulación |

## El flujo de trabajo

1. **Aprende** en TulpaTutor, en la web o en tu teléfono.
2. **Construye** en .RAV IDE en el escritorio o en Tulpa Field fuera de casa, con Tulpa AI para escribir o corregir código.
3. **Simula y verifica**: contratos y `tulpa verify`, `tulpa prove`, física determinista, chips emulados y cosimulación MuJoCo.
4. **Entrega** con `tulpa build` y `tulpa deploy`: ejecutables nativos, paquetes autónomos y firmware para RP2040, ESP32, Cortex-M y RISC-V.

## Versiones

Las versiones avanzan a la par. Cuando Tulpa publica una versión nueva, .RAV IDE, Tulpa Field y TulpaTutor pasan a ese runtime, y esta documentación se actualiza con ellos. La [hoja de ruta](roadmap.md) indica qué añadió cada versión, y la [página de descargas](../download.html) siempre tiene las últimas compilaciones.

## Licencias

Tulpa, .RAV IDE, Tulpa Field y TulpaTutor tienen el código disponible bajo la Business Source License 1.1. Tulpa AI está en vista previa pública: chat web gratuito y suscripción Pro para el agente y las herramientas. Consulta [Licencias](licensing.md).
