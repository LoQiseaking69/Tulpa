# Cosimulación

.RAV IDE ejecuta programas Tulpa **al mismo paso** que un modelo MuJoCo. El programa Tulpa controla el tiempo: cada `sim.step(ctrl, n)` aplica controles, avanza `n` pasos de física y devuelve una observación. Nada se mueve entre llamadas, así que los bucles de control son deterministas y pueden ir más rápido que el tiempo real.

## Un ejemplo completo

Un modelo de péndulo de una articulación, `pendulum.xml`:

⟦CODE 0⟧

Un controlador PD en Tulpa, `hold.rav`:

⟦CODE 1⟧

Ejecútalo en el IDE con **▶ Run** (con `pendulum.xml` cargado mediante **File ▸ Open Model…**), o sin interfaz:

⟦CODE 2⟧

⟦CODE 3⟧

El péndulo se estabiliza unos grados por debajo de 30° porque un controlador PD puro tiene error en estado estacionario bajo la gravedad. Añadir un término integral, o usar el `PID::new` integrado, elimina la diferencia. En el IDE, la serie `angle_deg` aparece en vivo en el panel **Telemetry**.

## La API `cosim::`

| Llamada | Devuelve / hace |
|---|---|
| `cosim::connect()` | Se conecta a `$TULPA_COSIM` (definido por .RAV IDE). |
| `sim.info()` | `{timestep, gravity, nq, nv, nu, total_mass, actuators, joints, sensors, bodies, keys, ...}`. Cada actuador indica su `name`, `joint`, `ctrlrange`, `gear` y su dirección en `qpos` / `qvel`. |
| `sim.reset(key?)` | Reinicia (opcionalmente a un fotograma clave con nombre, por ejemplo `"stand"`) y devuelve una observación. |
| `sim.observe()` | Observación actual sin avanzar. |
| `sim.step(ctrl, substeps)` | Aplica `ctrl`, avanza `substeps` pasos de física y devuelve una observación. |
| `sim.set_ctrl(ctrl)` | Fija los controles sin avanzar. |
| `sim.set_state(...)` | Sobrescribe `qpos` / `qvel`. |
| `sim.apply_force(body, f, torque)` | Aplica una fuerza y un par externos a un cuerpo. |
| `sim.plot(...)`, `sim.log(...)` | Envía una muestra para gráfica o una línea de registro al IDE. |
| `sim.call(method, params)` | Llama a un método personalizado registrado en el servidor. |
| `sim.close()`, `sim.addr()` | Cierra la sesión / muestra la dirección del servidor. |

Las **observaciones** incluyen `time`, `qpos`, `qvel`, `ctrl`, `sensors` (un mapa de nombre de sensor a valores), `com`, `com_vel`, `bodies` y `contacts`.

## Velocidad y perturbaciones

- El control deslizante de velocidad de la barra de herramientas (o el `realtime` de una configuración) fija el ritmo: `0` es lo más rápido posible, `1` es tiempo real, `2` es 2× y así sucesivamente.
- Los botones **Shove** bajo la vista empujan un cuerpo (atrás, adelante, izquierda, derecha) para probar el rechazo de perturbaciones mientras se ejecuta el programa.
- La vista muestra el escenario del suelo antes de cargar un modelo y encuadra cada modelo automáticamente. Haz doble clic o pulsa **⌖ Frame** para volver a encuadrar.

## Protocolo de comunicación

El servidor habla JSON delimitado por saltos de línea sobre TCP, un objeto por línea (UTF-8):

⟦CODE 4⟧

Los métodos integrados son `info`, `reset`, `observe`, `step`, `set_ctrl`, `set_state` y `apply_force`, más cualquier método registrado con `CoSimServer.register`. Como el protocolo es tan pequeño, se puede conectar otro motor de física implementando los mismos métodos.

> [!NOTE]
> La cosimulación al mismo paso valida la lógica de control frente a un modelo físico. No demuestra que el modelo coincida con el robot físico. Para esa parte de las pruebas, usa grabación y reproducción con hardware real.
