# Bibliotecas de Tulpa

Tulpa tiene siete módulos nativos (escritos en Rust, siempre disponibles, desde la 3.2) y una biblioteca `std/` de módulos escritos en Tulpa (3.2; el SDK de controladores en la 3.3; y autonomía, middleware y simulación en la 3.4). Juntos permiten escribir en Tulpa toda la pila de un robot: controladores que aprenden, protocolos de comunicación, modelos de hardware y diseño de placas. El proyecto Morty de .RAV IDE (`workspace/morty`) los usa todos.

| Módulo | Tipo | Para qué sirve |
|---|---|---|
| `nn::` | nativo | Tensores con diferenciación automática en modo inverso, MLP, Adam/SGD, escaladores continuos, políticas gaussianas, exportación a ONNX |
| `pack::` | nativo | Empaquetado binario al estilo de `struct` de Python, arrays `f32`, CRC-16/32, COBS |
| `json::` | nativo | Codificación y decodificación JSON, archivos |
| `tlm::` | nativo | Telemetría para las gráficas en vivo, eventos y enlaces a artefactos de .RAV IDE |
| `cosim::` | nativo | Controlar un motor de física (.RAV IDE/MuJoCo) al mismo paso por TCP |
| `mujoco::` | nativo (`--features mujoco`) | MuJoCo mediante su API C: MJCF/URDF, entornos paralelos, instantáneas, jacobianos, contactos ([guía](robotics.md)) |
| `proc::` | nativo | Procesos: ejecutar, iniciar, tuberías, tiempos límite, señales, límites de recursos, política de procesos ([guía](processes.md)) |
| `std/mujoco` | Tulpa | Simulación de robots tipada y consciente de las unidades sobre el backend nativo o de cosimulación ([guía](robotics.md)) |
| `std/gym` | Tulpa | Entornos de RL: MuJoCo (vectorizado), MJX (por lotes en GPU), términos de recompensa, aleatorización de dominio, currículos, tareas analíticas ([guía](rl.md)) |
| `std/proc` | Tulpa | Supervisores con políticas de reinicio, grupos de trabajadores, trabajadores con líneas JSON, ejecución remota sobre Link ([guía](processes.md#remote-execution-over-tulpa-link)) |
| `std/rtl` | Tulpa | Simulación RTL con precisión de ciclo y formas de onda VCD |
| `std/eda` | Tulpa | Captura de esquemas como código: ERC, presupuestos de potencia con unidades, exportación de netlist y BOM |
| `std/rl` | Tulpa | PPO, SAC, TD3, DQN, replay, bucle de entrenamiento, experimentos, despliegue, exportación a ONNX, backends JAX/PyTorch ([guía](rl.md)) |
| `std/lipm` | Tulpa | Péndulo invertido lineal, ZMP, punto de captura, polígonos de apoyo |
| `std/walker` | Tulpa | Marcha bípeda: planificación de pasos, control de previsión de ZMP, trayectorias de balanceo, CI de pierna de 6 GDL, compensación de gravedad, ajuste de paso por punto de captura |
| `std/topics` | Tulpa | Publicación/suscripción tipada al estilo ROS construida sobre señales |
| `std/frame` | Tulpa | Entramado de paquetes COBS + CRC-16 para UART/BLE/sockets |
| `std/plan` | Tulpa | Autonomía: árboles de comportamiento, planificación GOAP, descomposición HTN, elección por utilidad, misiones (3.4) |
| `std/link` | Tulpa + nativo | Middleware Tulpa Link: temas, servicios y parámetros tipados por unidades, descubrimiento, QoS (3.4); cifrado de extremo a extremo y servicios que autentican al llamante |
| `std/world`, `std/emu` | Tulpa | Física 2D determinista; MPU-6050 / PCA9685 / MCP3008 emulados con inyección de fallos (3.4) |
| `std/verify` | Tulpa | Exploración exhaustiva acotada de órdenes de eventos; comprobaciones de determinismo (3.4) |
| `std/driver` | Tulpa | SDK de controladores: interfaces `Driver`/`Imu`/`Thermometer`/`Rangefinder`/`Adc`/`PwmController`, utilidades de bits, `Regmap` (3.3) |
| `std/drivers/*` | Tulpa | Controladores de IMU MPU-6050, PWM/servo PCA9685 y ADC MCP3008; se compilan de forma nativa para RP2040/ESP32 (3.3) |

`pack::` y `json::encode` / `json::decode` también están integrados en la [VM de Tulpa para firmware](embedded.md#the-whole-language-on-a-microcontroller), así que el código de entramado y configuración se ejecuta en un microcontrolador. `nn::`, `cosim::` y `json::load` / `save` necesitan un destino de escritorio o Linux. En firmware, `json::decode` informa de un documento no válido indicando la posición del carácter.

## Ruta de búsqueda de bibliotecas

`import "std/rtl"` (o simplemente `import "rtl"` cuando no hay un archivo local con ese nombre) se resuelve, por orden, en:

1. el directorio del archivo que importa (como antes)
2. cada entrada de `$TULPA_PATH`
3. `<tulpa binary>/../lib/tulpa`, la estructura instalada que usan el `.deb`, el tarball y el paquete de .RAV IDE
4. `<tulpa binary>/lib`
5. el `stdlib/` del árbol de código fuente, para las compilaciones con `cargo build`

## `nn::`: tensores y diferenciación automática

Los tensores son matrices `f64` 2D densas en orden por filas. Un vector es `1×n` y un escalar es `1×1`. Se registra cualquier operación sobre un tensor que requiera gradientes. Al llamar a `loss.backward()` se rellena `.grad()` en cada parámetro que contribuyó a `loss`.

⟦CODE 0⟧

**Constructores:**
- `tensor(data, requires_grad=false)`, `param(data)`
- `zeros(r, c)`, `ones`, `full(r, c, v)`
- `randn(r, c, scale=1)`, `rand`, `eye(n)`
- `cat(list, dim=1)`, `stack(rows)`

**Métodos de tensor:**
- **Forma y acceso:** `shape rows cols numel item tolist flat row(i) get(i,j) set(i,j,v)`
- **Aritmética:** `+ - * /` con tensores (difusión de `1×n`, `n×1`, `1×1`) o números. `matmul`/`mm`, `pow`, `square`, `sqrt`, `abs`, `neg`, `scale`, `add_scalar`
- **Activaciones:** `tanh relu sigmoid softplus exp log clamp(lo, hi) dropout(p, training)`
- **Reducciones:** `sum(dim=nil)`, `mean(dim=nil)`. `dim` es 0 (sobre filas) o 1 (sobre columnas). También `max min argmax norm isfinite`
- **Remodelado:** `t()`, `slice_cols(a, b)`, `slice_rows(a, b)`
- **Autograd:** `backward grad zero_grad detach param clone`
- **Redes objetivo:** `copy_from(t)`, `lerp_from(t, tau)`

**Capas:**
- `Linear(in, out, gain=1)` tiene `forward params weight bias`.
- `MLP(sizes, act, dropout, out_act, out_gain)` tiene `forward params n_params train(bool) eval save(path) load(path) copy_from(other, tau=1)`.

**Optimizadores:** `Adam(params, lr=1e-3, weight_decay=0)` y `SGD(params, lr=0.01, momentum=0)`. Ambos tienen `step zero_grad grad_norm clip_grad(max) set_lr lr steps`.

**Utilidades:**
- `Scaler(features, clip=10)`: media y desviación típica continuas de Welford para normalización en línea. Métodos: `update(rows) transform(rows) mean std count ready(n) save load`.
- `mse(a, b)`
- `gaussian_log_prob(x, mu, log_std)`, que devuelve `R×1`
- `sample_gaussian(mu, log_std)`
- `save(path, params)`, `load(path, params)`
- `gauss(mu, s)`, `uniform()`, `seed(n)`

Rendimiento: los kernels de matrices se ejecutan en Rust, así que una red 60→256→256→128→60 entrena a miles de muestras por segundo, incluso desde Tulpa interpretado.

## `pack::`: disposiciones binarias

⟦CODE 1⟧

**Códigos de formato:**
- Orden de bytes: `<` (little-endian, por defecto), `>` o `!` (big-endian)
- Códigos: `x b B ? h H i I q Q f d`
- Los contadores de repetición funcionan como en Python: `"<60f"`

Los valores pueden pasarse como argumentos separados o como una lista. Los enteros fuera de rango son errores; nunca dan la vuelta.

## `json::`

`json::encode(v, pretty=false)`, `json::decode(s)`, `json::load(path)`, `json::save(path, v)`.
- Las magnitudes se codifican con su valor en el SI.
- Las estructuras se codifican como objetos.
- Los tensores se codifican como listas anidadas.

## `tlm::`: telemetría

Cuando está definido `TULPA_TELEMETRY=1` (.RAV IDE lo define), estas llamadas emiten líneas `@@tlm {json}` en stdout. Sin él no hacen nada, así que los programas se mantienen en silencio en la línea de comandos.

- `tlm::plot(name, value, t=nil)` añade una muestra a una serie de gráfica en vivo. Sin `t`, la serie se representa frente al tiempo desde que arrancó el programa.
- `tlm::event(name, data)` envía un marcador o un evento de registro.
- `tlm::status(text)` actualiza la barra de estado del IDE.
- `tlm::artifact(path, kind)` hace que el IDE ofrezca abrir un archivo generado por el programa (un VCD, un CSV o una netlist).
- `tlm::enabled()` indica si la telemetría está activada.

## `cosim::`: cosimulación

⟦CODE 2⟧

- **Protocolo:** JSON-RPC delimitado por saltos de línea sobre TCP. Las peticiones son `{"id", "method", "params"}`; las respuestas, `{"id", "result"}` o `{"id", "error"}`.
- **Métodos:** `info reset observe step(ctrl, substeps) set_ctrl set_state apply_force(body, f, torque) plot log call(method, params) close addr`.
- **Observaciones:** `time qpos qvel ctrl sensors{name: [..]} com com_vel bodies contacts`.
- **Ejecución:** *Run in Simulator* de .RAV IDE y `ravide-cli run prog.rav --model m.xml` inician el servidor y definen `TULPA_COSIM` por ti.
- **Otros motores:** cualquier motor puede conectarse implementando los mismos pocos métodos.

## `std/rtl`: simulación RTL

Semántica a nivel de transferencia de registros, como en Verilog:
- Los cables (`sim.sig`) se controlan en `comb(self)`.
- Los registros (`sim.reg`) se cargan con `.d(v)` en `seq(self)`. Todos los registros se confirman a la vez en el flanco de reloj.
- `sim.trace("out.vcd")` escribe un archivo VCD estándar que puedes abrir en el visor de formas de onda de .RAV IDE o en GTKWave.

La biblioteca incluye los bloques `Divider` y `Fifo`. La carpeta `fpga/` de Morty contiene un núcleo completo de UART y regulador de par, comprobado bit a bit contra un modelo de comportamiento.

## `std/eda`: placas como código

**Construir una placa:** `Board.part(ref, kind, value, pins, cost, draw: [W])`, `regulator(ref, kind, value, input_rail, outputs, efficiency)`, `power(net, volts)`, `ground(net)`, `connect(net, pins)`, `decouple(part, pin, gnd, count)`.

**Comprobarla:**
- `erc()` señala pines sin conectar, pines de alimentación o masa en el tipo de red equivocado, y redes vacías o de un solo pin.
- `power_budget()` suma la carga de cada raíl en unidades reales (`[W]`, `[V]`, `[A]`) remontando a través de la eficiencia de los reguladores.

**Salida:** `bom()`, `total_cost()`, `write_netlist`, `write_bom`, `write_json`.

## `std/rl`, `std/lipm`, `std/topics`, `std/frame`

Consulta el comentario de cabecera de cada archivo en `stdlib/` para ver un ejemplo ejecutable.
- **`rl`:** `PPO(obs_dim, act_dim, hidden, lr, clip, epochs, ...)` con `act(obs, deterministic)`, `buffer.add`, `update(last_obs)`, `save/load`.
- **`lipm`:** `omega`, `capture_point`, `zmp`, `residual`, `step`, `support_polygon`, `margin`, `hull`.
- **`walker`:** `plan_steps`, `adjust_step`, `dcm`, `Gait`, `zmp_reference`, `Preview` (`step`, `reset`, `set_state`, `zmp`), `swing`, `swing_yaw`, `leg_ik`, `leg_fk`, `leg_jacobian`, `support_torques`, `Walker` (`start`, `update`, `set_landing`, `dcm_ref`). Morty Mk II camina con ella (`examples/morty/lib/gait.rav` en Tulpa Field).
- **`topics`:** `Bus.publish/subscribe/topic`, más los constructores `JointState`, `Wrench`, `Imu` y `Float64MultiArray`.
- **`frame`:** `encode(payload, type, seq)` y `Decoder.feed(bytes)`, que se resincroniza en el siguiente `0x00` tras una corrupción.

## `std/driver` y `std/drivers/*`

Interfaces que implementan los controladores de hardware (`struct X impl Imu`), utilidades de bits y bytes sobre enteros que se compilan de forma nativa, y controladores de referencia. La guía completa está en el [SDK de controladores](drivers.md), y la compilación de controladores para microcontroladores en [Destinos nativos y embebidos](embedded.md).

## `std/plan`, `std/link`, `std/world`, `std/emu`, `std/verify`

- [Autonomía](autonomy.md): `std/plan`.
- [Tulpa Link](link.md): `std/link` (el transporte nativo es `tlink::`; úsalo a través de `std/link`).
- [Simulación y verificación](simulation.md): `std/world`, `std/emu`, `std/verify`.

## `depin::` y `std/depin`

Identidad de dispositivos (Ed25519, direcciones compatibles con Solana), sobres firmados, el libro mayor del verificador (admisión, recibos, épocas, raíces de Merkle) y repartos exactos de recompensas. Consulta [DePIN](depin.md).

## `std/fleet` y `std/ros2`

El agente de flota del lado del robot y la consola del operador, y el puente con ROS 2. Consulta [Operaciones de flota](fleet.md).
