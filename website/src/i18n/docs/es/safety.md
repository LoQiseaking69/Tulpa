# Demostrar la seguridad

Tulpa tiene cuatro tipos de límite de seguridad en el lenguaje y tres formas de comprobarlos.

| Límite | Se escribe | Significado |
|---|---|---|
| Dimensiones | `v: [m/s]`, `1[m] + 2[s]` | Una longitud nunca se suma a un tiempo ni se pasa donde se espera una velocidad. |
| Contratos | `require`, `ensure`, `assert` | Lo que necesita una función y lo que promete. |
| Invariantes | `invariant` en una estructura o en un bucle | Lo que sigue siendo cierto de un objeto, o entre iteraciones. |
| Envolventes | `always cond else { ... }` | Lo que sigue siendo cierto del sistema en ejecución, con una acción correctora. |

| Comprobación | Cuándo | Cubre |
|---|---|---|
| En ejecución | en cada ejecución: intérprete, paquetes, firmware nativo y la VM para firmware | las entradas que se producen |
| `tulpa verify` | bajo demanda; pruebas aleatorias con reducción | las entradas que genera |
| `tulpa prove` | bajo demanda; estática | **todas** las entradas que permiten las cláusulas `require` |

## `tulpa prove`

⟦CODE 0⟧

⟦CODE 1⟧

⟦CODE 2⟧

Para cada función y método de estructura, el demostrador reúne obligaciones:

| Obligación | Origen |
|---|---|
| `ensure ...` | cada postcondición |
| `assert` | cada aserción del cuerpo |
| preserves invariant ... | cada invariante de la estructura, para cada método |
| default fields satisfy invariant ... | cada invariante de la estructura, para un objeto recién creado |
| loop invariant holds on entry / is preserved | cada `while ... invariant` |
| `f(): require ...` | las precondiciones de cada función a la que llama |
| divisor is never zero | cada `/` y `%` |

y para cada máquina de estados: que todos los estados sean alcanzables, que ninguna transición quede oculta por otra anterior sin guarda para el mismo evento, y qué estados no tienen salida.

Cada obligación recibe una de cuatro respuestas:

- **proved**: se cumple para toda entrada que satisfaga las cláusulas `require`.
- **refuted**: las pruebas encontraron un contraejemplo, que se muestra. (Los hallazgos sobre máquinas se refutan directamente.)
- **unproved**: el demostrador no pudo decidir y las pruebas no encontraron contraejemplo.
- **skipped**: la función usa algo que el demostrador no modela (`try`/`catch`, tareas, reglas reactivas dentro de una función).

El código de salida es 1 si algo se refuta. Con `--strict` también es 1 si algo queda sin demostrar u omitido, lo que convierte `tulpa prove --strict` en un control de CI. `--json` imprime el informe para herramientas; el panel Proofs de .RAV IDE lo usa.

## Qué puede demostrar el demostrador

Ejecuta cada función de forma simbólica, un camino cada vez. Los números son expresiones lineales sobre los parámetros y los campos. Cada camino lleva cotas para cada símbolo y los hechos lineales de las ramas tomadas. Una obligación queda demostrada cuando su negación es imposible en todos los caminos.

Maneja:

- aritmética lineal sobre enteros, flotantes y magnitudes (en el SI);
- `if`/`elif`/`else`, `min`, `max`, `abs`, `clamp`, comparaciones, `and`/`or`/`not`;
- división entera y resto entre constantes;
- llamadas a otras funciones (en línea, o resumidas por sus cláusulas `ensure` cuando son recursivas);
- bucles: desenrollados cuando el número de iteraciones es conocido y pequeño, y si no, mediante `invariant`;
- campos de estructuras a través de `self`, suponiendo al entrar los invariantes de la estructura.

Los resultados no lineales (productos de dos variables, `sqrt`, `sin`) se mantienen como intervalos acotados, así que las obligaciones que dependen de su valor exacto vuelven como unproved.

**Supuestos.** Los flotantes se tratan como números reales, así que no se modela el redondeo. Un parámetro sin anotación de tipo se trata como un número. Las demostraciones tratan de la lógica de la función; no cubren el tiempo ni lo que hace el hardware.

## Escribir código demostrable

- Anota los parámetros: `x: int`, `x: float`, `v: [m/s]`. Los hechos sobre enteros son exactos.
- Indica la precondición de la que depende el código. `limit(x, lo, hi)` necesita `require lo <= hi`.
- Da a los bucles un `invariant` que implique lo que necesitas después del bucle.
- Satura con `clamp`, `min` y `max`; el demostrador sigue cada caso.

⟦CODE 3⟧

## Garantías que sobreviven al despliegue

- Cada `require`, `ensure`, invariante, `assert` y `always` se compila en el firmware nativo como comprobación en tiempo de ejecución. Una violación llama a `tulpa_violation(msg)`, que puedes sobrescribir para ejecutar una parada de emergencia.
- Las dimensiones se comprueban al compilar el firmware.
- `tulpa deploy` ejecuta primero el demostrador y se niega a compilar si se refuta alguna obligación.
- Para propiedades a nivel de sistema sobre distintos órdenes de eventos, usa `verify.explore` ([Simulación y verificación](simulation.md)).
