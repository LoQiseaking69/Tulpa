# Inicio rápido

Este recorrido lleva unos diez minutos. Escribirás un pequeño programa en Tulpa que usa unidades, un contrato, una máquina de estados y una envolvente de seguridad, lo ejecutarás contra el backend de dispositivos simulados, someterás sus contratos a fuzzing y luego lo abrirás en .RAV IDE.

## 1. Hola, mundo físico

Crea `conveyor.rav`. Cada fragmento de esta página se ejecutó con Tulpa 3.5 y la salida mostrada es real.

⟦CODE 0⟧

Ejecútalo:

⟦CODE 1⟧

⟦CODE 2⟧

Las unidades fluyen por la aritmética, así que `travel_time` devuelve segundos. Pasar un número sin unidades donde se espera `[m]`, o sumar metros a segundos, es un error en tiempo de ejecución con un mensaje legible, no un fallo silencioso.

## 2. Añade una máquina de estados y una envolvente de seguridad

Añade esto al mismo archivo:

⟦CODE 3⟧

Por defecto, cada dispositivo habla con el backend **simulador** determinista, así que esto funciona en cualquier máquina. Añade `--trace` para ver cada llamada a dispositivo, o `--hw` en una Raspberry Pi para manejar pines reales.

⟦CODE 4⟧

⟦CODE 5⟧

`tulpa graph` imprime código Mermaid que puedes pegar en cualquier Markdown que renderice diagramas:

⟦CODE 6⟧

## 3. Deja que Tulpa encuentre fallos por ti

`tulpa verify` genera entradas que cumplen las cláusulas `require` de cada función, comprueba las cláusulas `ensure` y reduce cualquier fallo a un contraejemplo mínimo.

⟦CODE 7⟧

⟦CODE 8⟧

## 4. Ábrelo en .RAV IDE

1. Inicia .RAV IDE y usa **File ▸ Open** para abrir la carpeta que contiene `conveyor.rav`.
2. Elige **current file** en el selector de destino y pulsa **▶ Run**.
3. Pulsa **Diagram** en la barra de herramientas para ver `Sorter` como diagrama de estados (con una pestaña **Mermaid source** al lado).
4. Abre **Tulpa Terminal** y prueba `$ verify conveyor.rav`.

Para controlar un modelo físico, consulta [Cosimulación](cosimulation.md). El [proyecto Morty](morty.md) incluido es un ejemplo completo.

## Siguientes pasos

- La [guía del lenguaje](language-guide.md) cubre a fondo cada construcción usada arriba.
- [Integración de dispositivos](device-integration.md) explica el simulador, `--hw`, la grabación y reproducción, CAN y BLE.
- La [galería de ejemplos](examples.html) tiene programas ejecutables con su salida esperada.
