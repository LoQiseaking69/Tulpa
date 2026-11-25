# TulpaTutor

TulpaTutor es el curso interactivo de Tulpa. Ejecuta **Tulpa 3.5 compilado a WebAssembly**, con el mismo intérprete, VM de bytecode, unidades, contratos, máquinas de estados, señales, bus de hardware simulado y biblioteca `std/` que usa la cadena de herramientas de escritorio. No hay servidor: tu código se ejecuta en tu dispositivo.

Está disponible como [app web](https://loqiseaking69.github.io/TulpaTutor/), APK para Android e IPA para iOS. Consulta la [página de descargas](../download.html#tutor).

![Inicio de TulpaTutor](../assets/img/tutor/home.webp)

## El curso

Diez módulos y 60 lecciones te llevan de `print` a robots autónomos:

| Módulo | Lecciones |
|---|---|
| Primeros pasos | Bienvenida, valores, variables, primeras unidades, leer errores, flujo de trabajo |
| Sintaxis y fundamentos | Números, cadenas, booleanos, operaciones bit a bit, expresiones, formato |
| Tipos y estructuras de datos | Listas, diccionarios, rangos, unidades a fondo, anotaciones, bytes |
| Funciones y módulos | Funciones, argumentos con nombre y tuberías, clausuras, contratos, recursión, módulos |
| Control de flujo y lógica | Bifurcaciones, bucles `while` y `for`, `match`, errores, máquinas de estados |
| Funciones avanzadas | Macros, señales, reglas `when`, monitores `always`, verificación, máquinas avanzadas |
| Orientación a objetos | Estructuras, métodos, invariantes, operadores, interfaces, composición |
| Concurrencia y asincronía | Tareas, tuberías, tiempo, `every!`, reglas de tiempo, Tulpa Link |
| Hardware y embebidos | GPIO, I2C, SPI y UART, PWM y servos, PID, controladores |
| Robótica y simulación | Cinemática, filtrado, árboles de comportamiento, planificación, mundos físicos, un rover como proyecto final |

Las lecciones contienen 306 fragmentos ejecutables y editables, 60 ejercicios y 122 preguntas de test. Un ejercicio se comprueba ejecutando tu programa: tiene que producir la salida esperada y superar comprobaciones ocultas.

> [!NOTE]
> El curso se valida en CI. Antes de publicar una versión, cada fragmento y cada solución de ejercicio se ejecuta con el runtime, y se comprueba que el código inicial de cada ejercicio no pase ya por sí solo.

## Más allá de las lecciones

- **Práctica**: repaso con repetición espaciada, ejercicios de código de las lecciones terminadas y rondas relámpago cronometradas.
- **Retos**: 14 problemas independientes, de fáciles a difíciles, con pruebas ocultas.
- **Explorar**: un editor con diagnósticos y autocompletado en vivo, un REPL, diagramas de máquinas de estados, fuzzing de contratos, un ejecutor `define_test!`, programas de ejemplo y una referencia del lenguaje con búsqueda.
- **Certificación de dominio**: 20 preguntas de un banco de 32 y 3 programas finales comprobados por el runtime, con un certificado que puedes guardar como imagen.
- **Progreso**: XP y niveles, rachas, un desglose de habilidades y 14 logros.

## Instalación

| Plataforma | Cómo |
|---|---|
| Web | Abre la [app web](https://loqiseaking69.github.io/TulpaTutor/). Funciona sin conexión una vez cargada. |
| Android | Instala `TulpaTutor-<version>.apk` (Android 8.0+). |
| iPhone y iPad | Instala `TulpaTutor-<version>.ipa` con AltStore, SideStore o Sideloadly (iOS 15+). |
| Autoalojado | Descomprime `TulpaTutor-web-<version>.zip` en cualquier servidor de archivos estáticos. |

El código fuente, las instrucciones de compilación y el formato de las lecciones están en el [repositorio de TulpaTutor](https://github.com/LoQiseaking69/TulpaTutor).
