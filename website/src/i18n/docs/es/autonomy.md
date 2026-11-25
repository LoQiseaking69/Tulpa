# Autonomía: planificación, decisiones y misiones

`std/plan` da a un programa Tulpa las piezas de una pila de autonomía. Son Tulpa normal y corriente, son deterministas (el tiempo viene de `millis()`, así que las ejecuciones con `--virtual-time` se repiten exactamente) y cada una puede usarse por separado.

| Capa | Qué responde | API |
|---|---|---|
| Árboles de comportamiento | "¿Cómo llevo a cabo este paso de forma robusta?" | `Sequence`, `Selector`, `Parallel`, `Action`, `Condition`, decoradores |
| Planificación por objetivos (GOAP) | "¿Qué acciones alcanzan este objetivo con el menor coste?" | `Planner` |
| Descomposición de tareas (HTN) | "¿Cómo se divide aquí esta gran tarea en pasos?" | `Domain` |
| Decisiones por utilidad | "¿Qué modo es el mejor ahora mismo?" | `choose` |
| Orquestación | "Perseguir objetivos por prioridad, ejecutar, vigilar, replanificar." | `Mission` |

⟦CODE 0⟧

## Árboles de comportamiento

⟦CODE 1⟧

- Una acción devuelve `plan.SUCCESS`, `plan.FAILURE` o `plan.RUNNING`. `true` y `nil` cuentan como éxito, `false` como fallo.
- `Sequence` y `Selector` recuerdan qué hijo se estaba ejecutando. `ReactiveSequence` y `ReactiveSelector` empiezan por el primer hijo en cada tick, así que las guardas siguen activas.
- `Parallel(children, need)` tiene éxito cuando `need` hijos han tenido éxito.
- Decoradores: `Invert`, `Succeed`, `Retry(child, n)`, `Repeat(child, n)`, `Timeout(child, 2[s])`, `Cooldown(child, 500[ms])`.
- `plan.run_tree(tree, bb, period, max_ticks)` hace ticks hasta que el árbol termina.
- `tree.snapshot()` devuelve `{kind, name, status, children}` para las herramientas.

## Planificación por objetivos

Los estados del mundo son diccionarios. Una acción tiene precondiciones, efectos y un coste. Una precondición es un valor (debe ser igual) o un predicado; un efecto es un valor o una función del valor anterior.

⟦CODE 2⟧

- `plan(state, goal)` devuelve la secuencia más barata de nombres de acciones, `[]` si el objetivo ya se cumple, o `nil` si no hay ninguna. La búsqueda es A\* con desempate determinista.
- `solve(state, goal)` devuelve además `{steps, cost, state, expanded}`.
- `max_nodes` (por defecto 5000) acota la búsqueda.

## Descomposición de tareas

⟦CODE 3⟧

Los métodos se prueban en el orden en que se añadieron. `explain()` devuelve también qué método se eligió para cada tarea compuesta.

## Decisiones por utilidad

⟦CODE 4⟧

## Misiones

Una `Mission` tiene objetivos con prioridades. En cada tick elige el objetivo no cumplido más importante, planifica para él, ejecuta el manejador del paso actual y replanifica cuando un paso falla, cuando un paso deja de ser aplicable o cuando se activa un objetivo más importante.

⟦CODE 5⟧

- `tick(world)` devuelve `"idle"`, `"running"`, `"done"` o `"stuck"`.
- `run(world, period, max_ticks)` hace ticks hasta que no queda nada por hacer.
- `m.log` es un registro con marcas de tiempo de planes, pasos, fallos y objetivos alcanzados. `m.status()` devuelve el objetivo actual, el paso y el plan restante.
- Un objetivo se abandona tras `max_failures` (por defecto 3) pasos fallidos seguidos.

`examples/autonomy` ejecuta las cinco capas: un robot de reparto cuya batería baja a mitad de ruta, de modo que el objetivo de carga se adelanta al reparto y el reparto se replanifica después.

## Dónde se ejecuta

`std/plan` usa diccionarios y clausuras, así que funciona en el intérprete, en paquetes (`tulpa bundle`) en escritorios y placas Linux, y en microcontroladores sobre la [VM de Tulpa para firmware](embedded.md#the-whole-language-on-a-microcontroller): `tulpa build --target rp2040` sobre un programa que lo importe produce firmware (`std/plan` añade 64 KB de flash). La VM funciona a velocidad de intérprete. Si la misma placa necesita además un bucle de control a kilohercios, pon el planificador en una placa y el bucle, compilado estáticamente, en otra, y conéctalas con [Tulpa Link](link.md).
