# Compilar el instalador

El instalador para Windows reúne el IDE, MuJoCo, la cadena de herramientas de Tulpa (`tulpa.exe` + `std/`) y la extensión de VS Code en un único `RAVIDE-Setup-<version>-x64.exe`.

## Compilar en local

En Windows, con Rust, Python, Node.js e [Inno Setup 6](https://jrsoftware.org/isinfo.php) instalados, y el repositorio de Tulpa clonado junto a .RAV IDE:

⟦CODE 0⟧

El script:

1. compila Tulpa y la extensión de VS Code
2. prepara la cadena de herramientas (`installer/stage_toolchain.py`)
3. genera los recursos de marca (`tools/make_brand_assets.py`)
4. crea el paquete de PyInstaller (`installer/ravide.spec`) y le hace una prueba rápida
5. compila `installer/windows/ravide.iss` con Inno Setup

## Compilar en CI

El flujo `windows-installer` hace lo mismo en cada etiqueta `v*` y adjunta el instalador a la versión de GitHub. Si el repositorio de Tulpa es privado, añade un secreto `TULPA_REPO_TOKEN` con acceso de lectura para que el flujo pueda descargarlo.

## Qué hace el instalador

- Se instala por usuario sin permisos de administrador, o para todos los usuarios.
- Opcionalmente añade `tulpa` al `PATH`.
- Opcionalmente asocia los archivos `.rav` y `.tlp` con .RAV IDE.
- Copia los proyectos editables (incluido Morty) en `Documents\RAV IDE`.
