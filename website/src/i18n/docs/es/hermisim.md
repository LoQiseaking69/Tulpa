# Recorrido por el IDE

> [!NOTE]
> .RAV IDE se llamaba **HermiSim** hasta la versión 2.3. La versión 2.4 actualiza una instalación de HermiSim en su sitio y conserva los proyectos y ajustes existentes.

.RAV IDE es un banco de trabajo de ingeniería para escribir software robótico en Tulpa y probarlo en una sola ventana: física MuJoCo controlada al mismo paso desde programas Tulpa, modelos RTL con precisión de ciclo en un visor de formas de onda, placas descritas como código y telemetría en vivo.

![.RAV IDE ejecutando el proyecto Morty en el cosimulador](../assets/img/screens/02_cosim.webp)

## Disposición

| Zona | Qué contiene |
|---|---|
| **Barra de herramientas** | El selector de destino (archivo actual o una configuración de ejecución del proyecto), **▶ Run**, **■ Stop**, **Test**, **Verify**, **Build**, **Diagram** y el control deslizante de velocidad de la simulación. |
| **Explorador / Esquema** | El árbol del proyecto y un esquema de constantes, funciones, estructuras y máquinas (con sus estados) del archivo abierto. |
| **Editor** | Editor de Tulpa con pestañas, resaltado de sintaxis y un cliente del servidor de lenguaje. |
| **Simulador** | La vista de MuJoCo, el tiempo simulado y el número de pasos, los controles de cámara y los botones **Shove**. A su lado hay una pestaña **Sensors**. |
| **Panel inferior** | **Console**, **Tulpa Terminal**, **Problems**, **Telemetry** y **Logs**. |
| **Barra de estado** | Estado de ejecución, texto de `tlm::status`, backend, posición del cursor y versión de la cadena de herramientas. |

## Editor

- Resaltado de sintaxis para archivos `.rav` y `.tlp`.
- Un cliente de `tulpa lsp`: diagnósticos en vivo (incluidas incoherencias de unidades), información al pasar el ratón, autocompletado, sugerencias para nombres no definidos, símbolos del documento e ir a la definición.
- Esquema, buscar/reemplazar y varias pestañas.

![El editor con diagnósticos y esquema](../assets/img/screens/01_editor.webp)

## Ejecutar código

Un solo botón **▶ Run** ejecuta lo que esté seleccionado en el selector de destino:

- **Current file** ejecuta el archivo abierto. Si el programa llama a `cosim::connect()`, se inicia automáticamente una sesión de MuJoCo.
- Una **configuración de ejecución del proyecto** de `ravide.json`. Consulta [Proyectos y configuraciones de ejecución](projects.md).

Los botones **Test**, **Verify**, **Build**, **Native** y **Diagram** de la barra de herramientas corresponden a `tulpa test`, `tulpa verify`, `tulpa build`, Run Natively y el visor de máquinas.

Con Tulpa 3.3 o posterior, el menú **Run** tiene además estos comandos:

- **Run Natively** (Ctrl+Shift+F5) compila todo el programa con `tulpa build --target sim --exe` y ejecuta el binario en la consola.
- **Build Firmware for Board…** (Ctrl+Shift+B) te deja elegir un destino como RP2040, ESP32, ESP32-S2/S3/C3/C6, Cortex-M o RISC-V y después ejecuta `tulpa build --target`.
- **New Firmware Project…** crea un proyecto de Pico SDK o ESP-IDF con `tulpa new` y lo abre.

Estos comandos necesitan clang 14 o posterior. Consulta [Destinos nativos y embebidos](embedded.md).

Con Tulpa 3.4 o posterior (.RAV IDE 2.2):

- **Prove Contracts** (Ctrl+Alt+P, o el botón **Prove** de la barra de herramientas) ejecuta `tulpa prove` sobre el archivo actual. El panel **Proofs** lista cada obligación por función, marcada como demostrada, refutada (con el contraejemplo) o no demostrada. Haz doble clic en una fila para saltar al código. Consulta [Demostrar la seguridad](safety.md).
- **Deploy Project to Board…** ejecuta `tulpa deploy` sobre el proyecto de firmware abierto. Elige una prueba en seco, solo compilar, o compilar y grabar. Consulta [Simulación y verificación](simulation.md).
- **Bundle Standalone Executable** ejecuta `tulpa bundle`, que crea un único ejecutable con todo el lenguaje.
- El panel **Network** lista los nodos de [Tulpa Link](link.md) de tu red local con sus temas y servicios. Elige el dominio y pulsa Refresh o marca la actualización automática.

Con Tulpa 3.5 o posterior (.RAV IDE 2.3):

- **Build Firmware for Board…** acepta cualquier programa. Si cabe en el compilador estático, se convierte en código nativo; si no, se compila sobre la VM de Tulpa para firmware. La salida de la compilación indica cuál (`dynamic tier: …`). Consulta [todo el lenguaje en un microcontrolador](embedded.md#the-whole-language-on-a-microcontroller).
- **Run on the Firmware VM** (Ctrl+Alt+F5) compila el archivo actual sobre esa misma VM para la placa simulada y lo ejecuta, para que veas lo que hará la placa antes de grabarla.
- **Link Bridge to Board…** ejecuta `tulpa link bridge` en un puerto serie (hosts Linux). Una placa cuyo nodo Tulpa Link use su UART aparece entonces en el panel **Network**. Detenlo con **Stop**.
- El proyecto **Firmware VM lab** de la página de bienvenida tiene un rover con un árbol de comportamiento, una máquina de estados y un nodo Tulpa Link, con configuraciones de ejecución para el intérprete, la VM para firmware y firmware para una Pico y un ESP32-C3.

La página de bienvenida abre también el **Autonomy lab**, un proyecto incluido con un planificador de misiones, una flota de Tulpa Link en una red simulada, un rover simulado mediante chips emulados y un archivo de contratos por demostrar.

## Visores

| Visor | Abre |
|---|---|
| **Telemetry** (panel inferior) | Gráficas pyqtgraph en vivo alimentadas por `tlm::plot`. |
| **Waveforms** (abre un `.vcd`) | Archivos VCD de `std/rtl` (o de cualquier simulador Verilog), con zoom, desplazamiento, cursor y filtrado de señales. |
| **State diagrams** (botón **Diagram**) | Cada `machine` del archivo actual, más su código Mermaid. |
| **BOM / netlist** (abre el CSV) | Tablas para el CSV que exporta `std/eda`. |

<div class="shots">

![Visor de formas de onda](../assets/img/screens/03_vcd.webp)

![Diagramas de máquinas de estados](../assets/img/screens/04_machines.webp)

![Visor de BOM](../assets/img/screens/05_bom.webp)

</div>

Consulta [Telemetría y visores](telemetry.md) para ver cómo los alimentan los programas.

## Visor clásico

El visor de modelos original y el asistente de creación de modelos siguen disponibles:

⟦CODE 0⟧
