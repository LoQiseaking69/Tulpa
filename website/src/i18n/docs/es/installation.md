# Instalación

Tulpa se distribuye como un único binario, `tulpa`, más la biblioteca `std/`. .RAV IDE incluye esa cadena de herramientas, así que en Windows el instalador del IDE es la forma más rápida de obtener ambos.

## .RAV IDE en Windows (recomendado)

Descarga `RAVIDE-Setup-<version>-x64.exe` desde las [versiones de .RAV IDE](https://github.com/LoQiseaking69/dotRAV_IDE/releases). El instalador:

- incluye el IDE, MuJoCo y la cadena de herramientas de Tulpa (`tulpa.exe` + `std/`)
- puede añadir `tulpa` a tu `PATH` y asociar los archivos `.rav` / `.tlp`
- se instala por usuario sin permisos de administrador, o para todos los usuarios

Los proyectos editables, incluido Morty, se copian en `Documents\RAV IDE`.

## Paquetes de Tulpa

Los paquetes los genera el flujo `release` en cada etiqueta `v*` y se adjuntan a las [versiones de Tulpa](https://github.com/LoQiseaking69/Tulpa/releases).

| Plataforma | Paquete | Instalación |
|---|---|---|
| Linux x86_64 / arm64 / armv7 (Raspberry Pi 3/4/5) | `tulpa-<version>-<target>.tar.gz` | descomprime y ejecuta `./install.sh` o `sudo ./install.sh /usr/local` |
| Debian / Ubuntu / Raspberry Pi OS | `tulpa_<version>_<arch>.deb` | `sudo apt install ./tulpa_<version>_<arch>.deb` |
| macOS (Intel / Apple silicon) | `tulpa-<version>-<x86_64\|aarch64>-apple-darwin.tar.gz` | descomprime y pon `tulpa` en tu `PATH` |
| Windows | Instalador de .RAV IDE | ver arriba, o compila desde el código fuente |
| VS Code | `tulpa-lang-<version>.vsix` | `code --install-extension tulpa-lang-<version>.vsix` |

> [!NOTE]
> La última versión es **v3.7.0**: el registro para desarrolladores externos (identificadores y
> páginas de autor, comprobaciones al publicar con vista previa y confirmación, `tulpa pkg outdated`, `pin` y
> `resolve`, una caché sin conexión, soporte de proxy y el registro alojado por defecto), con la vista
> Packages de .RAV IDE 2.7, sobre el ecosistema robótico de la 3.6.

## Compilar Tulpa desde el código fuente

Requiere Rust **1.82** o posterior.

⟦CODE 0⟧

Instálalo con `scripts/deploy.sh [PREFIX]`. `scripts/release.sh` genera el tarball, el `.deb` y el `.vsix` para el host, y `scripts/cross_compile.sh` compila de forma cruzada para una Raspberry Pi.

La compilación nativa (`tulpa build`) necesita además **clang 14+** en tu `PATH`.

Las compilaciones de firmware también necesitan el SDK de la placa:

- **RP2040:** el [Pico SDK](https://github.com/raspberrypi/pico-sdk) 2.x, con `PICO_SDK_PATH` definido.
- **Familia ESP32:** [ESP-IDF](https://docs.espressif.com/projects/esp-idf/) 5.x. Los chips Xtensa (ESP32, S2, S3) también necesitan el clang de Espressif: `python $IDF_PATH/tools/idf_tools.py install esp-clang`.

## Ejecutar .RAV IDE desde el código fuente (Linux, macOS, Windows)

Clona ambos repositorios uno junto al otro, con Tulpa en una carpeta llamada `tulpa`. .RAV IDE busca `../tulpa/target/release/tulpa` automáticamente.

⟦CODE 1⟧

### Indicar a .RAV IDE qué cadena de herramientas usar

.RAV IDE busca, por orden: la ruta configurada en **Settings ▸ Tulpa Toolchain**, la variable de entorno `TULPA_BIN`, y después `tulpa` en tu `PATH` y las compilaciones incluidas o en carpetas hermanas. Ejecuta `python -m tulpa_bridge doctor` para ver cuál eligió.

## Comprobar la instalación

⟦CODE 2⟧
