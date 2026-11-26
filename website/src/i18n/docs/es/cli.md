# Referencia de la CLI

Todo en Tulpa pasa por un único binario, `tulpa`. Sin argumentos, inicia el REPL.

## Comandos

| Comando | Qué hace |
|---|---|
| `tulpa <file> [args...]` | Ejecuta un programa. Los argumentos extra están disponibles como `ARGS`. `tulpa run <file>` es lo mismo. |
| `tulpa repl` | Indicador interactivo (también el comportamiento por defecto sin archivo). Comandos: `:log`, `:reset`, `:quit`. |
| `tulpa test <file>...` | Ejecuta los bloques `define_test!`. |
| `tulpa check <file>...` | Solo analiza e informa de errores de sintaxis. |
| `tulpa ast <file>` | Vuelca el árbol sintáctico analizado. |
| `tulpa verify [--trials=N] <file>...` | Somete a fuzzing cada función con contrato frente a sus propios `require` / `ensure`. |
| `tulpa prove [--strict] [--json] [--trials=N] <file>...` | Demuestra estáticamente para toda entrada las cláusulas `ensure`, las aserciones, los invariantes de estructuras y bucles, las precondiciones de llamada y los divisores no nulos; prueba lo que queda abierto e imprime contraejemplos. Código de salida 1 si algo se refuta (`--strict`: o no se demuestra). Consulta [Demostrar la seguridad](safety.html). |
| `tulpa graph <file>...` | Imprime código Mermaid `stateDiagram-v2` para cada `machine`. |
| `tulpa bytecode <file>` | Muestra el bytecode de la VM generado para cada función apta. |
| `tulpa emit-llvm <file> [--target T] [-o out.ll]` | Imprime el IR de LLVM de un programa. |
| `tulpa build <file> [--target T] [-o out] [--exe] [--shared] [--sim] [--dynamic] [--link-identity KEY] [-O0..3]` | Compila de forma nativa. Genera un archivo objeto con una cabecera C, un ejecutable autónomo (`--exe`, para los destinos `sim` y `linux`; recurre a un paquete si el programa no es totalmente nativo) o una biblioteca compartida. Para un destino de microcontrolador, un programa fuera del subconjunto estático se compila sobre la VM de Tulpa para firmware; `--dynamic` fuerza la VM en cualquier destino. `--link-identity` incluye en la imagen una identidad de Tulpa Link para nodos Link cifrados. Necesita clang 14+. Consulta [Destinos nativos y embebidos](embedded.html). |
| `tulpa targets` | Lista los destinos nativos: `sim`, `linux`, `rp2040`, `esp32`, `esp32s2`, `esp32s3`, `esp32c3`, `esp32c6`, `cortex-m0`, `cortex-m4f`, `riscv32`. |
| `tulpa new <dir> --board B` | Crea un proyecto de firmware para una placa (Pico SDK, ESP-IDF o un Makefile de Linux). |
| `tulpa runtime <dir> [--target T]` | Escribe el runtime en C y el port de la HAL, para usarlos en tu propio sistema de compilación. |
| `tulpa bundle <file> [-o out] [--hw] [--runtime BIN]` | Crea un ejecutable autónomo que lleva el runtime, el programa y sus importaciones: todo el lenguaje, nada que instalar. `--runtime` acepta un binario de Tulpa compilado para otra máquina. |
| `tulpa deploy [dir] [--port P] [--host user@host] [--dry-run] [--no-flash] [--force]` | Para un proyecto de `tulpa new`: demostrar, comprobar en el simulador, compilar con el SDK de la placa y grabar. Consulta [Simulación y verificación](simulation.html). |
| `tulpa link graph [--domain N]` / `tulpa link echo <topic>` | Lista los nodos, temas y servicios de una red Tulpa Link en funcionamiento, o imprime los mensajes de un tema. Consulta [Tulpa Link](link.html). |
| `tulpa link bridge <serial-port> [--baud N] [--domain N]` | Une al dominio UDP un microcontrolador cuyo nodo usa el transporte `"uart"` (Linux). |
| `tulpa link id \| trust <key> \| revoke <key> \| rotate` | Gestiona la identidad de Tulpa Link de esta máquina y las claves en las que confía. Consulta [Tulpa Link](link.html). |
| `tulpa pkg init \| add \| remove \| install \| update \| publish \| search \| info \| verify \| audit ...` | Paquetes: resolución semver, `tulpa.lock`, versiones firmadas, compilaciones nativas por plataforma (`install --platform os-arch`). Consulta [Paquetes](packages.html). |
| `tulpa registry serve [--root DIR] [--port N] [--tls-cert C --tls-key K]` | Ejecuta un registro de paquetes (HTTP o TLS 1.3). |
| `tulpa lsp` | Servidor de lenguaje por stdio, para editores. |

## Opciones

| Opción | Efecto |
|---|---|
| `--sim` | Usa el simulador de dispositivos en memoria (por defecto). |
| `--hw` | Usa hardware Linux real: GPIO por gpiochip / sysfs, `/dev/i2c-*`, `/dev/spidev*`, TTY, SocketCAN, `hci0`. Equivale a `TULPA_BACKEND=linux`. |
| `--trace` | Registra en stderr cada llamada a dispositivo y su resultado. |
| `--record F` | Graba todo el tráfico de dispositivos, con marcas de tiempo, en el archivo de cinta `F`. |
| `--replay F` | Responde a las llamadas a dispositivos desde la cinta `F` y falla en la primera divergencia. |
| `--virtual-time` | Reloj simulado: `sleep` y los ticks de `every!` avanzan al instante. Úsalo para probar reglas de tiempo. |
| `--no-vm` | Ejecuta todo en el intérprete de recorrido de árbol (sin el nivel de bytecode). Equivale a `TULPA_NO_VM=1`. |
| `-V`, `--version` | Imprime la versión. |
| `-h`, `--help` | Muestra la ayuda. |

## Códigos de salida

| Código | Significado |
|---|---|
| `0` | Correcto |
| `1` | Fallaron pruebas |
| `2` | Error de uso |
| `65` | Error de sintaxis |
| `70` | Error en tiempo de ejecución |

## Variables de entorno

| Variable | La usa | Propósito |
|---|---|---|
| `TULPA_BACKEND` | `tulpa` | `linux` selecciona el backend de hardware, como `--hw`. |
| `TULPA_NO_VM` | `tulpa` | `1` desactiva la VM de bytecode. |
| `TULPA_PATH` | `tulpa`, .RAV IDE | Ruta extra de búsqueda de bibliotecas para `import`. |
| `TULPA_TELEMETRY` | `tlm::` | `1` hace que las llamadas `tlm::*` emitan líneas `@@tlm {json}`. La define .RAV IDE. |
| `TULPA_COSIM` | `cosim::connect()` | Dirección del servidor de cosimulación. La define .RAV IDE. |
| `TULPA_BIN` | .RAV IDE | Ruta del binario `tulpa` que se usará. |
| `TULPA_LINK_IDENTITY` | `tulpa build` | Un archivo de clave de Tulpa Link que se incluirá en el firmware, como `--link-identity` (para compilaciones con CMake). |
| `TULPA_PKG_PLATFORM` | `tulpa pkg install` | El `<os>-<arch>` para el que instalar compilaciones nativas de paquetes, como `--platform`. |
| `TULPA_CLANG` | `tulpa build` | El binario de clang que se usará. Las compilaciones para ESP32, S2 y S3 necesitan el clang de Espressif, que se encuentra automáticamente en `~/.espressif`. |
| `TULPA_LINK` | `std/link` | Transporte por defecto para los nodos: `sim` o `udp`. |
| `TULPA_GPIOCHIP` | destino nativo `linux` | El dispositivo gpiochip que se usará (por defecto `/dev/gpiochip0`). |

## Recetas

⟦CODE 0⟧
