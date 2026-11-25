# Simulación y verificación

Tulpa prueba un programa robótico por capas, con el mismo archivo fuente hasta llegar a la placa:

| Capa | Herramienta | Qué te da |
|---|---|---|
| Tiempo determinista | `--virtual-time`, `sim::virtual_time(true)` | Un reloj simulado que empieza en 0. Las ejecuciones se repiten exactamente. |
| Buses simulados | ganchos `sim::`, grabación y reproducción | GPIO, I2C, SPI, UART, PWM, CAN y BLE sin hardware. |
| Chips emulados | `std/emu` | Modelos a nivel de registro con los que hablan tus controladores reales, con inyección de fallos. |
| Física | `std/world`, `cosim::` | Un mundo 2D integrado para robots móviles, o MuJoCo a través de .RAV IDE. |
| Red simulada | `std/link` | Latencia, pérdidas y particiones para sistemas de varios nodos. |
| Exploración | `std/verify` | Cada orden de eventos hasta una profundidad, con la semántica real. |
| Demostración | `tulpa prove` | Contratos e invariantes para toda entrada. Consulta [Demostrar la seguridad](safety.md). |
| Equivalencia nativa | `tulpa build --target sim --exe` | El programa compilado sobre el mismo bus simulado. |
| Despliegue | `tulpa deploy` | Demostrar, comprobar, compilar, grabar. |

## Simulación con el controlador en el bucle

El controlador usa sus controladores reales. Los controladores hablan con chips emulados en el bus simulado. Los chips se alimentan de la física, y los registros de los actuadores vuelven a mover la física.

⟦CODE 0⟧

`examples/sim_rover` es el programa completo: un rover que esquiva un pilar y después se detiene cuando un fallo inyectado saca su IMU del bus.

### `std/world`

- `World(dt: 10[ms], seed: 1)`, `wall(x1, y1, x2, y2)`, `arena(width, height)`, `disc(x, y, r)`, `step(n)`. Cada paso también avanza el reloj virtual (desactívalo con `advance_clock: false`).
- `world.rover(x, y, heading, max_speed, wheel_base, radius)` devuelve un `Rover` de tracción diferencial:
  - `drive(left, right)` con órdenes en -1..1, y `stop()`.
  - Sensores: `range(angle, limit, sigma)`, `imu(sigma)`, `speed()`, `yaw_rate()`, `yaw()`, `position()`, `odo_l`, `odo_r`, `battery`.
  - Las colisiones detienen el rover y se cuentan en `bumps`.
- Los motores tienen un retardo de primer orden (`tau`), la batería se descarga con el uso y el ruido de los sensores viene del generador con semilla del mundo. La misma semilla da la misma ejecución en cualquier máquina.

Para dinámica completa de sólidos rígidos en 3D, usa MuJoCo mediante `cosim::` en .RAV IDE.

### `std/emu`

| Modelo | Aliméntalo | Léelo |
|---|---|---|
| `emu.Mpu6050(addr)` | `set(ax:, ay:, az:, gx:, gy:, gz:, temp:)` en unidades físicas; respeta los rangos que configuró el controlador | — |
| `emu.Pca9685(addr)` | — | `duty(ch)`, `pulse(ch)`, `frequency()` a partir de los registros que escribió el controlador |
| `emu.Mcp3008()` | `feed(volts)` encola la respuesta a la siguiente conversión | — |

La inyección de fallos es igual en todos los modelos: `chip.fault("offline")` lo saca del bus, `"stuck"` congela sus salidas, `"noise"` añade ruido con semilla y `chip.heal()` elimina los fallos.

## Explorar cada orden de eventos

⟦CODE 1⟧

`explore(make, events, depth, property, key)` construye un sistema nuevo para cada ejecución y reproduce secuencias de eventos en anchura. Se ejecutan las guardas, las acciones, las envolventes `always`, los invariantes de estructuras y los contratos, y cualquier fallo se informa junto con la secuencia más corta que lo provoca. Un evento es un nombre enviado con `.send()`, o un par `[name, |sys| ...]` para cualquier otra cosa. `complete: true` significa que se visitaron todos los estados alcanzables dentro de la profundidad.

`verify.deterministic(|seed| ..., seeds)` ejecuta un escenario dos veces por semilla e informa de la primera semilla cuyas dos ejecuciones difieren.

## De la simulación al hardware

En un proyecto creado con `tulpa new <dir> --board <board>`:

⟦CODE 2⟧

| Paso | Qué pasa | Detiene el despliegue si |
|---|---|---|
| 1. prove | `tulpa prove` sobre `app.rav` y después pruebas de lo que dejó abierto | se refuta una obligación (se puede forzar con `--force`) |
| 2. check | `tulpa build --target sim --exe`: el programa se compila de forma nativa | no compila |
| 3. build | Pico SDK (`cmake`), ESP-IDF (`idf.py build`) o `make` | la compilación falla |
| 4. flash | RP2040: copia el UF2 a la unidad `RPI-RP2`, o `picotool load`. ESP32: `idf.py flash` (`--port`). Linux: `scp` a `--host user@board`. | la grabación falla |

`--no-flash` se detiene después de la compilación.
