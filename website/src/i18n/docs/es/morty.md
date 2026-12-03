# El proyecto Morty

**Morty** es una reescritura del [humanoide bípedo Morty](https://github.com/LoQiseaking69/Morty) hecha íntegramente en Tulpa, y la mejor referencia de principio a fin de cómo se ve una pila robótica completa en el lenguaje. **Morty Mk II** viene en Tulpa Field (Biblioteca ▸ *Morty — bipedal walking*): un humanoide de 24 actuadores con armadura gris sobre un chasis negro que camina con `std/walker` y luego mantiene el equilibrio en el sitio. El `workspace/morty/` de .RAV IDE (o `Documents\RAV IDE` tras instalar en Windows) aún contiene la primera versión, de 18 actuadores y solo equilibrio, hasta que se sincronice con Mk II.

![Morty manteniendo el equilibrio en el cosimulador](../assets/img/screens/02_cosim.webp)

## Cadena de control

`main.rav` ejecuta toda la pila a **100 Hz**, con la física a 500 Hz:

⟦CODE 0⟧

La parte de caminar es `std/walker`: un planificador de pasos (recto, lateral o girando a partir de un comando de velocidad, terminando con los pies juntos), la referencia de ZMP que implican esos pasos, el controlador de previsión de ZMP de Kajita con ganancias de la ecuación de Riccati discreta, trayectorias de balanceo cicloidales y cinemática inversa cerrada para una pierna con guiñada, alabeo y cabeceo de cadera, rodilla, y cabeceo y alabeo de tobillo. Las piernas son servos de posición rígidos, la carga de la gravedad se anticipa como −Jᵀ·f a partir de las fuerzas medidas en los pies, la pelvis camina 6 cm más baja que de pie para que las rodillas nunca se bloqueen rectas, y las articulaciones de alabeo de cadera se oponen al alabeo medido del tronco.

En paralelo funcionan un modelo de CdM informado por la física que se entrena en línea y predice caídas con 0,3 s de antelación, un bus de temas al estilo ROS (`/joint_states`, `/footstep`, `/disturbance`), envolventes de seguridad y una máquina de estados de comportamiento (`Standing` / `Walking` / `Bracing` / `Fallen`).

## Del original a Tulpa

| Original | En Tulpa (`examples/morty/` en Tulpa Field) |
|---|---|
| — | `lib/gait.rav`: el controlador de marcha, construido sobre `std/walker` (pasos, previsión de ZMP, balanceo, CI de pierna) con compensación de gravedad y realimentación del alabeo del tronco. |
| PINN de `rospinn.py`, cuya pérdida de CdM era la media de sus propias salidas | `lib/pinn.rav`: un modelo `nn::` de la dinámica del CdM entrenado en línea con datos del simulador, más un residual del modelo de péndulo invertido lineal (`std/lipm`). Predice el margen del punto de captura con 0,3 s de antelación. |
| La "pérdida" de RL de `rospinn.py`, `-log_prob.mean()` | `lib/policy.rav` y `train.rav`: PPO real (`std/rl`, GAE, objetivo recortado) sobre una observación de 80 rasgos que incluye la fase de la marcha. La política produce un residual sobre cualquiera de los dos controladores; `train.rav … walk` la entrena caminando. |
| — | `lib/balance.rav`: controlador de equilibrio por punto de captura (PD + estrategia de tobillo/cadera, en el marco de rumbo del robot). |
| Temas de ROS | `std/topics`: un bus tipado de publicación/suscripción sobre señales de Tulpa, para que las reglas `when` / `always` puedan vigilar temas. |
| `uart_comm.v` | `fpga/governor.rav`: un regulador de par RTL con precisión de ciclo (`std/rtl`) con UART RX/TX 8N1, paquetes comprobados por CRC, limitación, rampa y watchdog. MGP v2 lleva 24 canales (comandos de 51 bytes). `fpga/testbench.rav` lo comprueba bit a bit contra `fpga/protocol.rav` y escribe un VCD. `fpga/legacy.rav` porta los módulos originales de CPU, FPGA y UART. |
| XML de gEDA de `mortymb.py` | `board/motherboard.rav`: la placa en `std/eda`, con ERC, un presupuesto de potencia en vatios a través de los reguladores, una netlist y una BOM con costes. |
| `main.py` (iverilog + rosrun) | `main.rav`: la cadena completa de arriba. `models/morty.xml` lo genera `scripts/morty_model.py`. |

## Configuraciones de ejecución

Abre el proyecto y elige una en el selector de destino:

| Configuración | Qué hace |
|---|---|
| Morty — walking demo (sim) | Camina hacia delante 20 s en tiempo real y luego se detiene y queda de pie. |
| Morty — walk a curve (sim) | Camina una curva a la izquierda, se endereza y se detiene. |
| Morty — push recovery (sim) | Permanece en el sitio y se recupera de empujones programados. |
| Morty — hard shoves (sim) | Añade empujones mayores de lo que tobillos y caderas pueden absorber por sí solos. |
| Morty — with learned policy | Añade el residual de PPO entrenado. |
| Train residual policy (PPO) | Entrena contra empujones lo más rápido posible y guarda en `weights/`. |
| Train walking residual (PPO) | Entrena caminando, con empujones más suaves por el camino. |
| FPGA testbench (RTL → VCD) | Simula el regulador y abre la forma de onda. |
| Mainboard ERC / power / BOM | Comprueba la placa y escribe netlist, BOM y JSON en `out/`. |
| Unit tests | `tulpa test tests/morty_test.rav`. |

`main.rav` admite argumentos posicionales: los segundos de tiempo simulado, después un modo (`walk`, el predeterminado; `turn`; o `push`) y cualquiera de `hard` (más pasos al caminar, empujones extra en modo push), `policy` (usar el residual entrenado) y `nogov` (saltarse el regulador FPGA).

## Sin interfaz

⟦CODE 1⟧

⟦CODE 2⟧

La parte de hardware funciona sin simulador:

⟦CODE 3⟧

La ejecución de marcha de arriba es el cosimulador integrado de Tulpa Field controlado desde el equipo anfitrión, con MuJoCo 4.1. Los tiempos varían según la máquina.
