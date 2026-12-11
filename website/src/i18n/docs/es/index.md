# Introducción

<img src="../assets/img/tulpa-logo-768.webp" alt="Tulpa" width="220" style="border-radius:16px;margin:0 0 8px">

Te damos la bienvenida a la documentación de **Tulpa**, un lenguaje de programación de estilo Python e impulsado por Rust para robótica, sistemas embebidos y computación física, y de los productos construidos a su alrededor.

La idea central de Tulpa es que el software que interactúa con el mundo físico debe poder expresar las reglas de ese mundo. Las unidades de medida, los contratos de ingeniería, las máquinas de estados, las reglas reactivas, las restricciones de tiempo y las envolventes de seguridad forman parte del propio lenguaje, no de bibliotecas externas.

## El ecosistema

| Producto | Qué es | Dónde funciona | Versión |
|---|---|---|---|
| **Tulpa** | El lenguaje y sus herramientas: intérprete, VM de bytecode, compilador LLVM, VM para firmware, LSP | Linux, macOS, Raspberry Pi, RP2040, ESP32 | 3.7.0 |
| **.RAV IDE** | IDE de escritorio y suite de simulación: cosimulación MuJoCo, telemetría, demostraciones, despliegue | Instalador para Windows; Linux y macOS desde el código fuente | 2.7.1 |
| **Tulpa Field** | Todo el runtime en tu teléfono: editor, sensores, cosimulación 3D, REPL | Android 8.0+, iOS 16+ | 1.6.0 |
| **TulpaTutor** | Curso interactivo sobre el runtime real compilado a WebAssembly | Web, Android, iOS | 1.1.0 |
| **Tulpa AI** | Asistente agéntico que escribe, corrige y explica Tulpa y lo comprueba con el compilador | Web, Android, iOS (vista previa pública) | 0.2.0 |

[Cómo encaja todo](ecosystem.md) explica qué producto usar en cada caso y cómo comparten la misma cadena de herramientas.

## Cómo está organizada esta documentación

| Sección | Qué encontrarás |
|---|---|
| **Primeros pasos** | Instalar las herramientas y el IDE, escribir y ejecutar tu primer programa, y cómo encajan los productos. |
| **Lenguaje Tulpa** | La guía completa del lenguaje, las bibliotecas, la integración de dispositivos, el SDK de controladores, los destinos nativos y embebidos (RP2040, ESP32), la autonomía, el middleware Tulpa Link, la simulación y las demostraciones, la CLI y la configuración del editor, además de una galería de ejemplos ejecutables. |
| **.RAV IDE** | Un recorrido por el IDE, los archivos de proyecto y las configuraciones de ejecución, el protocolo de cosimulación, la telemetría, el terminal integrado, el uso sin interfaz en CI y el proyecto incluido del humanoide Morty. |
| **Tulpa Field** | Instalación en Android e iOS, el módulo `phone::`, la cosimulación 3D y la compilación de las apps. |
| **TulpaTutor** y **Tulpa AI** | Qué cubre cada uno y cómo funciona. |
| **Proyecto** | Hoja de ruta, licencias y cómo contribuir a esta documentación. |

> [!TIP]
> ¿Eres nuevo? Lee el [inicio rápido](quickstart.md) y luego echa un vistazo a las secciones de la [guía del lenguaje](language-guide.md) sobre **unidades**, **máquinas de estados** y **envolventes de seguridad**. Son lo que hace diferente a Tulpa. Si prefieres aprender de forma interactiva, [TulpaTutor](tutor.md) funciona en tu navegador.

## Repositorios de código

- [Tulpa](https://github.com/LoQiseaking69/Tulpa): el lenguaje, las herramientas, la biblioteca estándar y la extensión de VS Code.
- [dotRAV_IDE](https://github.com/LoQiseaking69/dotRAV_IDE): el IDE, el cosimulador, el instalador para Windows y el proyecto Morty.
- [TulpaTutor](https://github.com/LoQiseaking69/TulpaTutor): el curso interactivo para web, Android e iOS.
- Tulpa Field está en este repositorio, en `android/` e `ios/`.
