# Aprendizaje por refuerzo

`std/rl` tiene los algoritmos de aprendizaje, los experimentos y las herramientas de despliegue. `std/gym` tiene los entornos: robots MuJoCo, entornos vectorizados, definición de recompensas, aleatorización de dominio y currículos.

⟦CODE 0⟧

## Algoritmos

| | Acciones | Notas |
|---|---|---|
| `rl.PPO` | continuas | Objetivo sustituto recortado, GAE calculado por flujo de entorno, bootstrap del valor en los límites de tiempo |
| `rl.SAC` | continuas | Actor gaussiano comprimido con tanh, críticos gemelos con objetivos Polyak, temperatura de entropía automática |
| `rl.TD3` | continuas | Actor determinista, críticos gemelos, suavizado de la política objetivo, actualizaciones retrasadas del actor |
| `rl.DQN` | discretas | Red objetivo, pérdida de Huber, decaimiento ε-greedy, objetivos Double DQN |

Los cuatro comparten un mismo protocolo de agente: `explore`, `act`, `observe`, `ready`, `update`, `save`, `load`, `config`, `policy_net` y `export_onnx`. Por eso `rl.train`, `rl.evaluate`, los checkpoints y la exportación funcionan con cualquiera de ellos. Las acciones continuas están en [-1, 1], y los entornos las asignan a los rangos de los actuadores. `rl.ReplayBuffer` es el replay de experiencia uniforme que usan los agentes fuera de política.

## Backends de entrenamiento

`rl.make(algo, backend: "nn" | "jax" | "torch", ...)` elige dónde se ejecutan los pasos de gradiente:

- **`nn`** (por defecto) entrena dentro del proceso con la diferenciación automática `nn::` de Tulpa. Funciona en cualquier sitio donde funcione Tulpa.
- **`jax` y `torch`** ejecutan SAC, TD3 o DQN en un trabajador de Python (`rl_backend.py`, iniciado mediante `proc::`, con líneas JSON por stdio), en el dispositivo que elija el framework: CPU, CUDA, Metal o TPU.
- **Lo que se queda en Tulpa.** Con los backends de Python, el replay, la exploración, los entornos y el registro se quedan en Tulpa. Solo las redes y los optimizadores viven en el trabajador.
- **Sin cambios.** `rl.train`, los checkpoints (`<prefix>.jax.pkl` / `.torch.pkl`) y la exportación a ONNX funcionan exactamente igual que con `nn`. La exportación reconstruye la política como un `nn::MLP` a partir de los pesos del trabajador.

Ambos trabajadores se prueban con las mismas tareas que los agentes nativos: el de JAX con TD3 y el de PyTorch con SAC, TD3 y DQN, incluidos checkpoints y exportación a ONNX. Cada actualización envía su lote como JSON, así que los backends de Python solo superarán a `nn` con redes grandes o GPU.

## Entornos

Los entornos hablan un protocolo vectorial: `num_envs`, `obs_dim`, `act_dim` o `n_actions`, `reset_all()` y `step(actions)`, que devuelve `{obs, rewards, dones, truncated, infos}`. Los entornos terminados se reinician automáticamente, y la observación final de un episodio está en `infos[i].final_obs`, así que el truncamiento por límite de tiempo se trata correctamente con bootstrap.

### `gym.MujocoEnv`

`gym.MujocoEnv` funciona sobre `std/mujoco`, nativo o cosimulado.

**Configuración**

| Opción | Significado |
|---|---|
| `model` | El archivo de modelo de MuJoCo |
| `envs` | Número de entornos. El backend nativo los avanza en paralelo. |
| `frame_skip` | Pasos de física por paso de control |
| `max_steps` | Límite de longitud del episodio |

**Funciones de la tarea**

| Opción | Significado |
|---|---|
| `obs` | Función de observación. Por defecto, `qpos ++ qvel`. |
| `reward` | Un `gym.Reward` o una función normal |
| `done` | Función de terminación |
| `on_reset` | Se llama tras cada reinicio, para estados iniciales personalizados |
| `reset_key`, `reset_noise` | Fotograma clave al que reiniciar y ruido añadido al estado inicial |

**De la simulación a la realidad**

| Opción | Significado |
|---|---|
| `randomizer` | Aleatorización de dominio aplicada en cada reinicio (ver abajo) |
| `obs_noise` | Ruido gaussiano añadido a las observaciones |
| `action_noise` | Ruido gaussiano añadido a las acciones |
| `action_delay` | Latencia de control, en pasos de control |
| `curriculum` | Un `gym.Curriculum`; los parámetros de su etapa actual aparecen como `env.params` |

Utilidades para las funciones de la tarea: `e.qpos(i)`, `e.qvel(i)`, `e.observe(i)`, `e.sensor(i, name)`, `e.body_pos(i, name)`, `e.time(i)`, `e.sim(i)`.

### Recompensas, aleatorización y currículos

- **`gym.Reward(terms: [[name, weight, fn(env, i, action)]])`** suma términos ponderados e informa del desglose en `infos[i].reward_terms`.
- **`gym.Randomizer(rules)`** es la aleatorización de dominio, aplicada en cada reinicio.
  - Tipos de regla: `{"field": f, "scale": [lo, hi]}`, `{"field": f, "add": [lo, hi]}`, `"same": true` (un mismo factor para todos los elementos) y `{"gravity": [[lo, hi] × 3]}`.
  - `field` es cualquier array del modelo de MuJoCo que exponga `std/mujoco`: masas, inercias, fricción, amortiguamiento, inercia del rotor, ganancias de actuadores, ruido de sensores, etc.
  - Cada entorno tiene su propio modelo, así que cada episodio ve una física distinta.
- **`gym.Curriculum(stages: [{name, params, until: fn(stats)}])`** avanza a partir de las estadísticas de evaluación calculadas durante `rl.train`.

### `gym.MjxEnv`: simulación por lotes en GPU

`gym.MjxEnv` ejecuta el mismo modelo MJCF sobre [MJX](https://mujoco.readthedocs.io/en/stable/mjx.html) o, con `engine: "warp"`, sobre [MuJoCo Warp](https://github.com/google-deepmind/mujoco_warp), en un proceso trabajador. Todos los entornos avanzan juntos en un único `mjx.step` compilado con jit y vectorizado con vmap, en una GPU o TPU si JAX encuentra una y, si no, en la CPU. Tiene la misma interfaz de entorno vectorial que `gym.MujocoEnv`, así que `rl.train` y todos los agentes funcionan con él sin cambios.

⟦CODE 1⟧

| Opción | Significado |
|---|---|
| `model` | Ruta MJCF. MJX no lee URDF, así que conviértelo antes. |
| `envs`, `frame_skip`, `max_steps` | Igual que en `gym.MujocoEnv` |
| `obs`, `reward`, `done` | Funciones de la tarea, llamadas como `f(env, i, ...)` |
| `reset_noise`, `seed` | Ruido del estado inicial y su semilla |
| `engine` | `"mjx"` (JAX, por defecto) o `"warp"` (kernels de NVIDIA Warp) |
| `device` | Solo Warp: `"cuda:0"`, `"cpu"`, ... (por defecto: CUDA si existe y, si no, la CPU) |
| `python` | Intérprete con `jax` y `mujoco-mjx`, o `warp-lang` y `mujoco-warp`, instalados (por defecto `python3`) |

- **Utilidades.** `e.qpos(i)`, `e.qvel(i)` y `e.time(i)`. Los entornos terminados se reinician en el trabajador, e `infos[i].final_obs` lleva la última observación, como en `gym.MujocoEnv`.
- **Diferencias con `gym.MujocoEnv`.** Sin aleatorización de dominio, currículo ni utilidades de sensores o cuerpos, y sin ruido ni retardo de observaciones o acciones. Usa `gym.MujocoEnv` cuando los necesites.
- **Cuándo compensa.** MJX está hecho para lotes grandes en un acelerador. En la CPU, o con unas pocas decenas de entornos, `gym.MujocoEnv(envs:)` suele ser más rápido.
- **Contrastado con MuJoCo nativo.** Con cualquiera de los dos motores, las mismas acciones dan los mismos estados que `gym.MujocoEnv` (hasta unos 1e-7 en la CPU), y SAC entrena sobre él (probado).
- **Warp en la CPU.** Warp compila sus kernels en el primer uso (decenas de segundos, luego quedan en caché). Está pensado para GPU de NVIDIA; la vía por CPU es para desarrollo y pruebas.

Instalación: `pip install jax mujoco-mjx` (o `"jax[cuda12]"` para GPU de NVIDIA), o `pip install warp-lang mujoco-warp` para el motor Warp.

### Otros entornos

- **`gym.VecEnv(make: fn(k), n)`** vectoriza cualquier entorno individual (`reset()` / `step(action)`).
- **`gym.PendulumEnv`** (levantar el péndulo, continuo) y **`gym.CartPoleEnv`** (equilibrio, discreto) son analíticos, así que funcionan sin MuJoCo. Son rápidos para comprobar una configuración y comparar algoritmos.

## Experimentos

`rl.train(agent, env, steps, experiment, eval_env, eval_every, eval_episodes, checkpoint_every, updates_per_step, curriculum, log_every, on_eval, success)` ejecuta el bucle: exploración, replay o despliegues, actualizaciones, evaluación, currículo y checkpoints. Devuelve un resumen.

`rl.Experiment(name, root: "runs", config, seed)` da a cada ejecución un directorio:

⟦CODE 2⟧

- **Reproducibilidad.** La semilla controla `nn::seed`, que es la fuente de todos los números aleatorios de std/rl y std/gym, así que una ejecución con la misma semilla y el mismo código se reproduce exactamente (probado).
- **Gráficas en vivo.** Con la telemetría de .RAV IDE activada, cada métrica numérica se representa también en vivo.
- **Evaluación.** `rl.evaluate(agent, env, episodes)` devuelve la media y la desviación típica del retorno, la longitud media del episodio y la tasa de éxito.

## Despliegue y paso de la simulación a la realidad

- **En Tulpa.** `rl.deploy(agent, act_space)` y `rl.load_policy(checkpoint_prefix, act_space)` dan una `Policy` cuyo `action(obs)` devuelve acciones deterministas en unidades de los actuadores, para el programa del robot, un nodo `std/link` o Tulpa Field.
- **ONNX.** `agent.export_onnx(path, {obs_mean, obs_std, act_low, act_high})` escribe un modelo ONNX (IR 8, opset 13) de la política desplegada, con la normalización de observaciones, la compresión tanh de SAC y el escalado de acciones. Funciona en ONNX Runtime, TensorRT, nodos de ROS 2 y runtimes móviles. El modelo exportado se comprueba con `onnx.checker`, y sus salidas coinciden con las de Tulpa con precisión float32 (probado en ONNX Runtime).
- **Entrenar para la transferencia.** Entrena con física aleatorizada, ruido en observaciones y acciones y latencia (`action_delay`), para que la política no se sobreajuste a un único simulador.

## No incluido

- **Entrenamiento JAX de principio a fin.** Con `gym.MjxEnv`, las funciones de recompensa y observación se ejecutan en Tulpa y los estados de cada paso cruzan la frontera del proceso, así que la simulación va por lotes pero el bucle de entrenamiento no está fusionado en un único programa JAX.
- **Más algoritmos y funciones.** Aún no hay replay priorizado, políticas recurrentes ni observaciones con imágenes.
- **Importación ONNX.** Solo exportación: los modelos entrenados en otro sitio no se pueden volver a cargar.
