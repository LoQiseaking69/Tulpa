# El proyecto Morty

.RAV IDE incluye **Morty**, una reescritura del [humanoide bípedo Morty](https://github.com/LoQiseaking69/Morty) hecha íntegramente en Tulpa. Usa todas las bibliotecas de la 3.2 y es la mejor referencia de principio a fin de cómo se ve una pila robótica completa en el lenguaje. Lo encontrarás en `workspace/morty/`, o en `Documents\RAV IDE` tras instalar en Windows.

![Morty manteniendo el equilibrio en el cosimulador](../assets/img/screens/02_cosim.webp)

## Cadena de control

`main.rav` ejecuta toda la pila a **100 Hz**, con la física a 500 Hz:

⟦CODE 0⟧

En paralelo funcionan un modelo de CdM informado por la física que se entrena en línea y predice caídas con 0,3 s de antelación, un bus de temas al estilo ROS, envolventes de seguridad y una máquina de estados de comportamiento (`Standing` / `Bracing` / `Fallen`).

## Del original a Tulpa

| Original | En Tulpa (`workspace/morty/`) |
|---|---|
| PINN de `rospinn.py`, cuya pérdida de CdM era la media de sus propias salidas | `lib/pinn.rav`: un modelo `nn::` de la dinámica del CdM entrenado en línea con datos del simulador, más un residual del modelo de péndulo invertido lineal (`std/lipm`). Predice el margen del punto de captura con 0,3 s de antelación. |
| La "pérdida" de RL de `rospinn.py`, `-log_prob.mean()` | `lib/policy.rav` y `train.rav`: PPO real (`std/rl`, GAE, objetivo recortado). La política produce un residual sobre el controlador. |
| — | `lib/balance.rav`: controlador de equilibrio por punto de captura (PD + estrategia de tobillo/cadera). |
| Temas de ROS | `std/topics`: un bus tipado de publicación/suscripción sobre señales de Tulpa, para que las reglas `when` / `always` puedan vigilar temas. |
| `uart_comm.v` | `fpga/governor.rav`: un regulador de par RTL con precisión de ciclo (`std/rtl`) con UART RX/TX 8N1, paquetes comprobados por CRC, limitación, rampa y watchdog. `fpga/testbench.rav` lo comprueba bit a bit contra `fpga/protocol.rav` y escribe un VCD. `fpga/legacy.rav` porta los módulos originales de CPU, FPGA y UART. |
| XML de gEDA de `mortymb.py` | `board/motherboard.rav`: la placa en `std/eda`, con ERC, un presupuesto de potencia en vatios a través de los reguladores, una netlist y una BOM con costes. |
| `main.py` (iverilog + rosrun) | `main.rav`: la cadena completa de arriba. |

## Configuraciones de ejecución

Abre el proyecto y elige una en el selector de destino:

| Configuración | Qué hace |
|---|---|
| Morty — balance demo (sim) | 20 s de equilibrio en tiempo real. |
| Morty — hard shoves (sim) | Añade empujones más allá de los límites del controlador base. |
| Morty — with learned policy | Añade el residual de PPO entrenado. |
| Train residual policy (PPO) | Entrena lo más rápido posible y guarda en `weights/`. |
| FPGA testbench (RTL → VCD) | Simula el regulador y abre la forma de onda. |
| Mainboard ERC / power / BOM | Comprueba la placa y escribe netlist, BOM y JSON en `out/`. |
| Unit tests | `tulpa test tests/morty_test.rav`. |

`main.rav` admite argumentos posicionales: los segundos de tiempo simulado y después cualquiera de `hard` (empujones extra), `policy` (usar el residual entrenado) y `nogov` (saltarse el regulador FPGA).

## Sin interfaz

⟦CODE 1⟧

⟦CODE 2⟧

La parte de hardware funciona sin simulador:

⟦CODE 3⟧

Las salidas de arriba son de una ejecución real con Tulpa 3.2.0 y MuJoCo 4.0.1. Los tiempos varían según la máquina.
