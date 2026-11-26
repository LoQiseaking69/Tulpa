# Procesos y subprocesos

`proc::` inicia y controla procesos del sistema operativo. `std/proc` añade por encima supervisión, grupos de trabajadores y trabajadores con paso de mensajes.

⟦CODE 0⟧

## Ejecutar hasta terminar

Las llamadas son `proc::run(cmd, args, opts)`, `proc::shell(line, opts)` (mediante `/bin/sh -c` o `cmd /C`) y `proc::pipeline([[cmd, args], ...], opts)`. Una tubería conecta sus etapas con tuberías reales del sistema operativo.

El resultado es un diccionario con estas claves:
- `code` es el código de salida. Es `nil` si una señal mató el proceso.
- `signal` es la señal que lo mató, solo en Unix.
- `ok` es true para un código de salida 0 sin tiempo agotado.
- `timed_out`, `stdout`, `stderr`, `duration` (en segundos), `pid` y `truncated`.
- El resultado de una tubería tiene además `codes`, un código de salida por etapa.

| Opción | Significado |
|---|---|
| `cwd`, `env` (diccionario), `clear_env` | Directorio de trabajo y entorno. `clear_env` conserva solo `PATH`. |
| `stdin` | Cadena o bytes que se pasan al hijo |
| `timeout` | Segundos o una magnitud de tiempo. El hijo se mata cuando se agota. |
| `check` | Lanza un error si no es `ok` |
| `capture` (por defecto true), `merge_stderr`, `text` (por defecto true), `max_output` (por defecto 16 MiB por flujo) | Tratamiento de la salida |
| `limits: {cpu: [s], memory: bytes, files: n, procs: n}` | Límites de recursos fijados con `setrlimit` en el hijo antes de `exec` (Unix) |

Unos hilos en segundo plano vacían la salida en búferes acotados. Un hijo que escribe mucho no puede bloquearse contra una tubería llena ni agotar la memoria.

## Procesos en marcha

`proc::start(cmd, args, opts)` devuelve un `Process`. Acepta las opciones anteriores más `interactive: true`, que mantiene stdin abierto para escribir. (La función no se llama `spawn` porque `spawn` es la palabra clave de Tulpa para las tareas.)

| Método | |
|---|---|
| `pid() cmd() running() elapsed()` | Identidad y ciclo de vida |
| `poll()` | Código de salida, o `nil` mientras se ejecuta. La muerte por señal da `-signal`. |
| `wait(timeout)` | El diccionario de resultado, o `nil` si el proceso sigue en marcha cuando vence `timeout` |
| `read()`, `read_stderr()` | Salida nueva desde la última lectura, sin bloquear |
| `read_line(timeout)` | Siguiente línea de stdout |
| `write(data)`, `close_stdin()` | stdin sin procesar |
| `send(obj)`, `recv(timeout)` | Paso de mensajes en líneas JSON |
| `terminate()`, `kill()`, `signal(n)` | SIGTERM, SIGKILL, cualquier señal. En Windows, todo lo que no sea 0 termina el proceso. |
| `shutdown(grace)` | Cierra stdin y espera un momento, luego SIGTERM y, tras `grace`, SIGKILL. Devuelve el resultado. |

Un `Process` que se descarta mientras sigue en marcha se mata y se recoge, así que no quedan huérfanos. `proc::tulpa(script, args, opts)` ejecuta un programa Tulpa en un intérprete hijo (el mismo binario) y devuelve un `Process`.

## Introspección

`proc::native(package, program)` busca la compilación nativa de `program` de un paquete instalado para esta máquina (consulta [compilaciones por plataforma](packages.md#per-platform-native-builds)); `proc::platform()` incluye `target`, el nombre `<os>-<arch>` que usan los paquetes.

Las funciones son `proc::pid() ppid() cwd() env(name, default) environ() which(name) platform() native(package, program)`. `platform()` devuelve `{target, os, family, arch, can_spawn, signals, limits, cpus}`.

## Política de procesos

Cada inicio de proceso se comprueba contra una política por intérprete:

⟦CODE 1⟧

- **Solo se endurece.** Las listas de permitidos se intersecan, las listas `deny` crecen, `enabled` y `shell` solo pueden desactivarse y `max_spawns` solo puede reducirse. El código que se ejecuta después no puede relajar la política.
- **`TULPA_PROC=deny`** desactiva la creación de procesos durante toda una ejecución. **`TULPA_PROC=noshell`** desactiva solo `proc::shell`.
- **Los anfitriones que integran Tulpa** (Tulpa Field, entornos aislados) llaman a `tulpa::proc::restrict(enabled, allow)` antes de ejecutar código de usuario.
- **iOS** no puede iniciar procesos, así que allí `can_spawn` es `false`.

Los límites sobre lo que puede hacer un programa permitido una vez en marcha vienen del sistema operativo: los `limits` de recursos y el contenedor o usuario con el que se ejecuta el proceso. La política decide *si* un programa puede iniciarse. No es un entorno aislado para lo que hace el programa.

## `std/proc`

⟦CODE 2⟧

- **Políticas de reinicio de `Supervisor`:** `always`, `on-failure` o `never`. El supervisor abandona a un hijo tras `max_restarts` reinicios dentro de `window`. Los retardos de reinicio crecen como `backoff · 2ⁿ`, hasta `max_backoff`. Define `on_event(name, event, detail)` para observar `started`, `exited`, `gave_up` y `stopped`.
- **`Pool`** ejecuta como mucho `size` procesos a la vez y devuelve sus resultados en orden.
- **`Worker`** es un hijo de larga duración con petición/respuesta sobre líneas JSON y un `timeout` de respuesta.

## Plataformas admitidas

| | Linux | macOS | Windows | Android | iOS |
|---|---|---|---|---|---|
| run / start / pipeline | sí | sí | sí | sí (entorno aislado de la app) | no |
| señales, `limits` | sí | sí | no | sí | no |

## Ejecución remota sobre Tulpa Link

Un nodo puede ejecutar programas para pares autenticados. `serve_exec` expone `/proc/<node name>/{run,start,poll,kill}` y `sp.Remote` los llama:

⟦CODE 3⟧

`serve_exec(node, allow, keys, timeout, max_output, limits, env)`:

| Opción | Significado |
|---|---|
| `allow` | Obligatoria. Programas que los pares pueden ejecutar, con coincidencia exacta: un nombre simple se resuelve con el `PATH` de este nodo, y una ruta debe figurar tal como se enviará. |
| `keys` | Claves públicas (hexadecimal) autorizadas a llamar. `nil` permite cualquier par que acepte la política de confianza del nodo. |
| `timeout` | Límite superior de una ejecución o trabajo, en segundos. Las peticiones pueden pedir menos, no más. |
| `max_output`, `limits` | Límite de salida y límites de recursos, como en `proc::run` |
| `env` | Entorno para los programas. Solo se define aquí. |

Lo que impone:

- **Autenticación.** Se niega a arrancar si el nodo no tiene `security: "required"`, así que cada petición llega por Noise y lleva la clave verificada del llamante.
- **Autorización.** Cada petición se comprueba contra `keys` y `allow`, y se registra en el `log` del servidor devuelto (par, clave, programa, hora).
- **Ningún entorno desde los pares.** Los pares pueden pasar `args`, `cwd` y `stdin`, pero no `env`: variables como `LD_PRELOAD` les permitirían ejecutar código que la lista de permitidos no autoriza.
- **Propiedad de los trabajos.** Un trabajo iniciado por una clave solo puede consultarlo o matarlo esa clave, y se mata cuando vence su plazo.

Permitir un shell o un intérprete (`sh`, `python3`) deja que los pares autorizados ejecuten cualquier cosa, así que limita `allow` a los programas que pretendes. La política de procesos (`proc::restrict`) sigue aplicándose por encima.
