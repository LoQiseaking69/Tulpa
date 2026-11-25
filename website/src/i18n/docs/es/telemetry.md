# Telemetría y visores

Los programas se comunican con el IDE mediante el módulo `tlm::`. Cuando está definido `TULPA_TELEMETRY=1` (.RAV IDE lo define en cada ejecución), cada llamada imprime una línea `@@tlm {json}` en la salida estándar que el IDE recoge. Sin ella, las llamadas no hacen nada, así que el mismo programa se mantiene en silencio en la línea de comandos y en CI.

## Llamadas `tlm::`

| Llamada | Efecto en .RAV IDE |
|---|---|
| `tlm::plot(name, value, t=nil)` | Añade una muestra a la serie con ese nombre en **Telemetry**. Sin `t`, el eje x es el tiempo desde que arrancó el programa. |
| `tlm::event(name, data)` | Envía un marcador o un evento de registro. |
| `tlm::status(text)` | Sustituye el texto de la barra de estado, por ejemplo `Standing margin=11.1 cm`. |
| `tlm::artifact(path, kind)` | Ofrece abrir un archivo generado por el programa: un VCD, un CSV o una netlist. |
| `tlm::enabled()` | `true` cuando la telemetría está activada. |

⟦CODE 0⟧

En la línea de comandos esto solo imprime `ticks: 5 telemetry: false`. Con la telemetría activada, el flujo que analiza el IDE tiene este aspecto:

⟦CODE 1⟧

⟦CODE 2⟧

## Panel de telemetría

Las series aparecen a medida que llegan. Activa o desactiva cada una en la lista, usa **Auto-range** para reajustar y **Clear** para reiniciar entre ejecuciones.

## Visor de formas de onda

`std/rtl` escribe archivos VCD estándar con `sim.trace("out.vcd")`. Ábrelos desde el explorador, o emite `tlm::artifact("out/governor.vcd", "vcd")` para que el IDE ofrezca abrir el archivo al terminar la ejecución. El visor admite zoom, desplazamiento, cursor y filtrado de señales, y también lee VCD de simuladores Verilog.

![Visor de formas de onda con el regulador de par de Morty](../assets/img/screens/03_vcd.webp)

## Diagramas de máquinas

Pulsa **Diagram** en la barra de herramientas para representar cada `machine` del archivo actual como diagrama de estados, con una pestaña **Mermaid source** al lado. En la línea de comandos, `tulpa graph file.rav` imprime los mismos diagramas en Mermaid.

## Visor de BOM y netlist

Las placas escritas con `std/eda` pueden exportar una BOM, una netlist y una descripción en JSON (`write_bom`, `write_netlist`, `write_json`). Abre el CSV desde el explorador y .RAV IDE lo muestra como tabla: cantidad, tipo, valor, huella, MPN y designadores de referencia. Los resultados de ERC y el presupuesto de potencia se imprimen en la consola al ejecutar el programa de la placa.

![Visor de BOM de la placa base de Morty](../assets/img/screens/05_bom.webp)
