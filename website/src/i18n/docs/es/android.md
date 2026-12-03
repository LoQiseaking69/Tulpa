# Tulpa Field: instalación y recorrido

**Tulpa Field** es el IDE de Tulpa para Android e iOS. Ejecuta todo el runtime de Tulpa en el teléfono, sin conexión: el intérprete y la VM de bytecode, las unidades, los contratos, las máquinas de estados, las señales y reglas de tiempo, y las bibliotecas `std/`. Añade tres cosas que el escritorio no puede darte: los sensores del propio teléfono como dispositivo programable, física MuJoCo con vista 3D en tu bolsillo y un editor pensado para el tacto.

## Instalación

### Android

1. En tu teléfono, descarga el APK desde la [página de Tulpa Field](../android.html) o desde la [lista de versiones](https://github.com/LoQiseaking69/Tulpa/releases?q=field).
2. Ábrelo. Android pide una vez permiso para instalar desde tu navegador o gestor de archivos.
3. Instálalo y abre **Tulpa Field**. Las versiones posteriores se instalan encima.

Las versiones están firmadas por HermiTech LLC. Para comprobar una descarga, compara la huella del certificado (`apksigner verify --print-certs TulpaField-*.apk`) con:

⟦CODE 0⟧

**Requisitos:** Android 8.0 (API 26) o posterior, arm64 / armv7 / x86_64, OpenGL ES 3.0.

### iPhone y iPad

Cada versión incluye también `TulpaField-<version>.ipa`. No necesitas cuenta de Apple Developer: el IPA tiene firma ad hoc y una herramienta de instalación lateral lo vuelve a firmar con tu Apple ID gratuito.

1. Instala [AltStore](https://altstore.io) o [SideStore](https://sidestore.io), o usa [Sideloadly](https://sideloadly.io) en un ordenador.
2. En AltStore/SideStore, añade la fuente `https://github.com/LoQiseaking69/Tulpa/releases/download/field-v<version>/altstore-source.json`, o abre en la app el IPA descargado. En Sideloadly, arrastra el IPA e inicia sesión.
3. Confía en tu Apple ID en Ajustes › General › VPN y gestión de dispositivos, y activa el Modo de desarrollador cuando iOS lo pida.

Apple limita los Apple ID gratuitos a 3 apps instaladas lateralmente, y la firma dura 7 días; AltStore y SideStore la renuevan en segundo plano. TrollStore instala el IPA de forma permanente en las versiones de iOS que admite. **Requisitos:** iOS 16 o posterior, arm64, Metal. Detalles y compilación desde el código fuente: [ios/README.md](https://github.com/LoQiseaking69/Tulpa/blob/main/ios/README.md).

## Las pestañas

| Pestaña | Qué hace |
|-----|--------------|
| **Home** | la página de bienvenida: continuar el último archivo, inicios rápidos, proyectos recientes |
| **Code** | el editor |
| **Run** | consola, gráficas e indicadores en vivo, entrada del programa, detener |
| **Sim** | la vista 3D de MuJoCo y la cosimulación |
| **REPL** | una sesión interactiva de Tulpa |
| **Learn** | la biblioteca de ejemplos y la guía integrada |

El botón de cuadrícula de la barra superior abre los instrumentos: **Sensors**, **Machines**, **Verify & tests**, **Bytecode** y **Settings**.

## El editor

- Coloreado de sintaxis, diagnósticos en vivo (subrayado rojo y marcas en el margen) y un contador ⚠ que lista todos los problemas.
- Franja de autocompletado sobre el teclado: palabras clave, tus propios nombres y los miembros de `module::` (escribe `phone::` para ver todos los sensores).
- Inspeccionar, ir a la definición, esquema, buscar/reemplazar, deshacer/rehacer.
- Una fila de teclas con `{ } ( ) [ ] => : " . |`, teclas de cursor, Tab y teclas de unidades (`[m]`, `[s]`, `[deg]`; mantén pulsado para ver la paleta completa).
- Sangría automática y cierre de paréntesis. Los archivos se guardan solos al ejecutar o cambiar de pantalla.

## Ejecución, gráficas e indicadores

Los programas se ejecutan en su propio hilo con una pila grande; **Stop** interrumpe limpiamente los bucles, `sleep` y `every!`. La consola convierte los errores en enlaces a la línea que falla. `tlm::plot` dibuja gráficas en vivo, `phone::gauge` pone lecturas grandes en pantalla, `tlm::event` marca la línea de tiempo y `tlm::artifact` ofrece los archivos generados (un CSV, una forma de onda VCD) para compartirlos. **Virtual time** ejecuta la lógica de tiempo con un reloj simulado.

## Simulación 3D y cosimulación

MuJoCo se ejecuta en el dispositivo. La pestaña **Sim** muestra el modelo cargado en 3D (arrastra para girar, dos dedos para desplazar, pellizca para hacer zoom, doble toque para encuadrar), lo ejecuta libremente, lo reinicia y lo empuja. Los programas que llaman a `cosim::connect()` lo controlan al mismo paso. Consulta [Simulación 3D y cosimulación](android-sim.html) para los detalles.

## Tu teléfono como dispositivo

El módulo `phone::` lee el acelerómetro, el giroscopio, el magnetómetro, la orientación, la luz, el barómetro, la proximidad, la batería, los pasos y el GPS como magnitudes con unidades comprobadas, y controla la vibración, la linterna, la voz, los tonos, los avisos y las notificaciones. Consulta [el módulo phone::](android-phone.html).

## Máquinas, verificación y el REPL

- **Machines** dibuja cada `machine` del archivo abierto como un grafo de estados. Toca un estado para saltar a él; copia el diagrama como Mermaid.
- **Verify & tests** somete a fuzzing cada función con una cláusula `ensure` o un tipo de retorno, reduce los fallos a un contraejemplo mínimo que puedes reproducir en el REPL y ejecuta los bloques `define_test!`.
- **REPL** mantiene una sesión abierta, con historial, *load file*, interrupción y reinicio.

## Aprender

La **Library** tiene 37 ejemplos ejecutables: los del propio lenguaje (incluidos la demo del SDK de controladores, la misión de autonomía, la flota de Tulpa Link y el rover simulado), 16 escritos para el teléfono (entre ellos *Your phone as an Imu*, que implementa la interfaz `Imu` de `std/driver` sobre los sensores del teléfono) y dos proyectos de cosimulación (un carro con péndulo y el humanoide Morty Mk II completo, que camina), además de un recorrido paso a paso por `std/walker`. La **Guide** tiene capítulos sobre cada parte de la app más la referencia completa del lenguaje; cada bloque de código Tulpa tiene un botón **Run**.

## Proyectos y compartir

Los proyectos son carpetas en el almacenamiento de la app. Empieza uno desde una plantilla o desde cualquier ejemplo, abre archivos `.rav` compartidos desde otras apps (llegan a **Inbox**) y comparte un archivo o un proyecto entero como `.zip`.
