# Proyectos y configuraciones de ejecución

Un proyecto de .RAV IDE es una carpeta. Si contiene un `ravide.json`, .RAV IDE lee de él el nombre del proyecto, su modelo de simulación, su archivo de entrada y sus configuraciones de ejecución. Sin él, la carpeta se abre igualmente y puedes ejecutar el archivo actual. Los proyectos creados antes del cambio de marca conservan su `hermisim.json`; .RAV IDE y Tulpa Field leen cualquiera de los dos nombres.

## `ravide.json`

Este es el archivo que acompaña al proyecto Morty (recortado):

⟦CODE 0⟧

### Campos del proyecto

| Campo | Obligatorio | Significado |
|---|---|---|
| `name` | no | Nombre que se muestra en el explorador y en el título de la ventana. Por defecto, el nombre de la carpeta. |
| `description` | no | Texto libre. |
| `model` | no | Modelo XML de MuJoCo, relativo a la carpeta del proyecto. Se carga al abrir el proyecto y lo usan las configuraciones `cosim`. |
| `entry` | no | Archivo que se abre en el editor al abrir el proyecto. |
| `run_configurations` | no | Lista de configuraciones de ejecución (abajo). |

### Campos de una configuración de ejecución

| Campo | Por defecto | Significado |
|---|---|---|
| `name` | — | Etiqueta en el selector de destino y en el menú **Run ▸ Configurations**. |
| `kind` | `run` | Uno de los tipos de abajo. |
| `file` | — | Archivo Tulpa, relativo a la carpeta del proyecto. |
| `args` | `[]` | Argumentos extra del programa, disponibles como `ARGS`. |
| `realtime` | `1.0` | Para `cosim`: `0` va lo más rápido posible, `1` es tiempo real, `2` es 2× y así sucesivamente. Ajusta el control deslizante de velocidad. |
| `target` | `rp2040` | Para `firmware`: el destino nativo (`tulpa targets` los lista), por ejemplo `esp32c3`. .RAV IDE 2.1+. |

El directorio de trabajo es la carpeta del proyecto.

### Tipos

| Tipo | Ejecuta |
|---|---|
| `run` | `tulpa <file> [args]` |
| `test` | `tulpa test <file>` |
| `verify` | `tulpa verify <file>` |
| `check` | `tulpa check <file>` |
| `bytecode` | `tulpa bytecode <file>` |
| `build` | `tulpa build <file> -o <file>.o` |
| `native` | `tulpa build <file> --target sim --exe -o <file>-native` y después lo ejecuta con `[args]` (Tulpa 3.3+) |
| `prove` | `tulpa prove [args] <file>` |
| `bundle` | `tulpa bundle <file> -o <file>-app` |
| `deploy` | `tulpa deploy <folder of file> [args]`, por ejemplo `"args": ["--dry-run"]` |
| `firmware` | `tulpa build <file> --target <target> -o <file>-<target>.o`, donde `target` es un campo de la configuración (por defecto `rp2040`) |
| `vm` | `tulpa build <file> --target sim --exe --dynamic -o <file>-vm` y después lo ejecuta: el programa sobre la VM de Tulpa para firmware. .RAV IDE 2.3+ |
| `cosim` | Carga `model`, inicia un servidor de cosimulación, define `TULPA_COSIM` y luego ejecuta `tulpa <file> [args]`. |

> [!TIP]
> Ten una configuración `cosim` con `realtime: 0` para entrenamiento o experimentos por lotes, y otra a `1.0` para observar el robot. Ambas pueden apuntar al mismo archivo con distintos `args`.

## Estructura sugerida

⟦CODE 1⟧

`import` resuelve primero respecto al archivo que importa y después por la ruta de búsqueda de bibliotecas, que incluye el `std/` de la cadena de herramientas y todo lo que haya en `TULPA_PATH`.
