# CLI sin interfaz y CI

Todo lo que ejecuta el IDE también puede ejecutarse sin pantalla, y así funcionan las pruebas y la CI del propio .RAV IDE.

## `tulpa_bridge`

Desde una copia del código fuente, usa `python -m tulpa_bridge`. La versión instalada para Windows incluye la misma herramienta como `ravide-cli`, y `python main.py run|exec|doctor` es equivalente.

| Comando | Qué hace |
|---|---|
| `run <script> --model <m.xml> [--realtime X] [--timeout S] [--quiet] [-- args...]` | Inicia un servidor de cosimulación para el modelo, define `TULPA_COSIM` y ejecuta el script al mismo paso. `--realtime 0` (el valor por defecto) va lo más rápido posible. |
| `exec <script> [-- args...]` | Ejecuta un programa Tulpa sin simulador. |
| `doctor` | Informa sobre la cadena de herramientas, la biblioteca estándar, MuJoCo, una autoprueba de cosimulación y el backend de renderizado. |

⟦CODE 0⟧

⟦CODE 1⟧

`doctor` termina con un código distinto de cero si falla la cadena de herramientas o la autoprueba de cosimulación. Un fallo en la sonda de renderizado solo es fatal con `--render`, porque los ejecutores de CI no suelen tener GPU.

## Ejemplo de trabajo de GitHub Actions

⟦CODE 2⟧

## Prueba rápida del IDE y capturas

⟦CODE 3⟧

`ide_smoke.py` controla el IDE real fuera de pantalla y guarda capturas. Las imágenes de esta documentación se generaron así.
