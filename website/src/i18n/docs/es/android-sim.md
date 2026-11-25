# Simulación 3D y cosimulación

Tulpa Field incluye un motor de física **MuJoCo** completo y un visor 3D. Un programa Tulpa controla un robot simulado mediante `cosim::`, exactamente como en .RAV IDE en el escritorio: el mismo protocolo, la misma API, los mismos programas.

## La pestaña Sim

- **Elige un modelo** desde el título (o el botón del cubo): los incluidos *cartpole*, *starter_model* y el humanoide *morty*, cualquier MJCF `.xml` de tu proyecto, o **Import** uno desde tus archivos.
- **Arrastra** para girar, **dos dedos** para desplazar, **pellizca** para hacer zoom, **doble toque** para encuadrar el modelo.
- **▶ / ⏸** ejecuta la física libremente en tiempo real; **↺** reinicia; **✋** empuja el robot (alejándolo de la cámara); **real time / max speed** fija el ritmo de la cosimulación.
- El HUD muestra el tiempo simulado, los fps y si hay un programa controlando el modelo.

## Cosimulación en tres líneas

⟦CODE 0⟧

Cuando ejecutas un programa que usa `cosim::`, Tulpa Field carga su modelo, inicia el servidor de cosimulación en el teléfono y cambia a la pestaña Sim para que puedas verlo.

**¿Qué modelo?** Por orden: el `"model"` de un `ravide.json` junto al programa (los espacios de trabajo de .RAV IDE funcionan sin cambios); si no, el primer MJCF `.xml` de la carpeta del programa; si no, el modelo abierto en la pestaña Sim.

## Qué puede hacer un programa

| Llamada | Efecto |
|------|--------|
| `sim.info()` | modelo, paso de tiempo, actuadores (con rangos), articulaciones, sensores, cuerpos, fotogramas clave |
| `sim.reset(key)` | reinicia a un fotograma clave (nombre o índice) y devuelve una observación |
| `sim.step(ctrl, n)` | fija los controles, avanza `n` pasos y observa |
| `sim.observe()` | `time qpos qvel ctrl act_force sensors com com_vel root_pos bodies contacts` |
| `sim.set_ctrl(ctrl)` · `sim.set_state(qpos, qvel)` | escribe controles / estado |
| `sim.apply_force(body, f, torque)` | fuerza y par externos sobre un cuerpo |
| `sim.plot(name, v)` · `sim.log(text)` | gráfica en vivo / línea de consola desde el lado del simulador |

## Ejemplos

- **Equilibrio del carro con péndulo:** un controlador LQR equilibra un péndulo y se recupera de un empujón.
- **Morty, equilibrio del humanoide:** la pila completa de Morty de .RAV IDE, con equilibrio por punto de captura, un modelo de CdM informado por la física, el enlace con el regulador FPGA y una máquina de comportamiento, controlando un humanoide de 18 actuadores en tu teléfono.

Desde la ficha ⓘ de la pestaña Sim, **New co-sim project for this model** crea un proyecto con un `ravide.json` y un controlador inicial que lista los actuadores del modelo.

## Controlar un .RAV IDE de escritorio

En **Settings → Co-simulation**, introduce el `host:port` de un servidor de cosimulación de .RAV IDE en tu red. Los programas controlarán entonces el modelo del escritorio, que se representa en la vista 3D de .RAV IDE.
