# Simulación de robots con MuJoCo

Tulpa controla [MuJoCo](https://mujoco.org) de dos maneras, detrás de una sola API:

| Backend | Dónde se ejecuta MuJoCo | Qué obtienes | Cómo conseguirlo |
|---|---|---|---|
| `native` | En el proceso de Tulpa, mediante la API C de MuJoCo (`mujoco::`) | Todo lo que sigue, incluidos los entornos paralelos | Compila Tulpa con `--features mujoco` |
| `cosim` | En un cosimulador por TCP (`cosim::`): .RAV IDE, el servidor del dispositivo de Tulpa Field, una máquina remota o un puente a otro motor | Avance, observación, reinicio, estado, fuerzas; con un servidor de protocolo 2 (.RAV IDE 2.4+, Tulpa Field) también campos, instantáneas, jacobianos, matriz de masas, contactos, escena y opciones de física | Ejecútalo en .RAV IDE (*Run in Simulator*) o define `TULPA_COSIM=host:port` |

Los programas usan `std/mujoco`, que elige el backend:

⟦CODE 0⟧

El mismo programa da los mismos números en ambos backends. Las baterías de pruebas lo comprueban: un control PD sobre el péndulo incluido se estabiliza en 40,4° en los dos.

## Compilar con MuJoCo nativo

⟦CODE 1⟧

La compilación compila `native/mujoco/tulpa_mj.c` contra las cabeceras del MuJoCo que encuentra y luego enlaza esa biblioteca. Como la capa intermedia se compila contra las cabeceras instaladas, Tulpa no tiene codificada ninguna disposición de estructuras de MuJoCo, así que funciona cualquier versión 3.x o 4.x. Orden de búsqueda:

1. `$MUJOCO_DIR` (un archivo de versión o prefijo de instalación con `include/` y `lib/`)
2. `android/mujoco/<abi>` (las compilaciones de Tulpa Field con `android/ci/build-mujoco.sh`; `host` para destinos de escritorio), para que el núcleo y las pruebas de host de Field enlacen el mismo MuJoCo
3. el directorio del paquete de Python `mujoco` (`include/` + `libmujoco.so.*`)

Sin la característica, `mujoco::available()` es `false` y `mujoco::load` indica cómo activarla.

## Referencia de `std/mujoco`

**Apertura:** `mj.open(model, backend: "auto", envs: 1, addr: nil)` devuelve un `Sim`. `"auto"` usa el nativo cuando este Tulpa lo tiene y, si no, cosim cuando está definido `TULPA_COSIM`. Una ruta de modelo relativa se busca primero desde el directorio de trabajo y después desde la carpeta del programa que se ejecuta, así que `mj.open("arm.xml")` encuentra un modelo guardado junto al programa se lance como se lance.

**`Sim`**

| Método | Devuelve / hace |
|---|---|
| `joint(name)`, `actuator(name)`, `sensor(name)`, `body(name)` | Manejadores tipados (el error lista los nombres válidos) |
| `joint_names() actuator_names() sensor_names() body_names() info()` | Estructura del modelo |
| `reset(key: nil, env: 0)`, `reset_all(key)` | Reinicia a un fotograma clave (nombre o índice); `-1` = valores por defecto del modelo |
| `step(n: 1, env: 0)` | Aplica las órdenes preparadas, avanza `n` pasos y devuelve el tiempo `[s]` |
| `step_all(n)` | Avanza todos los entornos (con hilos en nativo) |
| `run(duration, controller, every: 1)` | Llama a `controller(sim, t)` cada `every` pasos |
| `time() timestep() observe() qpos() qvel() set_state(qpos, qvel)` | Estado |
| `snapshot()`, `restore(snap)` | Estado de integración completo, exacto bit a bit |
| `physics()`, `configure(timestep:, gravity:, wind:, density:, viscosity:, iterations:, tolerance:, integrator:)` | Opciones de física, con unidades |
| `jacobian(body: / site:)`, `mass_matrix()`, `inverse_dynamics()`, `contacts()`, `scene()` | Consultas de dinámica |
| `field(name)`, `set_field(name, values)` | Arrays de MuJoCo sin procesar (`qpos`, `xfrc_applied`, `body_mass`, `geom_friction`, ...) |
| `set_mass(body, mass)`, `save(path)` | Ediciones del modelo (nativo); se recalculan las constantes derivadas |
| `supports(cap)`, `capabilities()` | Qué puede hacer este backend |

**Manejadores**

- `Joint`: `pos()` en `[rad]` o `[m]`, `vel()` en `[rad/s]` o `[m/s]`, `range()`, `set(value)` (con comprobación de rango si está limitado) y `qpos()` para articulaciones esféricas o libres.
- `Actuator`: `command(u)` prepara una orden, limitada a `ctrlrange` cuando hay límite y contada en `saturations`. También `commanded()`, `force()` y `range()`.
- `Sensor`: `read()` devuelve un flotante para sensores 1D y una lista en los demás casos.
- `Body`: `pos()` en `[m]`, `push(force, torque)` (una fuerza y un par externos persistentes; `push()` los borra) y `jacobian()`.
- `Recorder`: `record({name: value, ...})` y `csv(path)`. Envía datos a las gráficas de .RAV IDE cuando la telemetría está activada.

## `mujoco::` (módulo nativo)

`mujoco::load(path, envs)` devuelve un `MjSim` que responde a los métodos del cosimulador (`info reset observe step set_ctrl set_state apply_force close`), así que el código `cosim::` funciona sobre él sin cambios. Añade:

- `advance(n, env)`: avanza sin construir una observación.
- `step_all(ctrls, n, threads)`: avanza todos los entornos en hilos paralelos. Los resultados son exactamente iguales a avanzar en serie.
- `get / set / get_all(field)`: arrays sin procesar.
- `state / restore / copy_env`, `option / set_option`, `jacobian(kind, name)`, `mass_matrix`, `inverse`.
- `contacts`, `scene`, `id / name`, `joints / actuators / sensors`, `warnings`, `set_const`, `save_xml`.

Cada modelo tiene `envs` `mjData` independientes que comparten un `mjModel`. Avanzar entornos distintos desde hilos distintos es seguro, porque MuJoCo solo lee el modelo al avanzar. Esta es la vía por CPU para simulaciones en paralelo. Para simulación por lotes en GPU, `gym.MjxEnv` ejecuta el modelo sobre MJX (consulta [`gym.MjxEnv` en rl.md](rl.md)).

## Protocolo de cosimulación 2

El servidor de .RAV IDE (`tulpa_bridge/cosim_server.py`) y el cosimulador del dispositivo de Tulpa Field añaden estos métodos al protocolo original: `capabilities get set state restore option set_option jacobian mass_matrix inverse contacts scene time warnings`. `info` informa `"protocol": 2`. `std/mujoco` pide `capabilities` al servidor y, si no recibe respuesta, recurre al subconjunto del protocolo 1.

Tulpa Field responde al protocolo 2 con el propio código `mujoco::` del núcleo ejecutándose sobre el modelo que ha cargado, así que los resultados coinciden exactamente con el backend nativo; la batería de pruebas de Field ejecuta programas `std/mujoco` contra él y lo comprueba. Cualquier motor puede sumarse implementando los métodos del protocolo 1, que es como se conectan los puentes a Genesis o Gazebo.

## Soporte en el editor (LSP)

`tulpa lsp` lee los modelos que carga un programa: literales de cadena que terminan en `.xml`, `.mjcf` o `.urdf`, resueltos respecto a la carpeta del archivo, la raíz del proyecto y el directorio de trabajo. Los usa para:

- **Diagnósticos.**
  - Se informa de los nombres en `.joint("…")`, `.actuator("…")`, `.sensor("…")`, `.body("…")` y `jacobian(site: …)` que el modelo no define, con una sugerencia de "quizá quisiste decir".
  - También de los archivos de modelo que no se encuentran.
  - Y de los problemas del modelo: rangos de articulación o de control vacíos, `ctrllimited` sin `ctrlrange` y actuadores que mueven articulaciones inexistentes.
- **Autocompletado.** Dentro de `.joint("`, `.actuator("`, `.sensor("`, `.body("` y `site: "` ofrece los nombres del modelo, cada uno con su tipo, rango y objetivo.
- **Información al pasar el ratón.** Un nombre muestra su tipo de articulación, unidad y rango, o el objetivo, la relación de transmisión y el rango de control de su actuador, además de la línea del archivo de modelo de la que procede. Una ruta de modelo muestra un resumen del modelo. Los métodos de los manejadores muestran sus unidades físicas: `pos()` es `[rad]` o `[m]`, `time()` es `[s]`, etcétera.
- **Ir a la definición.** Salta de un nombre a su elemento en el archivo MJCF o URDF.

Tulpa Field tiene el mismo espacio de trabajo en el teléfono (pestaña Sim ▸ Robotics): el árbol del modelo con la validación de este servidor de lenguaje, controles deslizantes de actuadores y articulaciones, opciones de física, instantáneas, grabación de trayectorias con exportación a CSV y el navegador de experimentos.

.RAV IDE añade un panel y un menú **Robotics**:
- **Model:** un árbol de articulaciones, actuadores, sensores, cuerpos y sitios, más **Validate**.
- **Control:** controles deslizantes para articulaciones y actuadores.
- **Physics:** paso de tiempo, gravedad, integrador e iteraciones del resolvedor.
- **Record:** grabación de trayectorias con reproducción y exportación a CSV, e instantáneas exactas.
- **Experiments:** un navegador de ejecuciones de `rl.Experiment`, con gráficas de métricas.

## Notas por plataforma

| Plataforma | native | cosim |
|---|---|---|
| Linux, macOS, Windows | sí (`--features mujoco`) | sí |
| Android (Tulpa Field) | sí: `core-mujoco`, activado por defecto en `android/native`; probado en el host y en la prueba rápida del emulador de CI | sí: el cosimulador del dispositivo, protocolo 2 |
| iOS | característica opcional `core-mujoco` de `ios/native`, aún no compilada para dispositivos | sí: el cosimulador del dispositivo, o uno remoto |
| Microcontroladores | no (`mujoco::` es solo para host, como `nn::` y `cosim::`) | no |

El renderizado de píxeles se queda en los IDE: .RAV IDE renderiza con el renderizador de MuJoCo y Tulpa Field con su propia vista GL. `scene()` exporta tipos de geometría, tamaños, poses y colores, así que cualquier visor puede dibujar el estado actual.
