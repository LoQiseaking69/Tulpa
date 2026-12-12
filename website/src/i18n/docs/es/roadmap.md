# Hoja de ruta

## Publicado

### Tulpa

| Versión | Novedades |
|---|---|
| **Tulpa 3.7** | El registro de paquetes para desarrolladores externos: identificadores y páginas de autor, comprobaciones al publicar con vista previa y confirmación, `tulpa pkg outdated`, `pin` y `resolve`, una caché sin conexión, soporte de proxy y el registro alojado por defecto. Incluye lo que necesita SephOS: el destino `x86_64-kernel`, `os::`, `crypto::` y la E/S de procesos. |
| **Tulpa 3.6** | El ecosistema robótico: MuJoCo nativo y la API tipada `std/mujoco` (nativa o cosimulada, protocolo 2); un LSP consciente de la robótica; `proc::` / `std/proc` con ejecución remota sobre Link; cifrado de extremo a extremo de Tulpa Link en nodos host y de firmware, y TLS 1.3 para la cosimulación; paquetes y el registro comunitario con versiones firmadas y compilaciones nativas por plataforma; aprendizaje por refuerzo (PPO, SAC, TD3, DQN) sobre MuJoCo, MJX y MuJoCo Warp, con backends JAX/PyTorch, experimentos y exportación a ONNX. |
| **Tulpa 3.5** | Todo el lenguaje en microcontroladores: la VM de Tulpa para firmware, que `tulpa build --target <board>` usa automáticamente para programas fuera del subconjunto estático; un nodo Tulpa Link en firmware sobre UDP y UART, con `tulpa link bridge`; `pack::` y `json::` en firmware. Con licencia Business Source License 1.1. |
| **Tulpa 3.4** | Autonomía (`std/plan`: árboles de comportamiento, GOAP, HTN, misiones); middleware Tulpa Link (`std/link`); demostraciones estáticas (`tulpa prove`); física determinista y chips emulados (`std/world`, `std/emu`); exploración exhaustiva (`std/verify`); `match` nativo; paquetes autónomos y `tulpa deploy`. |
| **Tulpa 3.3** | Interfaces y el SDK de controladores (`std/driver`, controladores MPU-6050 / PCA9685 / MCP3008); compilación nativa de estructuras, dispositivos, máquinas de estados, monitores `always` y bucles `every!`; ejecutables autónomos; destinos embebidos para RP2040, ESP32, ESP32-S2/S3/C3/C6 y Cortex-M / RISC-V genéricos, con proyectos de firmware mediante `tulpa new`. |
| **Tulpa 3.2** | Los módulos `nn`, `pack`, `json`, `tlm` y `cosim`; la biblioteca `std/` (rtl, eda, rl, lipm, topics, frame); sobrecarga de operadores para objetos nativos; la ruta de búsqueda de bibliotecas. |
| **Tulpa 3.1** | Código nativo tipado por unidades, CAN y Bluetooth LE, reproducción con marcas de tiempo, la extensión de VS Code y el empaquetado de versiones. |
| **Tulpa 3.0** | VM de bytecode, generación de código LLVM, el backend gpiochip, reglas de tiempo (`when … for`, `after … within … ensure`), el reloj virtual y el LSP. |
| **Tulpa 2.0** | Unidades de medida, tipos comprobados en ejecución, argumentos con nombre, `\|>`, estructuras con invariantes, máquinas de estados, señales y reglas `when`, monitores `always`, módulos, fuzzing de contratos (`tulpa verify`), grabación y reproducción, PWM y Servo. |

### .RAV IDE

| Versión | Novedades |
|---|---|
| **.RAV IDE 2.7** | Tulpa 3.7: la vista Packages (explorar, instalar, actualizar, fijar y publicar paquetes del registro) y un ajuste de registro. La 2.7.1 se ajusta a la pantalla al abrirse: maximizada en portátiles y ventanas de VM, con el editor como área principal. Preinstalado en SephOS, donde la vista Packages funciona a través del gestor de permisos de SephOS desde la imagen de escritorio r4. |
| **.RAV IDE 2.6** | Una barra de actividad y una barra lateral al estilo de VS Code, y la columna de chat de Tulpa AI, con la clave de API en el almacén de credenciales del sistema. |
| **.RAV IDE 2.5** | Tulpa 3.6: el panel y el menú Robotics (validación de modelos, controles, física, grabación y reproducción, experimentos de RL), el protocolo de cosimulación 2 y un servidor de cosimulación sin interfaz sobre TLS 1.3 para programas remotos. |
| **.RAV IDE 2.4** | Nueva identidad y capturas; el instalador actualiza las instalaciones anteriores en su sitio y conserva los proyectos y ajustes. El repositorio es ahora [dotRAV_IDE](https://github.com/LoQiseaking69/dotRAV_IDE). |
| **.RAV IDE 2.3** | Tulpa 3.5: las compilaciones de firmware indican el nivel usado (código nativo estático o la VM de Tulpa), una acción Link Bridge para placas en un puerto serie y el proyecto Firmware VM lab. |
| **.RAV IDE 2.2** | Panel Proofs, Deploy Project to Board, Bundle, un panel Network de Tulpa Link y el proyecto incluido Autonomy lab. |
| **.RAV IDE 2.1** | Flujos de Tulpa 3.3: Run Natively, Build Firmware for Board…, New Firmware Project…, tipos de ejecución `native`/`firmware`, resaltado y documentación del SDK de controladores. |
| **.RAV IDE 2.0** | El IDE de Tulpa: editor con LSP, cosimulación MuJoCo al mismo paso, telemetría, visores de formas de onda / máquinas / BOM, terminal de Tulpa, CLI sin interfaz, instalador para Windows y el proyecto Morty. |

### Tulpa Field

| Versión | Novedades |
|---|---|
| **Tulpa Field 1.6** | El runtime de Tulpa 3.6 con MuJoCo nativo: un espacio de trabajo robótico (validación de modelos, controles, física, instantáneas, grabación, experimentos de RL), el protocolo de cosimulación 2 en el dispositivo y una identidad de Tulpa Link respaldada por Keystore para Link cifrado. |
| **Tulpa Field 1.5** | Tulpa Field en iPhone y iPad (una app en SwiftUI, publicada como IPA y fuente de AltStore) junto a Android, sobre el runtime de Tulpa 3.5, con una guía y un ejemplo para ejecutar todo el lenguaje en un microcontrolador. |
| **Tulpa Field 1.3** | El runtime de Tulpa 3.4 en Android: planificación, Tulpa Link, física y emulación de chips, con nuevos ejemplos y guías. |
| **Tulpa Field 1.2** | El runtime de Tulpa 3.3 en Android con el SDK de controladores, y *Your phone as an Imu*: la interfaz `Imu` de `std/driver` implementada sobre los sensores del teléfono. |

### TulpaTutor

| Versión | Novedades |
|---|---|
| **TulpaTutor 1.1** | Un arranque animado con el logotipo del Tutor con las alas desplegadas, y pantallas de inicio nativas en negro que dan paso a él. |
| **TulpaTutor 1.0** | El curso interactivo sobre Tulpa 3.5 compilado a WebAssembly: 60 lecciones en 10 módulos, 306 fragmentos ejecutables, 60 ejercicios corregidos, 122 preguntas de test, 14 retos y la Certificación de dominio. Web, Android e iOS. |

### Tulpa AI

| Versión | Novedades |
|---|---|
| **Tulpa AI 0.2 (vista previa)** | El asistente agéntico para desarrolladores de Tulpa en Android e iOS: chat en streaming, un agente que comprueba y repara su código con la cadena de herramientas real, y un modelo especializado en datos de Tulpa verificados por el compilador que solo entra en producción cuando supera a su predecesor en el examen. |

## Previsto

- CAN-FD e ISO-TP (diagnóstico UDS) sobre la capa CAN.
- Modo periférico BLE (servidor GATT), para que una Raspberry Pi pueda actuar como sensor.
- Código estático y de VM en una misma imagen de firmware (un bucle de control nativo que llama a un programa de la VM).
- Más controladores de referencia (BMP280, VL53L0X, INA219) y un paquete de soporte para placas STM32.
- Publicar la extensión de VS Code en el Marketplace y en Open VSX.

## Alcance actual

Ser claros sobre los límites forma parte del diseño:

- La compilación nativa estática cubre estructuras, dispositivos, máquinas de estados, monitores, `match` y bucles de tiempo. Los diccionarios, las clausuras, `try`, las tareas y las señales se ejecutan en el intérprete, en paquetes y, en microcontroladores, sobre la VM de Tulpa para firmware, a velocidad de intérprete. Una imagen de firmware es o código nativo estático o un programa de la VM, no una mezcla.
- `nn::`, `cosim::`, los módulos de bus de campo, el acceso a archivos y el fuzzing de contratos solo funcionan en destinos de escritorio y Linux.
- `tulpa prove` trabaja sobre funciones individuales con aritmética lineal y trata los flotantes como reales.
- El fuzzing de contratos explora casos de prueba. No es una demostración matemática de corrección.
- Las envolventes de seguridad en ejecución detectan violaciones en puntos de control definidos. No son enclavamientos de seguridad de hardware independientes.
- La grabación y reproducción valida interacciones y tiempos de software grabados. No establece la equivalencia entre una simulación y el mundo físico.

Las aplicaciones que necesitan certificación de seguridad funcional siguen necesitando una arquitectura de seguridad independiente adecuada, protecciones de hardware y un proceso de certificación.
