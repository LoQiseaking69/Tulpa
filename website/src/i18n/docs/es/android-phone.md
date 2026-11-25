# Tu teléfono como dispositivo: `phone::`

El módulo `phone` convierte el teléfono en un dispositivo embebido lleno de sensores. Las lecturas se devuelven como **magnitudes con unidades**, así que el análisis dimensional en el que te apoyas para los robots también funciona en tu teléfono.

## Sensores

| Llamada | Devuelve |
|------|---------|
| `phone::accel()` | `[x, y, z]` en m/s² (incluye la gravedad) |
| `phone::gravity()` | vector de gravedad, m/s² |
| `phone::linear()` | aceleración sin gravedad, m/s² |
| `phone::gyro()` | velocidad angular `[x, y, z]`, rad/s |
| `phone::mag()` | campo magnético, µT |
| `phone::orientation()` | `{yaw, pitch, roll}` en grados |
| `phone::heading()` | rumbo de la brújula, 0–360 grados |
| `phone::tilt()` | ángulo respecto a la horizontal, grados |
| `phone::shake()` | magnitud de la aceleración lineal, m/s² |
| `phone::light()` | iluminancia, lux |
| `phone::pressure()` | presión atmosférica, hPa |
| `phone::altitude()` | altitud barométrica, m |
| `phone::proximity()` | distancia, cm |
| `phone::battery()` · `phone::charging()` | 0–1 · booleano |
| `phone::steps()` | pasos desde el arranque (requiere el permiso de actividad física) |
| `phone::location()` | `{lat, lon, alt, accuracy, speed, bearing}` (activa antes la ubicación) |
| `phone::sample()` | todas las lecturas a la vez, como diccionario |
| `phone::has("baro")` | si un sensor está presente |

Para ahorrar batería, los sensores solo envían datos mientras se ejecuta un programa, el REPL o la pantalla Sensors. La pantalla **Sensors** (menú ⋮) muestra qué tiene tu teléfono y la llamada de cada sensor.

⟦CODE 0⟧

## Actuadores

| Llamada | Efecto |
|------|--------|
| `phone::vibrate(200[ms])` | vibra; una lista como `[100[ms], 50[ms], 100[ms]]` es un patrón |
| `phone::torch(true)` | enciende o apaga la linterna |
| `phone::say("hello")` | texto a voz |
| `phone::beep(880[Hz], 150[ms])` | un tono |
| `phone::toast("text")` | un aviso breve |
| `phone::notify("title", "text")` | una notificación del sistema |
| `phone::keep_awake(true)` | mantiene la pantalla encendida mientras se ejecuta el programa |
| `phone::gauge(name, value, min, max)` | un indicador en vivo en la pantalla Run |

Cuando un programa termina o se detiene, la linterna se apaga y la pantalla puede volver a suspenderse.

## Patrones que funcionan bien

**Muestrea con `every!`**, publica en una **señal** y deja que las **reglas** reaccionen:

⟦CODE 1⟧

Protege los límites físicos con **`always`** y gestiona los modos con una **`machine`**: consulta los ejemplos *Tilt guard* y *Shake alarm machine* de la biblioteca.

En un ordenador, las llamadas `phone::` informan "not available outside the Tulpa Field app", así que, si compartes código con .RAV IDE, mantén el acceso al teléfono en un módulo pequeño.
