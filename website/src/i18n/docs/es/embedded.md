# Destinos nativos y embebidos

`tulpa build` compila un programa Tulpa completo a código nativo mediante LLVM. Desde la 3.3 eso abarca buena parte del lenguaje:

- estructuras (con invariantes);
- dispositivos;
- máquinas de estados;
- monitores `always`;
- bucles `every!`;
- código de nivel superior.

La salida puede ser un ejecutable autónomo para Linux o el simulador, o un archivo objeto para el firmware de un microcontrolador.

⟦CODE 0⟧

## Destinos

| Destino | Chip / plataforma | Cadena de herramientas para el enlazado final |
|---|---|---|
| `sim` | host, dispositivos simulados, reloj virtual | clang (integrado) |
| `linux` | host, gpiochip v2, i2c-dev, spidev, termios, PWM por sysfs | clang (integrado) |
| `rp2040` | Raspberry Pi Pico (Cortex-M0+) | Pico SDK 2.x |
| `esp32c3`, `esp32c6` | ESP32-C3/C6 (RISC-V) | ESP-IDF 5.x |
| `esp32`, `esp32s2`, `esp32s3` | ESP32 / S2 / S3 (Xtensa) | ESP-IDF 5.x, más el clang de Espressif |
| `cortex-m0`, `cortex-m4f`, `riscv32` | genérico | tu propio código de arranque y tu HAL |

Para ESP32, S2 y S3, Tulpa necesita el clang de Espressif, porque el LLVM oficial no tiene `-mcpu=esp32`. Instálalo con `python $IDF_PATH/tools/idf_tools.py install esp-clang`. `tulpa` lo busca en `~/.espressif/tools/esp-clang` y en `$IDF_TOOLS_PATH`, o puedes definir `TULPA_CLANG`.

Las compilaciones embebidas usan por defecto `-Os -ffunction-sections`. Pasa de `-O0` a `-O3` para cambiarlo.

## Qué se compila de forma nativa

**Valores**
- `int`, `float`, `bool` y magnitudes con unidades (almacenadas como dobles en el SI; las dimensiones se comprueban al compilar)
- literales y parámetros `str`
- arrays de tamaño fijo (con comprobación de límites, y con índices negativos contados desde el final)

**Estructuras**
- campos
- valores por defecto que pueden referirse a campos anteriores
- métodos y métodos estáticos
- invariantes, comprobados tras la construcción, las llamadas a métodos y las escrituras de campos
- `struct S impl Interface`
- parámetros tipados como interfaz

**Dispositivos**
- `GPIO`, `I2C`, `SPI`, `UART`, `PWM`, `Servo`, con los mismos métodos y mensajes de error que el intérprete

**Máquinas de estados**
- estados, eventos con parámetros, guardas, transiciones globales
- `m.state`, `m.send("event")`, `reset()`

**Control**
- `if` / `while` / `for` / `loop`
- `match` sobre números, rangos, alternativas (`1 | 2`), vinculaciones y guardas
- `error("...")`
- `every!(period[, count], { ... })` (con `break`), `repeat!`
- `require` / `ensure`
- `always cond [else { ... }]`, que se vuelve a comprobar tras cada llamada a dispositivo, escritura de campo, escritura global y transición

**Llamadas**
- argumentos por defecto, argumentos con nombre, llamadas entre funciones y métodos
- `time::sleep/millis/micros`, funciones matemáticas integradas, `implements()`

**Salida**
- `print`, f-strings, `format(x, ".3f")`
- `q.to("unit")` al imprimir

**Módulos**
- `from "std/drivers/mpu6050" import Mpu6050` y los alias de módulos se aplanan en una única unidad de compilación

**Fuera del subconjunto estático**
- diccionarios
- clausuras y lambdas
- `try` / `catch`
- tareas y señales
- reglas `when`
- `match` con patrones de lista
- construcción de cadenas más allá de imprimir

Cada función que se omite aparece con el motivo. Un programa cuyo nivel superior use estas funciones se puede desplegar igualmente en todas partes:

- en un destino de microcontrolador, `tulpa build` pone todo el programa sobre la [VM de Tulpa para firmware](#the-whole-language-on-a-microcontroller);
- en destinos con sistema operativo (`sim`, `linux` o sin `--target`), `--exe` recurre a un [paquete](#the-whole-language-in-one-executable).

## Todo el lenguaje en un microcontrolador

⟦CODE 1⟧

Cuando el programa de nivel superior de una compilación de firmware no cabe en el compilador estático, Tulpa lo compila a T-code, una forma compacta en árbol del programa, y el archivo objeto lleva eso en lugar de código máquina. `tulpa_dyn.c`, la VM de Tulpa para firmware, lo ejecuta. La VM es C11 portable sin dependencias más allá de la biblioteca de C; `tulpa new` y `tulpa runtime` la escriben junto a `tulpa_rt.c`, las plantillas de proyecto ya la compilan y el enlazador la descarta del firmware que no la necesita (un parpadeo estático para la Pico se queda en 48 KB).

Allí funciona todo el lenguaje: diccionarios, listas y cadenas (UTF-8), clausuras, `try` / `catch`, `match` con todos los patrones, estructuras con invariantes y sobrecarga de operadores, interfaces, máquinas de estados, señales, reglas `when` / `always` / `after … within`, tareas, macros, contratos, unidades de medida (incluidas las construidas a partir de cadenas en tiempo de ejecución), módulos, los dispositivos, `pack::` y `json::`, y la biblioteca estándar escrita en Tulpa: `std/plan`, `std/link`, `std/frame`, `std/driver` y sus controladores, `std/world`, `std/verify`, `std/lipm`, `std/topics`, `std/rtl` y, en las compilaciones para la placa simulada, `std/emu`.

**El mismo comportamiento, comprobado.** La VM se prueba contra el intérprete: los programas de `tests/dyn/` y los ejemplos deben imprimir la misma salida en ambos, en el host y en QEMU como código Cortex-M0 con los 256 KB de RAM del RP2040 y como RV32IMC (el juego de instrucciones del ESP32-C3). `tulpa build --target sim --exe --dynamic app.rav -o app` compila cualquier programa sobre la VM en tu ordenador, para que puedas ejecutar exactamente lo que ejecutará la placa.

**Coste.**

| | Cortex-M0, `-Os` |
|---|---|
| Código de la VM (`tulpa_dyn.c`) | 107 KB de flash |
| Firmware completo con el formateo de flotantes y las matemáticas de la biblioteca de C | unos 200 KB de flash más el programa |
| Programa | unos 23 bytes de flash por nodo sintáctico (`std/plan` ocupa 64 KB y `std/link` 28 KB); se lee en su sitio y nunca se copia a la RAM |
| RAM fija | 38 KB (una pila de valores de 2048 posiciones; `-DTULPA_DYN_STACK=N` la cambia) |
| Montículo | lo que necesiten los objetos vivos del programa; la basura se recoge en las llamadas y en las iteraciones de los bucles |

Una Pico (2 MB de flash, 264 KB de RAM) ejecuta con holgura un programa que importa `std/plan` y `std/link`. Se ejecuta aproximadamente a la velocidad de la VM de bytecode de escritorio en relación con la misma CPU, que es mucho más lento que el código nativo estático: pon un bucle de control que tenga que funcionar a kilohercios en un programa que quepa en el subconjunto estático.

**Ajustes** (definiciones de compilación para `tulpa_dyn.c`):

| Definición | Por defecto en un microcontrolador | Significado |
|---|---|---|
| `TULPA_DYN_STACK` | 2048 | posiciones de la pila de valores, de 16 bytes cada una |
| `TULPA_DYN_C_STACK` | 24576 (44000 en las plantillas de Pico y ESP-IDF) | bytes de pila de C que puede usar la VM; al superarlos, una llamada falla con un error `stack overflow` capturable en lugar de corromper la memoria. Una llamada Tulpa anidada cuesta unos 600 bytes, así que 24 KB permiten unos 40 niveles. Da al hilo algo más que esto (las plantillas fijan `PICO_STACK_SIZE` y `CONFIG_ESP_MAIN_TASK_STACK_SIZE` en 48 KB) |
| `TULPA_DYN_GC_BYTES` | 12288 | asignación mínima entre recolecciones de basura |
| `TULPA_DYN_DEPTH` | 2500 | llamadas Tulpa anidadas (en un microcontrolador la pila de C se agota antes) |

**Lo que se queda en el host.** Una compilación se detiene con un error que indica la línea cuando un programa usa:

- `nn::`, `cosim::`, `phone::`, los módulos de bus de campo (`BLE::`, `CAN::`, Modbus) y sus equivalentes `sim::`, `json::load` / `json::save`;
- ganchos `sim::` en una compilación para hardware real. `sim::gpio_input`, `gpio_level`, `i2c_set`, `i2c_get`, `spi_respond`, `uart_feed`, `advance` y `backend` existen en la placa simulada.

Estas fallan en tiempo de ejecución con un error capturable: `input()`, `read_file()` / `write_file()` / `append_file()` y `check()` (el fuzzing de contratos corresponde a `tulpa test` y `tulpa deploy`, que se ejecutan antes de compilar el firmware). Los bloques `define_test!` se omiten, `dbg!` no imprime nada y las llamadas `tlm::` no hacen nada.

Otras diferencias con el intérprete:

- Un programa se compila estáticamente o se ejecuta en la VM, como un todo. No se admite mezclar ambos en una misma imagen de firmware.
- El reloj cuenta microsegundos enteros, mientras que el reloj virtual del intérprete es un flotante, así que una marca de tiempo impresa tras cientos de esperas de 1 ms puede diferir en un milisegundo.
- Un error no capturado imprime `tulpa: runtime error at line N: …` y llama a `tulpa_hal_panic`.
- La recursión descontrolada termina en `stack overflow` o `value stack overflow` a una profundidad fijada por la memoria de la placa, no a las 2500 llamadas del intérprete.
- `I2C::scan()` devuelve una lista vacía en la placa simulada.

**Tulpa Link.** La VM contiene un nodo Tulpa Link completo (descubrimiento, temas tipados, entrega fiable y persistente, servicios, parámetros), así que `import "std/link"` funciona en firmware. Los nodos sobre UDP y UART se cifran de extremo a extremo, como los nodos del host: la identidad de la placa se incluye con `tulpa build --link-identity <key file>`, y `tulpa_hal_random()` del port de la HAL proporciona las claves efímeras. Consulta [Tulpa Link en un microcontrolador](link.md#on-a-microcontroller) y [Firmware](link.md#firmware).

## Todo el lenguaje en un ejecutable

⟦CODE 2⟧

Un paquete es el runtime de Tulpa con tu programa y todos los módulos que importa (incluido `std/`) empaquetados en un solo archivo. No necesita nada instalado y ejecuta todas las funciones del lenguaje: diccionarios, clausuras, tareas, `std/plan`, `std/link`, `nn::`. Los argumentos después del nombre del ejecutable llegan al programa como `ARGS`.

Qué vía usar:

| Destino | El programa cabe en el subconjunto nativo | El programa usa funciones dinámicas |
|---|---|---|
| Escritorio, Raspberry Pi, otros Linux | `tulpa build --exe` (código nativo estático) | `tulpa bundle`, o `tulpa build --exe`, que recurre a un paquete |
| RP2040, ESP32, Cortex-M, RISC-V | `tulpa build --target <board>` (código nativo estático) | el mismo comando: el programa se ejecuta en la [VM de Tulpa para firmware](#the-whole-language-on-a-microcontroller) |

`tulpa deploy` recorre todo el camino para un proyecto de `tulpa new`: demostrar, comprobar en el simulador, compilar con el SDK de la placa y grabar. Consulta [Simulación y verificación](simulation.md).

**Unidades de visualización.** El intérprete recuerda la unidad de visualización de cada magnitud, así que `1[deg]` se imprime como `1 deg`. El código nativo almacena valores en el SI, así que imprime `0.0174533 rad` a menos que escribas `.to("deg")`. Los valores, las comparaciones y las comprobaciones de contratos son idénticos en ambos casos.

## Proyectos de firmware

`tulpa new <dir> --board <board>` escribe tres cosas:

- `app.rav`: una máquina de estados que hace parpadear un LED, con una envolvente `always` y un bucle `every!`. Pruébala primero con `tulpa --virtual-time app.rav`.
- Los archivos de compilación de la placa. Su paso de compilación llama a `tulpa build --target <board>`.
- Una copia del runtime.

**RP2040**

⟦CODE 3⟧

**ESP32-C3 y los demás chips ESP**

⟦CODE 4⟧

**Linux (Raspberry Pi y otras placas)**

⟦CODE 5⟧

La salida de `print` del programa va a la consola de la placa: stdio por USB/UART en la Pico, la consola de IDF en el ESP32 y stdout en Linux. Cuando se viola un contrato, un invariante o un monitor `always`, el programa llama a `tulpa_hal_panic(msg)`. Esa función imprime el mensaje y detiene o reinicia la placa. Define tu propia `tulpa_violation(const char *msg)` para ejecutar en su lugar una parada de emergencia.

## Llamar a Tulpa desde C

Cada función compilada se exporta como `tulpa_<name>` y cada método como `tulpa_<Struct>_<method>`. `app.h` los declara, junto con la disposición en C de cada estructura (`tulpa_<Struct>`). Los parámetros con magnitudes se pasan en la unidad declarada: una función que recibe `v: [km/h]` recibe km/h desde C.

Si el programa tiene código de nivel superior, este se convierte en `void tulpa_entry(void)`, al que llama el `main.c` de la placa.

## Capas del runtime

⟦CODE 6⟧

| Port | Archivo | Basado en |
|---|---|---|
| sim | `hal/sim.c` | reloj virtual, bancos de registros I2C, cola de respuestas SPI |
| linux | `hal/linux.c` | `/dev/gpiochipN` (uAPI v2, `TULPA_GPIOCHIP`), `/dev/i2c-N`, `/dev/spidevB.C`, termios, PWM por sysfs |
| pico | `hal/pico.c` | `hardware_*` del Pico SDK |
| esp_idf | `hal/esp_idf.c` | `i2c_master`, `spi_master`, LEDC, UART y `esp_timer` de IDF 5.x |

## Portar a una placa nueva

`tulpa runtime <dir> --target cortex-m4f` escribe `tulpa_hal.h`, `tulpa_rt.c` y `hal_template.c`. La plantilla empieza como una copia del port del simulador, que implementa todas las funciones. Sustituye el cuerpo de cada función por el código de tu placa. Son unas 20:

⟦CODE 7⟧

Cada estructura de dispositivo tiene una posición `void *hw` para el manejador propio del port. Las funciones devuelven 0 si todo va bien. Cuando una devuelve un error, el runtime lanza el mismo mensaje de error que lanzaría el intérprete. `TULPA_MAX_XFER` fija la transferencia de bus más grande (por defecto, 256 bytes).

## Cómo se verifica

- **Simulador.** `cargo test` compila `examples/native`, `examples/drivers` y los programas de prueba de la v3.3 con `--target sim --exe`, y compara su salida byte a byte con la del intérprete.
- **Cortex-M0.** `tests/firmware/run_qemu_m0.sh prog.rav` compila de forma cruzada un programa para Cortex-M0, lo ejecuta en un BBC micro:bit emulado (`qemu-system-arm -M microbit`, semihosting de newlib) y compara la salida con la del intérprete.
- **RISC-V.** `tests/firmware/run_qemu_riscv32.sh` hace lo mismo con el código esp32c3 en `qemu-system-riscv32 -M virt`.
- **Compilaciones para placas.** CI compila la plantilla `rp2040` con el Pico SDK y comprueba que cada destino de firmware produce un archivo objeto.
