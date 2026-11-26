# SDK de controladores

Tulpa 3.3 te permite escribir controladores de hardware íntegramente en Tulpa. Puedes usar el mismo controlador en tres sitios:

- el simulador, para pruebas y CI;
- una placa Linux (`--hw`);
- firmware nativo para un microcontrolador (`tulpa build --target rp2040`).

El SDK tiene tres partes:

1. **Interfaces.** Son conjuntos con nombre de firmas de métodos. Una estructura declara `impl Imu`, y Tulpa lo comprueba al definir la estructura.
2. **`std/driver`.** Este módulo tiene las interfaces estándar de controladores, además de utilidades de bits y bytes que se compilan de forma nativa.
3. **`std/drivers/*`.** Son controladores de referencia para MPU-6050, PCA9685 y MCP3008. Copia uno cuando empieces un controlador nuevo.

## Interfaces

⟦CODE 0⟧

- Un método de interfaz tiene firma pero no cuerpo. Los tipos de parámetros y de retorno son opcionales. Un tipo de retorno con unidades como `-> [m]` forma parte del contrato.
- `struct S impl A, B` se comprueba al definir `S`. Se informa de un método que falta, de un número distinto de parámetros o de una unidad de retorno que no coincide. Por ejemplo: `struct Bad implements Thermometer but has no method temperature(self)`.
- El nombre de una interfaz sirve como tipo de parámetro. `fn log(s: Rangefinder)` acepta cualquier estructura que la implemente, también a través de una interfaz que la extienda.
- `implements(x, "Rangefinder")` comprueba la conformidad en tiempo de ejecución. En código nativo se resuelve al compilar.
- Las interfaces se exportan desde los módulos como cualquier otro nombre: `from "std/driver" import Imu`.

## `std/driver`

| Interfaz | Métodos |
|---|---|
| `Driver` | `probe(self) -> bool`, `init(self)` |
| `Imu: Driver` | `update`, `accel_x/y/z -> [m/s^2]`, `gyro_x/y/z -> [rad/s]` |
| `Thermometer: Driver` | `temperature -> [K]` |
| `Rangefinder: Driver` | `distance -> [m]` |
| `Adc: Driver` | `read_raw(channel) -> int`, `read_volts(channel) -> [V]` |
| `PwmController: Driver` | `set_frequency(f: [Hz])`, `set_pulse(channel, width: [s])` |

Las utilidades trabajan con enteros simples y tienen contratos, así que se compilan de forma nativa:

| Utilidad | Significado |
|---|---|
| `bits(v, shift, width)` | extrae un campo de bits |
| `with_bits(v, shift, width, x)` | sustituye un campo de bits |
| `bit(v, n)` | comprueba un bit |
| `twos(v, nbits)` | extiende el signo de un valor en complemento a dos |
| `u16_be/u16_le(a, b)`, `i16_be/i16_le(a, b)` | combina dos bytes |
| `lo8(v)`, `hi8(v)` | divide un valor de 16 bits |

`Regmap(bus)` envuelve un dispositivo I2C o SPI como un banco de registros, con `read`, `write`, `field`, `set_field` y `update`. Solo funciona en el intérprete, porque su campo `dev` puede contener cualquiera de los dos tipos de bus. Los controladores nativos tipan su campo de bus como `bus: I2C` y llaman al bus directamente.

## Escribir un controlador que se compile de forma nativa

Los controladores incluidos siguen estas reglas, así que se compilan para todos los destinos:

- **Tipa cada campo.** Escribe `bus: I2C` y `ax: [m/s^2] = 0[m/s^2]`, no `ax = 0`. Las estructuras nativas tienen una disposición fija y el compilador infiere lo que puede, pero los tipos explícitos también dan mejores mensajes de error.
- **Usa los métodos del dispositivo.** `read_reg`, `write_reg`, `read_regs`, `write`, `read` y `transfer` funcionan igual en todos los backends.
- **Usa arrays de tamaño fijo.** Usa literales como `[0, 0, 0]` y `[0] * 6`, e indexa el resultado de `read_regs`. Los diccionarios, las clausuras y `try/catch` no se compilan de forma nativa.
- **Pon contratos en la API pública.** `require angle >= 0[deg] and angle <= self.range` se convierte en una comprobación en todos los destinos. En un microcontrolador, una violación llama a `tulpa_hal_panic`.

⟦CODE 1⟧

## Probar un controlador en el simulador

Carga los registros del dispositivo con ganchos `sim::`, ejecuta el controlador y comprueba el resultado. Después compila el mismo archivo de forma nativa y compara ambas salidas:

⟦CODE 2⟧

⟦CODE 3⟧

`examples/drivers` hace exactamente esto, y `cargo test` lo comprueba en cada compilación. Los ganchos `sim::` solo se compilan con `--target sim`, o con `--sim` para un destino de firmware que se ejecuta en QEMU. En hardware real se rechazan.

## Controladores de referencia

| Módulo | Componente | Implementa |
|---|---|---|
| `std/drivers/mpu6050` | IMU InvenSense MPU-6050/6500 (I2C) | `Imu`, `Thermometer` |
| `std/drivers/pca9685` | PWM/servo de 16 canales NXP PCA9685 (I2C) | `PwmController` |
| `std/drivers/mcp3008` | ADC de 8 canales y 10 bits Microchip MCP3008 (SPI) | `Adc` |
