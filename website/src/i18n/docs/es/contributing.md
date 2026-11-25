# Escribir documentación

Este sitio está en la carpeta [`website/`](https://github.com/LoQiseaking69/Tulpa/tree/main/website) del repositorio de Tulpa y se genera a partir de Markdown. Añadir una página lleva dos pasos y no requiere más herramientas que Node.js.

## Añadir una página

1. Crea `website/src/docs/my-page.md`. El primer `# Heading` se convierte en el título de la página.
2. Regístrala en `website/src/docs/_nav.json` dentro de la sección adecuada:

⟦CODE 0⟧

3. Previsualiza en local:

⟦CODE 1⟧

Al hacer push a `main`, GitHub Actions recompila y despliega el sitio.

## Funciones de Markdown

| Función | Cómo |
|---|---|
| Resaltado de Tulpa | Encierra el código con ` ```tulpa ` (también `rav`). También se resaltan `bash`, `json`, `python`, `rust`, `toml`, `yaml`, `xml`, `lua` y `powershell`. |
| Salida del programa | Enciérrala con ` ```text `. |
| Notas destacadas | Una cita que empiece por `> [!NOTE]`, `> [!TIP]`, `> [!WARNING]` o `> [!IMPORTANT]`. |
| Enlaces entre páginas | Enlaza el archivo Markdown: `[CLI](cli.md)` o `[units](language-guide.md#units-of-measure)`. Se reescriben a `.html` al compilar. |
| Imágenes | Ponlas en `src/assets/img/` y enlaza `../assets/img/...`. |
| Índice | Se genera automáticamente a partir de los títulos `##` y `###`. |

> [!TIP]
> Cada página tiene un enlace **Edit this page** que abre el archivo fuente en GitHub.

## Páginas leídas del repositorio

Las páginas de la guía del lenguaje, las bibliotecas, la integración de dispositivos y la configuración del editor se generan directamente desde `docs/language_guide.md`, `docs/libraries.md`, `docs/device_integration.md` y `editors/README.md`, y la galería de ejemplos desde `examples/`. Hay una sola copia de cada uno: edita el archivo en su sitio y el sitio lo recogerá en la siguiente compilación. Estas páginas se registran en `_nav.json` con `"repo"` en lugar de `"file"`:

⟦CODE 2⟧

## Fragmentos de las páginas principales

El código de las páginas principales viene de `website/src/snippets/`, cada fragmento con su salida real en un archivo `.out.txt`. Después de cambiar el lenguaje, recompila y actualízalos:

⟦CODE 3⟧

## Estilo

- Empieza por lo que el lector puede hacer y luego da los detalles.
- Mantén los ejemplos de código ejecutables y muestra la salida real en un bloque `text`.
- Usa unidades en los ejemplos (`0.5[m/s]`, no `0.5`). Es la razón de ser del lenguaje.

## Traducciones

Los textos traducidos de las páginas están en `website/src/i18n/<lang>.json`, y los documentos traducidos en `website/src/i18n/docs/<lang>/<slug>.md`. En una traducción, cada bloque de código se escribe como un marcador `⟦CODE n⟧` que se copia del original en inglés al compilar, y los títulos deben mantener el mismo orden y número que en inglés. Comprueba la cobertura con `python3 scripts/i18n.py` y `python3 scripts/docs_i18n.py check`.
