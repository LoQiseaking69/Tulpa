# Operaciones de flota y ROS 2

`std/fleet` es el lado del robot en las operaciones de flota sobre Tulpa Link. `std/ros2` conecta Tulpa con sistemas ROS 2 existentes. Ambos mantienen el control y la telemetría fuera de cualquier cadena: un robot nunca espera a una blockchain.

## `std/fleet`

⟦CODE 0⟧

⟦CODE 1⟧

[`examples/fleet_ops`](../examples/fleet_ops/main.rav) ejecuta todo esto en la red simulada.

### Comandos

Un comando es un [sobre DePIN](depin.md#envelopes) de tipo `command`, firmado con una clave de operador:

⟦CODE 2⟧

El agente rechaza un comando cuando se cumple cualquiera de estas condiciones:

- la firma no es válida, o el firmante no es un operador configurado
- el comando es para otro robot
- `seq` no es mayor que el último de ese operador (protección contra repeticiones)
- ha caducado (reloj de pared, en ms; `Console.ttl` vale 5 s por defecto)
- el operador no tiene una capacidad con el nombre del comando, ni `*`

Cada decisión queda en `agent.log`: hora, operador, comando, resultado y motivo.

### Parada de emergencia y fallo seguro

- **Parar.** `estop` se acepta de **cualquier** operador configurado, sean cuales sean sus capacidades. Parar nunca debe requerir más permisos que ver el peligro.
- **Enclavamiento.** La parada queda enclavada. `on_estop(reason)` se ejecuta una vez por parada. Mientras está parado, se rechaza cualquier comando salvo `estop.clear`.
- **Desbloqueo.** Desbloquear requiere la capacidad `estop.clear`.
- **Pérdida de supervisión.** `agent.tick()` detiene el robot si no ha llegado ningún `/fleet/heartbeat` dentro de `failsafe_after`. La parada sigue enclavada hasta que un operador la desbloquea.
- **Primero el hardware.** `on_estop` es donde el hardware pasa a estado seguro: accionamientos desactivados, frenos puestos. Combínalo con envolventes `always` sobre señales locales para que el robot también se detenga por sus propias mediciones, sin intervención de la red. Consulta [Demostrar la seguridad](safety.md).

El agente publica `{robot, stopped, reason, t}` en `/fleet/<robot>/status` cada `status_period`.

## `std/ros2`

⟦CODE 3⟧

Tulpa Link sigue siendo el middleware nativo. ROS 2 es un adaptador en el borde:

- El puente es `stdlib/ros2_bridge.py`. Habla con Tulpa mediante líneas JSON a través de un proceso `proc::`, así que se aplica la política de procesos.
- Convierte los mensajes con `rosidl_runtime_py`, de modo que cualquier tipo de mensaje o servicio instalado funciona sin código generado.
- Necesita un entorno ROS 2 cargado (Humble, Jazzy o Rolling).
- `command:` sustituye el proceso del puente. La batería de pruebas usa un sustituto que habla el mismo protocolo.

| Petición | Evento |
|---|---|
| `{op: "subscribe", topic, type, depth}` | `{ev: "msg", topic, msg}` |
| `{op: "publish", topic, type, msg}` | |
| `{op: "call", service, type, request, id}` | `{ev: "reply", id, response}` |
| `{op: "shutdown"}` | `{ev: "ready", distro}` al inicio, `{ev: "error", error}` |

## MuJoCo

Los programas de flota y DePIN se ejecutan contra robots simulados en el mismo proceso. Consulta [Simulación de robots con MuJoCo](robotics.md) y [Simulación](simulation.md).
