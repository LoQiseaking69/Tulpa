# Integración de dispositivos con Tulpa

Cada dispositivo es un objeto integrado. El mismo script se ejecuta contra uno de dos backends:

| Backend | Se elige con | Con qué habla |
|---------|-------------|------------------|
| **sim** (por defecto) | `--sim` o nada | un bus en memoria: determinista, programable y que registra cada transacción |
| **linux** | `--hw` o `TULPA_BACKEND=linux` | GPIO por sysfs, `/dev/i2c-N`, `/dev/spidevB.C`, TTY serie |

`sim::backend()` devuelve `"sim"` o `"linux"`, así que un script puede precargar datos de sensores falsos solo cuando está simulado. Añade `--trace` para imprimir en stderr cada llamada a dispositivo y su resultado.

El mismo código de dispositivos también se compila a código nativo (`tulpa build`). Puede ejecutarse en el bus simulado (`--target sim --exe`), en hardware Linux (`--target linux --exe`) o como firmware de microcontrolador (`--target rp2040`, `esp32`, `esp32c3`, ...) mediante una pequeña HAL en C por placa. Consulta [Destinos nativos y embebidos](embedded.md) y el [SDK de controladores](drivers.md) para escribir controladores reutilizables.

## GPIO

⟦CODE 0⟧

Escribir en un pin configurado como entrada es un error, no una operación vacía silenciosa.

**Notas de hardware:**
- **Dispositivo de caracteres (por defecto).** Cuando existe `/dev/gpiochip0`, las líneas se solicitan mediante la uAPI GPIO v2 del kernel. Es la interfaz moderna: sin exportar y sin desplazamientos de numeración.
  - Los números de pin son desplazamientos de línea en el chip. En una Raspberry Pi son los números BCM.
  - Elige otro chip con `TULPA_GPIO_CHIP=gpiochip4`.
  - Necesitas acceso de lectura y escritura al dispositivo del chip, normalmente a través del grupo `gpio`.
- **Alternativa sysfs.** Se usa cuando no existe dispositivo de chip, o se fuerza con `TULPA_GPIO=sysfs`. Funciona a través de `/sys/class/gpio`. En kernels donde la numeración de sysfs está desplazada, define `TULPA_GPIO_BASE` con la base del chip; `cat /sys/class/gpio/gpiochip*/base` la muestra.

## I2C

⟦CODE 1⟧

Todas las lecturas de registros (`read_reg`, `read_regs`, `read_u16`, `read_i16`, `write_read`) usan una sola transacción `I2C_RDWR` con **inicio repetido**, que es lo que espera la mayoría de los sensores. `read_u16(reg, "little")` / `read_i16(reg, "little")` sirven para dispositivos little-endian.

## SPI

⟦CODE 2⟧

## UART

⟦CODE 3⟧

Velocidades admitidas: de 1200 a 1.000.000 baudios, en los pasos estándar. El puerto se pone en modo 8N1 sin procesar.

## Controlador PID

⟦CODE 4⟧

## PWM y servos

⟦CODE 5⟧

En el simulador, `sim::pwm(chip, channel)` devuelve `{period_ns, duty_ns, enabled}`.

## Encontrar dispositivos

`I2C::scan(bus = 1)` devuelve las direcciones que responden.
- En hardware sondea de 0x03 a 0x77 con una lectura de 1 byte, como hace `i2cdetect -r`.
- En el simulador devuelve todas las direcciones que se han abierto o precargado.

## Grabación y reproducción

⟦CODE 6⟧

Las cintas son texto plano. Cada línea contiene el dispositivo, la operación, la entrada y la salida en hexadecimal y una marca de tiempo en ms.

Los **comandos** deben coincidir en orden: dirección y escrituras de GPIO, escrituras I2C, transferencias SPI, envíos UART, ajustes PWM, envíos CAN y peticiones BLE. La primera diferencia hace fallar la ejecución: `replay diverged at command #1: tape has gpio17 write [01], script did gpio17 write [00]`. La ejecución también falla si el script termina con comandos grabados sin usar.

Las **entradas** se reproducen como señales en el tiempo: lecturas GPIO, lecturas I2C y de registros, y `available` de UART. Una lectura devuelve el valor que tenía el dispositivo en ese momento de la ejecución grabada. Por eso las reglas pueden sondear a cualquier ritmo y solo se guardan los cambios. Los bytes UART y las tramas CAN se entregan cuando han llegado en la línea de tiempo grabada.

**Tiempo.** Una cinta con tiempos se reproduce en el reloj virtual. Tras cada comando, el reloj avanza hasta el tiempo grabado de ese comando. Así, el antirrebote de `when … for` y los plazos de `after … within` se juzgan con los tiempos que realmente ocurrieron en el hardware, y una ejecución de campo de 10 segundos se reproduce en milisegundos.

Las cintas sin marcas de tiempo, escritas por la versión 2.0, siguen reproduciéndose en orden.

## Bus CAN

⟦CODE 7⟧

Activa una interfaz con `sudo ip link set can0 up type can bitrate 500000`, o crea una virtual con `sudo ip link add vcan0 type vcan && sudo ip link set vcan0 up`.

En el simulador, los sockets de la misma interfaz ven las tramas de los demás, pero no las suyas. `sim::can_inject(iface, id, data)` hace de otro nodo y `sim::can_sent(iface)` lista lo que se envió.

## Bluetooth LE

⟦CODE 8⟧

Tulpa habla ATT directamente sobre un socket L2CAP LE en el canal 4, así que no necesita la API D-Bus de BlueZ.
- Los valores largos se leen con Read Blob.
- Las indicaciones se confirman automáticamente.
- El escaneo usa un socket HCI sin procesar y necesita root, o `CAP_NET_RAW` y `CAP_NET_ADMIN`. Si `bluetoothd` está escaneando a la vez, detenlo.

El simulador es un servidor GATT real: el cliente ejecuta contra él el mismo protocolo de descubrimiento, lectura, escritura y notificación.
- `sim::ble_device(address, name, {service: {characteristic: value}}, rssi)` crea un dispositivo.
- `sim::ble_notify(address, uuid, data)` envía una notificación.
- `sim::ble_written(address, uuid)` devuelve el último valor que escribió el script.

## El simulador

Cada tipo de dispositivo se comporta como suele hacerlo el real:

- **GPIO.** Las salidas recuerdan su nivel. Las entradas leen lo que fije `sim::gpio_input(pin, level)`.
- **I2C.** Cada dirección tiene un banco de registros de 256 bytes. El primer byte que escribes fija el puntero de registro, los siguientes se guardan en registros sucesivos y las lecturas se autoincrementan desde el puntero.
- **SPI.** Por defecto, MOSI se devuelve en bucle a MISO. Usa `sim::spi_respond(bus, cs, bytes)` para encolar la siguiente respuesta.
- **UART.** Por defecto, lo que envías vuelve por recepción. Para hacer de dispositivo remoto, desactiva el bucle con `sim::uart_loopback(port, false)` e inyecta respuestas con `sim::uart_feed`.

Las utilidades `sim::`:

| Función | Efecto |
|----------|--------|
| `sim::gpio_input(pin, level)` / `sim::gpio_level(pin)` | fija / inspecciona un pin |
| `sim::i2c_set(addr, reg, bytes[, bus])` / `sim::i2c_get(addr, reg[, n, bus])` | precarga / inspecciona registros |
| `sim::spi_respond(bus, cs, bytes)` | encola la siguiente respuesta SPI |
| `sim::uart_feed(port, data)` / `sim::uart_sent(port)` | inyecta recepción / recoge todo lo enviado |
| `sim::uart_loopback(port, on)` | activa o desactiva el bucle |
| `sim::pwm(chip, ch)` | inspecciona un canal PWM |
| `sim::log()` / `sim::clear_log()` / `sim::reset()` | registro de transacciones y reinicio |

Esto permite probar la lógica de hardware con pruebas unitarias:

⟦CODE 9⟧

Ejecútalo con `tulpa test file.rav`.

## Integrar desde Rust

⟦CODE 10⟧

El evaluador es recursivo sobre la pila nativa. Ejecuta los scripts profundos en un hilo con una pila amplia; `tulpa::run_captured` lo hace por ti.
