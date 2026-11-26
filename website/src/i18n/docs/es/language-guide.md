# Guía del lenguaje Tulpa

Tulpa es un lenguaje de tipado dinámico y orientado a expresiones. Usa un vocabulario parecido al de Python con bloques delimitados por llaves. Las sentencias terminan en un salto de línea o en `;`.

## Fundamentos léxicos

| Elemento | Sintaxis |
|--------------|--------|
| Comentarios | `# line`, `// line`, `/* block */` |
| Enteros | `42`, `1_000_000`, `0xFF`, `0b1010` |
| Flotantes | `3.14`, `1e-3` |
| Cadenas | `"text"` o `'text'`, escapes `\n \t \\ \"` |
| f-strings | `f"x = {x}, hex = {n:#04x}, two dp = {v:.2f}"` |
| Booleanos/nil | `true`, `false`, `nil` |
| Primas | `result'`, `x'`: solo tienen sentido dentro de cláusulas `ensure` |

Un `(` o `[` en una **línea nueva** empieza una sentencia nueva. Nunca continúa una llamada o un índice de la línea anterior.

## Variables

⟦CODE 0⟧

Asignar a un nombre que nunca declaraste es un error. Así se detectan las erratas.

## Tipos

`int`, `float`, `str`, `bool`, `nil`, `list`, `dict`, `range`, `fn`, `task`, `quantity`, `signal`, objetos de struct, instancias de máquinas, además de objetos nativos (`GPIO`, `I2C`, `SPI`, `UART`, `PWM`, `Servo`, `PID`). Usa `type(v)` para obtener el nombre del tipo.

- `int / int` es división entera euclidiana (`7 / 2 == 3`, `-7 / 2 == -4`, `-7 / -3 == 3`). Va emparejada con `%` de modo que `a == b * (a / b) + a % b` siempre se cumple. Usa un operando flotante para obtener un resultado flotante (`7.0 / 2 == 3.5`).
- `%` es el resto euclidiano, así que nunca es negativo. `**` es la potencia y es asociativo por la derecha.
- El desbordamiento de enteros es un error. Nunca da la vuelta en silencio.
- `str + anything` concatena.
- Veracidad: `nil`, `false`, `0`, `0.0`, `""`, `[]` y `{}` son falsos. Todo lo demás es verdadero.

## Operadores (de menor a mayor precedencia)

`or ||` · `and &&` · `not` · `== != < <= > >= in not in` · `.. ..=` · `|` · `^` · `&` · `<< >>` ·
`+ -` · `* / %` · unarios `- ! ~` · `**` · llamada / índice / `.field` / `.method()`

## Colecciones

⟦CODE 1⟧

**Métodos de lista:** `push append pop insert remove extend clear contains index count first last sort
sorted reverse copy join slice map filter reduce each any all sum min max enumerate hex len`

**Métodos de cadena:** `upper lower strip lstrip rstrip split lines chars replace contains starts_with
ends_with find count join repeat format bytes is_digit is_alpha to_int to_float pad_left pad_right len`

**Métodos de diccionario:** `get(k, default) set has remove keys values items copy clear update len`.
Si un diccionario guarda una función bajo alguna clave, `obj.key(args)` la llama, lo que te da un patrón ligero de objetos.

## Control de flujo

⟦CODE 2⟧

`break` y `continue` funcionan en todos los bucles, incluidas las macros `simple_loop!` y `every!`.

## Funciones

⟦CODE 3⟧

Las funciones se elevan (hoisting), así que puedes llamarlas antes de su definición. Las clausuras capturan su ámbito de definición por referencia.

## Coincidencia de patrones

⟦CODE 4⟧

Los brazos se prueban en orden. Si ninguno coincide, es un error en tiempo de ejecución.

## Especificaciones al estilo de Hehner

Inspiradas en *a Practical Theory of Programming* de Eric Hehner. En esa teoría, una especificación es una expresión booleana sobre el estado inicial (`x`) y el estado final (`x'`).

⟦CODE 5⟧

- `require`: se comprueba tras enlazar los argumentos. Puede referirse a los parámetros y a cualquier cosa en el ámbito.
- `ensure`: se comprueba tras ejecutar el cuerpo.
  - `p` es el valor inicial de un parámetro y `p'` es su valor final.
  - `result'` es el valor devuelto.
- `invariant`: se comprueba antes de cada evaluación de la condición del bucle, incluida la última.
- Una violación es un error en tiempo de ejecución que cita el código de la cláusula, por ejemplo `postcondition violated in bump(): ensure x' == x + 1 (result' = 41)`.

## Errores

⟦CODE 6⟧

Los errores en tiempo de ejecución no capturados imprimen la línea y una traza de llamadas, y luego salen con el código 70.

## Macros

| Macro | Propósito |
|-------|---------|
| `simple_loop!(n, { ... })` / `repeat!` | repite un bloque n veces |
| `every!(ms, { ... })` / `every!(ms, n, { ... })` | bucle a frecuencia fija. No deriva y, si el cuerpo se pasa de tiempo, omite los ticks perdidos en lugar de intentar recuperarlos. Devuelve el número de ticks |
| `time_execution!({ ... })` | ejecuta el bloque, imprime el tiempo transcurrido y devuelve el valor del bloque |
| `log_message!(msg)` | imprime un mensaje con marca de tiempo |
| `println!(fmt, ...)`, `print!`, `format!` | formato al estilo de Rust: `{}` `{:?}` `{:.2}` `{:>8}` `{:08.3}` `{:#x}` `{0}` |
| `vec!(a, b, ...)` | construye una lista |
| `assert!(c)`, `assert_eq!(a, b)` | aserciones |
| `dbg!(v)` | imprime un valor en stderr y lo devuelve |
| `unwrap_or_default!(expr, default)` | `default` si `expr` falla o es `nil` |
| `define_test!(name, { ... })` | registra una prueba para `tulpa test` |

Puedes definir tus propias macros. Los argumentos son **por nombre**: cada vez que el cuerpo usa un parámetro, la expresión o el bloque del argumento se evalúa de nuevo, en el ámbito del llamante.

⟦CODE 7⟧

## Tareas

⟦CODE 8⟧

Las tareas se ejecutan de forma cooperativa y en un orden determinista. Una tarea se ejecuta cuando se espera, cuando llamas a `join_all()` o al final del programa. Usa `every!` para el trabajo periódico.


## Unidades de medida

Escribe una unidad entre corchetes justo después de un número, sin espacio: `5[m]`, `0.5[m/s]`, `9.81[m/s^2]`, `90[deg]`, `2200[mAh]`. Una magnitud guarda su valor en el SI y su dimensión, y recuerda la unidad en que se escribió, para mostrarla.

⟦CODE 9⟧

**Reglas:**
- `+`, `-`, `%` y las comparaciones necesitan dimensiones coincidentes. `*` y `/` combinan dimensiones; `**` admite un exponente entero.
- Comparar con un `0` sin unidad siempre está permitido (`speed > 0`).
- `float(q)` es un error. Di lo que quieres con `.in("unit")` o `.si`.

**Unidades integradas** (combínalas con `*`, `.`, `/` y `^n`):

| Grupo | Unidades |
|---|---|
| Longitud | `m km cm mm um nm in ft yd mi` |
| Masa | `kg g mg t lb oz` |
| Tiempo | `s ms us ns min h` |
| Corriente, tensión, resistencia, carga | `A mA uA V mV kV ohm kohm Mohm C mAh Ah` |
| Unidades básicas | `K mol cd` |
| Ángulo | `rad deg rev` |
| Frecuencia | `Hz kHz MHz rpm` |
| Fuerza, energía, potencia | `N kN J kJ Wh W mW kW` |
| Presión | `Pa kPa bar psi` |
| Velocidad, aceleración | `kph mph gee` |

`C` es el culombio, no Celsius. Las escalas de temperatura con desplazamiento no se modelan; usa `K`.

## Anotaciones de tipo

Las anotaciones son opcionales y **se comprueban en tiempo de ejecución**:

⟦CODE 10⟧

| Anotación | Acepta |
|---|---|
| `any` | cualquier cosa |
| `int`, `float`, `str`, `bool`, `list`, `dict`, `range`, `task`, `nil` | ese tipo |
| `num` | `int` o `float` |
| `fn` | una función o algo invocable |
| `quantity` | cualquier magnitud |
| `signal` | una señal |
| `[unit]` | una magnitud de esa dimensión |
| el nombre de un struct o de una máquina, o un tipo de dispositivo como `GPIO` | una instancia de él |
| cualquiera de los anteriores seguido de `?` | ese tipo, o `nil` |

Los campos de struct aceptan las mismas anotaciones.

## Argumentos con nombre y la tubería

⟦CODE 11⟧

## Structs

⟦CODE 12⟧

- **Construcción:** posicional (`Motor(12)`), con nombre (`Motor(pin: 12)`) o mezclada.
- **Invariantes:** se comprueban tras la construcción, tras cada llamada a método y tras cada escritura de campo. Una escritura de campo que rompe un invariante se **revierte** antes de lanzar el error.
- **Sobrecarga de operadores:** `op_add op_sub op_mul op_div op_mod op_eq op_cmp`. `op_cmp` devuelve un número negativo, cero o positivo. `2 * v` y `1 + v` prueban primero `op_rmul`/`op_radd` y luego recurren a `op_mul`/`op_add`.
- **Reflexión:** `Type.fields()` y `Type.name()`.

## Interfaces

⟦CODE 13⟧

- Una interfaz enumera firmas de métodos sin cuerpo. Un tipo de retorno con unidad como `-> [K]` forma parte del contrato.
- `struct S impl A, B` se comprueba cuando se define `S`. Los métodos que faltan, el número incorrecto de parámetros y las unidades de retorno que no coinciden son errores.
- El nombre de una interfaz sirve como tipo de parámetro. `implements(x, "Probe")` comprueba la conformidad en tiempo de ejecución.
- Las interfaces se exportan desde los módulos como cualquier otro nombre. Las interfaces estándar de controladores están en `std/driver` (consulta el [SDK de controladores](drivers.md)).

## Máquinas de estados

⟦CODE 14⟧

Cómo se eligen y ejecutan las transiciones:
- Se prueban en orden las transiciones del estado actual y después las globales. Se dispara la primera cuya guarda se cumpla.
- Un evento que define la máquina siempre tiene prioridad sobre un método de conveniencia con el mismo nombre. Las excepciones son `send`, `can`, `is`, `in_state` y `events`.
- Una transición a un estado desconocido es un **error de sintaxis**.

## Señales y reglas reactivas

⟦CODE 15⟧

`when` se **dispara por flanco**: el cuerpo se ejecuta cuando la condición pasa de falsa a verdadera, y el `else` opcional se ejecuta cuando vuelve a ser falsa. Una regla se reevalúa:
- cuando se registra
- tras cada cambio de señal, asignación de variable, llamada a dispositivo y transición de máquina de estados
- en cada tick de `every!`

Si las reglas se siguen redisparando entre sí durante 100 rondas, se informa como error.

## Envolventes de seguridad

⟦CODE 16⟧

Un monitor `always` se comprueba en los mismos puntos que las reglas `when`.
- Sin `else`, una violación es un error en tiempo de ejecución que nombra la cláusula: `safety envelope violated: always ...`.
- Con un manejador `else`, el manejador se ejecuta una vez por violación. Se rearma cuando la condición vuelve a cumplirse.

Los monitores se ejecutan *después* de la acción que causó la violación, así que pon la acción correctiva (parar, parada de emergencia, limitar) en el manejador.

## Verificación guiada por contratos

⟦CODE 17⟧

`check` genera argumentos a partir de las anotaciones de los parámetros: enteros, flotantes, booleanos, cadenas, listas o magnitudes en la unidad anotada. Conserva solo los conjuntos de argumentos que cumplen todos los `require` y luego llama a la función. Cualquier violación de `ensure`, error de tipo o fallo cuenta como fracaso, y la entrada que falla se **reduce** hacia el contraejemplo más pequeño. La generación usa una semilla por función, así que los resultados son reproducibles.

`tulpa verify file.rav [--trials=N]` carga solo las definiciones de un archivo, ejecuta `check` en cada función que tenga un `ensure` o una anotación de retorno, y sale con el código 1 si alguna falla.

`tulpa prove file.rav` va más allá: demuestra las cláusulas `ensure`, las aserciones, los invariantes de structs y bucles, las precondiciones de las llamadas y los divisores no nulos para **todas** las entradas cuando puede, y prueba el resto. Consulta [Demostrar la seguridad](safety.md).

## Módulos

⟦CODE 18⟧

- Las rutas se resuelven respecto al archivo que importa.
- Cada módulo se ejecuta una vez y se guarda en caché.
- Las rutas que no se encuentran junto al archivo que importa se buscan en la ruta de bibliotecas (`$TULPA_PATH`, el `lib/tulpa` instalado, el `stdlib/` del árbol de fuentes). Así `import "std/rtl"` funciona desde cualquier sitio. Consulta la [guía de bibliotecas](libraries.md).
- Los nombres que empiezan por `_` son privados.
- Una importación circular es un error.


## Reglas de temporización

⟦CODE 19⟧

- `when cond for D`: el cuerpo se dispara una vez que la condición se ha mantenido sin interrupción durante `D`. Si la condición deja de cumplirse antes, el temporizador se reinicia.
- `after trigger within D ensure response [else { handler }]`: se arma en cada flanco de subida de `trigger`. Se satisface en cuanto `response` se cumple. Si antes transcurre `D`, se ejecuta el manejador; sin manejador, el programa se detiene con un error `deadline missed`.
- Las duraciones aceptan magnitudes de tiempo (`250[ms]`) o segundos sin unidad.

Las reglas basadas en el tiempo se reevalúan a medida que pasa el tiempo. Cuando hay una registrada, las esperas se trocean y vuelven a comprobar las reglas cada 2 ms, y cada tick de `every!` también las comprueba.

**Reloj virtual.** `--virtual-time`, o `sim::virtual_time(true)` desde un script, sustituye el reloj real por uno simulado:
- `sleep`, `sleep_ms`, `every!` y `sim::advance(dur)` lo adelantan al instante.
- Con reglas de temporización registradas, avanza en pasos de 1 ms.
- `millis()` lo lee. Empieza en 0, así que las ejecuciones son reproducibles.

Así, la lógica de temporización se ejecuta de forma determinista y rápida en las pruebas. `sim::gpio_input`, `sim::i2c_set` y `sim::uart_feed` cuentan como eventos externos, así que las reglas los ven de inmediato.

## Niveles de ejecución

1. **Intérprete.** Lo ejecuta todo.
2. **VM de bytecode.** En su primera llamada, cada función se compila a bytecode de pila con ranuras locales resueltas y se ejecuta con rutas rápidas para int/float. Es entre 4 y 5 veces más rápida que el intérprete y está activada por defecto.
   - Las funciones que usan clausuras, definiciones anidadas, `match`, `try`, macros o desestructuración se quedan en el intérprete.
   - Ambos niveles comparten valores, contratos, tipos y trazas de error.
   - `tulpa bytecode file.rav` muestra el bytecode de cada función, o por qué se queda interpretada.
   - `--no-vm` o `TULPA_NO_VM=1` desactiva la VM.
3. **Código nativo.** `tulpa build file.rav [--target T] [-o out]` compila a través de LLVM y escribe una cabecera C con los prototipos y la disposición de los structs. `tulpa emit-llvm` imprime en su lugar el IR. Necesita clang 14 o posterior: `$TULPA_CLANG` si está definido; si no, `clang`; si no, el `clang-N` más reciente del PATH. El ESP32, el S2 y el S3 necesitan el clang de Espressif.

   **Qué se compila de forma nativa (3.3):**
   - números, booleanos, magnitudes con unidades, literales de cadena, arrays de tamaño fijo
   - structs con invariantes, métodos e interfaces
   - `GPIO`/`I2C`/`SPI`/`UART`/`PWM`/`Servo`
   - máquinas de estados, monitores `always`
   - `every!` y `repeat!`
   - contratos, argumentos por defecto y con nombre
   - `match` sobre números, rangos, alternativas, enlaces y guardas
   - `print` con f-strings y especificadores de formato
   - código de programa de nivel superior

   **Salidas:**
   - `--target sim|linux --exe` enlaza un ejecutable independiente.
   - Los destinos de firmware (`rp2040`, `esp32*`, `cortex-m*`, `riscv32`) producen un archivo objeto para el SDK de la placa.
   - `tulpa new <dir> --board B` crea el esqueleto de un proyecto de firmware completo.

   **La semántica coincide con la del intérprete:**
   - `/` y `%` enteros son euclidianos.
   - Se comprueban el desbordamiento de enteros, la división por cero y los límites de los arrays.
   - Los errores de dispositivo usan los mensajes del intérprete.
   - `require`, `ensure`, los invariantes, `assert` y `always` llaman a `tulpa_violation(msg)`. Es un símbolo débil: en un host imprime el mensaje y aborta; en una placa llama a `tulpa_hal_panic`. Sobrescríbelo para activar una parada de emergencia.

   **Unidades:**
   - Las dimensiones se comprueban al compilar, así que `d + t` con una longitud y un tiempo se rechaza.
   - El código generado trabaja con doubles en el SI. En la frontera con C, los valores pasan en la unidad declarada.
   - El `print` nativo muestra unidades del SI salvo que el valor se imprima mediante `.to("unit")`.

   Los diccionarios, las clausuras, `try`, las tareas, las señales y las reglas `when` quedan fuera del compilador estático. Un programa que los usa se puede distribuir igualmente: en un destino de microcontrolador, `tulpa build` lo ejecuta en la VM de Tulpa para firmware, y en destinos de escritorio y Linux, `tulpa bundle` (o `tulpa build --exe`, que recurre a él) crea un ejecutable independiente con el lenguaje completo. Las funciones omitidas se listan con el motivo. La lista completa de destinos, las capas del runtime y la guía para portar el HAL están en [Destinos nativos y embebidos](embedded.md).

## Soporte para editores

`tulpa lsp` habla el Language Server Protocol por stdio y ofrece:
- diagnósticos: errores de sintaxis, incompatibilidades de unidades entre magnitudes constantes y nombres nunca definidos con sugerencias del tipo «¿quisiste decir…?»
- información al pasar el cursor: firmas de funciones con tipos y contratos, campos e invariantes de structs, estados y eventos de máquinas, dimensiones de unidades
- autocompletado: palabras clave, funciones integradas y símbolos del documento; nombres de unidades dentro de `[...]`; métodos después de `.`
- símbolos del documento e ir a la definición

La configuración para VS Code y Neovim está en `editors/`.

## Biblioteca estándar (globales)

- **E/S:** `print(...)`, `input(prompt)`, `read_file`, `write_file`, `append_file`
- **Conversión:** `str int float bool repr type list dict`
  - `int("0x1F")` interpreta hexadecimal e `int("101", 2)` admite una base.
- **Matemáticas:** `abs min max sum round floor ceil sqrt pow exp log log10 sin cos tan asin acos atan atan2 hypot radians degrees clamp lerp`
  - Constantes: `PI TAU E HIGH LOW`.
- **Secuencias:** `len range map filter reduce sorted reversed enumerate zip any all keys values items`
- **Bytes y bits:** `hex bin ord chr bytes decode int_from_bytes(list, "big"|"little", signed) int_to_bytes(n, len, order)`, `n.bit(k)`
- **Tiempo:** `sleep(s) sleep_ms(ms) millis() micros() now()`
- **Aleatoriedad:** `random() randint(a, b) choice(xs)`
- **Varios:** `format(v, spec)`, `error(msg)`, `exit(code)`, `join_all()`, `ARGS` (los argumentos del script)
- **2.0:** `quantity(v, unit)`, `signal(v, capacity)`, `derive(fn)`, `check(fn, trials)`

## Módulos

Todo está integrado. Se acepta `use gpio::GPIO`, por legibilidad y para que sigan funcionando los scripts escritos para otros borradores de Tulpa, pero no es necesario.

- `math::pi`, `math::sqrt`, … (`math::` es un alias de las globales)
- `time::millis`, `time::sleep`
- `kin::velocity(v0, a, t)`, `kin::position(x0, v0, a, t)`, `kin::acceleration(dv, t)`, `kin::time_of_flight(v, deg)`, `kin::range(v, deg)`, `kin::max_height(v, deg)`
- `kin::fk2(l1, l2, θ1, θ2)` devuelve `[x, y]`. `kin::ik2(l1, l2, x, y, elbow_up=false)` devuelve `[θ1, θ2]`. Los ángulos van en grados.
- `GPIO::new`, `I2C::new`, `SPI::new`, `UART::new`, `PID::new`, `sim::*`: consulta la [guía de dispositivos](device_integration.md)

## CLI

⟦CODE 20⟧

Códigos de salida: 0 significa correcto, 1 que fallaron pruebas, 2 un error de uso, 65 un error de sintaxis y 70 un error en tiempo de ejecución.
