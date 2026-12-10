# Tulpa AI

Tulpa AI es la plataforma agéntica para desarrolladores de Tulpa: un asistente de IA que escribe, corrige y explica código Tulpa, y verifica lo que escribe con la cadena de herramientas real de `tulpa` antes de responder. Está en **vista previa pública**: el chat es gratis para todos en el [chat web](https://tulpa-api-production.up.railway.app), y Pro añade el agente, las herramientas y un servidor MCP. Las apps de Android e iOS son versiones preliminares.

> [!NOTE]
> Tulpa AI es una app distinta de [Tulpa Field](android.md). Tulpa Field es un IDE sin conexión que ejecuta Tulpa en tu teléfono; Tulpa AI es un asistente que te ayuda a escribirlo.

## Qué puede hacer

| Tarea | Qué pasa |
|---|---|
| **Escribir** | Genera programas, controladores, máquinas de estados y misiones en Tulpa idiomático. |
| **Corregir** | Recibe tu código y un diagnóstico del compilador y devuelve una versión que pasa `tulpa check`. |
| **Explicar** | Recorre el código y las funciones del lenguaje: unidades, contratos, máquinas, señales, envolventes de seguridad. |
| **Documentar** | Escribe comentarios de documentación y notas de uso para código existente. |
| **Modo agente** | Planifica un cambio, ejecuta `tulpa check`, `run`, `test` y `prove` en un entorno aislado, repara a partir de los diagnósticos y te presenta un diff para que lo apruebes. |

Las apps incluyen un paquete de conocimiento creado a partir de esta documentación, los ejemplos y la biblioteca `std/`, para que el asistente pueda citar la API correcta. También conoce .RAV IDE, Tulpa Field y TulpaTutor.

## Cómo se construye el modelo

El modelo de Tulpa AI está especializado en ejemplos de chat y de agente generados por la propia cadena de herramientas de Tulpa. Cada ejemplo de entrenamiento se basa en salidas reales de `tulpa check` y `tulpa run`: programas que compilan y producen el resultado indicado, errores reales del compilador y sus correcciones, explicaciones, documentación y trayectorias de uso de herramientas en varios pasos.

El entrenamiento sigue un orden fijo:

1. Se hace el examen al modelo de partida.
2. Se ajusta con los datos de Tulpa.
3. Se hace el mismo examen al modelo nuevo.
4. El modelo nuevo solo entra en producción si su puntuación global supera a la del modelo actual.

Así, una versión nueva no puede hacer que el asistente sea peor en Tulpa que la anterior.

## El examen

Cada modelo lo califica el compilador real de `tulpa`, no otro modelo:

| Sección | Mide |
|---|---|
| Conocimiento | Preguntas verificadas por el compilador sobre el lenguaje y sus bibliotecas |
| Generación de código | pass@1 en tareas ejecutables: el programa debe ejecutarse e imprimir la salida correcta |
| Programas reservados | Programas Tulpa reales que nunca estuvieron en los datos de entrenamiento |
| Agente | Tareas de principio a fin en el bucle del agente con `tulpa` 3.5.0 |

Los últimos resultados están en la [página de Tulpa AI](../ai.html#model).

## Apps

- **Android**: una app nativa con chat en streaming, el agente, proyectos, un editor y herramientas.
- **iOS**: una app en SwiftUI con las mismas pantallas (iOS 17+), que durante la vista previa se instala con AltStore o SideStore.

El modelo se ejecuta en los servidores de HermiTech; los pesos no se distribuyen. Pro es una suscripción mensual que se contrata desde el chat web con Stripe Checkout. Para licencias comerciales, contacta con [HermiTech Holdings LLC](https://hermi-tech-web.vercel.app/pages/contact/).
