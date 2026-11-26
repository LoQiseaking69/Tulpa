# Paquetes y el registro comunitario

`tulpa pkg` gestiona las dependencias de un proyecto. `tulpa registry` ejecuta el registro comunitario en el que publican desarrolladores externos. Un paquete se publica una vez y el mismo archivo se instala en cualquier sitio donde funcione `tulpa`: escritorio, CI, proyectos de .RAV IDE y Tulpa Field.

⟦CODE 0⟧

## Manifiesto: `tulpa.json`

⟦CODE 1⟧

| Campo | Valores |
|---|---|
| `name` | Letras minúsculas, dígitos, `-` y `_`, empezando por una letra. Se importa con `import "servo-tools"`, que lo vincula como `servo_tools`. |
| `kind` | `library`, `robotics`, `sim-backend`, `language-extension`, `ide-plugin`, `std-extension`, `runtime-integration` o `tool` |
| `capabilities` | API privilegiadas que usa el paquete: `proc`, `net`, `fs`, `sim`, `hw`, `native`. El registro las comprueba (consulta [Seguridad](#security)). |
| `tulpa` | Las versiones de Tulpa que admite el paquete. Se comprueba al instalar. |
| `platforms` | `desktop`, `android`, `ios`, `firmware` |
| `channel` | `stable` (por defecto), `beta` o `dev`. Es el tipo de versión más nuevo que aceptará el proyecto. |

Las **versiones** siguen semver 2.0. La etiqueta de prelanzamiento de una versión fija su canal: `-alpha`, `-dev` y `-nightly` son dev; cualquier otro prelanzamiento, como `-beta` o `-rc`, es beta.

Los **requisitos** pueden tener estas formas: `^1.2` (compatible; un `1.2` sin más significa lo mismo), `~1.2.3` (solo actualizaciones de parche), `>=1.0, <2.0`, `=1.2.3`, `1.x`, `*` y `a || b`.

## Comandos

| Comando | |
|---|---|
| `init`, `add <name>[@req]`, `remove <name>` | Edita las dependencias (`add` fija `^más reciente`) |
| `install [--locked] [--offline] [--deny proc,net]` | Instala exactamente lo que dice `tulpa.lock`. Sin archivo de bloqueo, resuelve primero. `--locked` falla si el archivo de bloqueo está desactualizado. |
| `update [name] [--channel beta]` | Vuelve a resolver hacia las versiones permitidas más recientes. El archivo de bloqueo anterior se guarda como `tulpa.lock.prev`. |
| `rollback` | Restaura el archivo de bloqueo anterior y reinstala desde la caché |
| `list`, `tree` | Qué hay instalado |
| `verify` | Comprueba los archivos instalados contra los hashes registrados al instalar |
| `audit` | Avisos, capacidades y hallazgos del análisis para cada paquete instalado |
| `search <q> [--kind K]`, `info <name>`, `docs <name> [version]` | Descubrimiento. `--json` da una salida legible por máquina para los IDE. |
| `scan [dir]` | Ejecuta en local el análisis de seguridad del registro |
| `publish [--dry-run]` | Firma y sube el paquete actual |
| `yank <name> <v> [--undo]`, `owner add\|remove <name> <key>` | Mantenimiento |
| `review <name> <1-5> [text]`, `issue <name> <title> <body> [--kind ...]`, `comment <name> <id> <text>`, `profile --display_name=…` | Comunidad |
| `key` | Tu clave de publicador. Se crea en el primer uso (`~/.tulpa/publisher.key`, modo 0600, o `$TULPA_PUBLISHER_KEY`). |
| `cache dir\|clean` | La caché de archivos direccionada por contenido (`~/.tulpa/cache`, o `$TULPA_CACHE`) |

**Selección del registro.** Se usa el primero que esté definido de estos: `--registry`, el `registry` del manifiesto, `$TULPA_REGISTRY` y, por último, el registro público en `https://tulpa-website.vercel.app/registry`. Una URL de registro es `https://…`, `http://…` (desarrollo local) o `file:///path`.

## Cómo funcionan las instalaciones

1. **Resolver.** Una búsqueda con vuelta atrás elige la versión más reciente de cada paquete que cumple todos los requisitos. En esta fase se excluyen las versiones de un canal más nuevo que el del proyecto, las que necesitan otra versión de Tulpa y las retiradas. Mientras sigan encajando, se conservan las versiones que ya están en `tulpa.lock`, así que añadir una dependencia no actualiza el resto. Un conflicto se informa con todos los requisitos implicados (`left 1.0.0 needs motor ^1.0`, `right 1.0.0 needs motor ^2.0`).
2. **Bloquear.** `tulpa.lock` registra la versión exacta, el registro, el SHA-256, la clave del publicador, la firma de la versión y las capacidades de cada paquete. Haz commit de él: `tulpa pkg install --locked` en otra máquina reproduce el mismo árbol, byte a byte.
3. **Descargar y verificar.**
   - Los archivos van a la caché, indexados por su SHA-256.
   - Se rechaza un archivo cuyo hash difiere del archivo de bloqueo.
   - También uno cuya firma de publicador no se verifica.
   - Y uno que al descomprimirse tiene otro nombre u otra versión, o contiene rutas inseguras (rutas absolutas, `..`, enlaces simbólicos).
4. **Instalar.**
   - Los paquetes se extraen en `tulpa_modules/<name>/`, escribiéndose primero en un directorio temporal que luego se renombra a su sitio.
   - Cada instalación registra un hash de cada archivo, que es lo que comprueba `tulpa pkg verify`.
   - Se eliminan los paquetes que ya no están en el archivo de bloqueo.
5. **Importar.** `import "name"` busca en `tulpa_modules/` del directorio más cercano que tenga un `tulpa.json`, después de la biblioteca estándar.

Las versiones retiradas se siguen pudiendo instalar desde un archivo de bloqueo existente (para que las compilaciones sigan funcionando), pero las resoluciones nuevas las omiten.

## Seguridad

- **Identidad del publicador.**
  - Cada versión se firma con Ed25519 sobre `tulpa-pkg/1 <name> <version> <sha256>`.
  - La primera clave que publica un nombre es su propietaria. Los propietarios pueden añadir o quitar copropietarios.
  - El registro solo acepta una versión de un propietario, y las versiones son inmutables.
  - Los administradores del registro pueden marcar a un publicador como verificado (`verify-publisher`).
- **Peticiones firmadas.**
  - Cada escritura (publicación, retirada, propietarios, reseñas, incidencias, perfiles, avisos) es un objeto JSON firmado por la clave del remitente. No hay cuentas ni contraseñas.
  - Se rechazan las peticiones de hace más de 5 minutos, las repetidas y las alteradas.
- **Análisis de seguridad.** El registro lo ejecuta en cada publicación, y `tulpa pkg scan` lo ejecuta en local.
  - Toda API privilegiada que usen las fuentes debe declararse en `capabilities`. Un uso no declarado es un error y la subida se rechaza.
  - Se informa como advertencia de: comandos de shell, código generado, grandes bloques codificados y binarios nativos (que además necesitan la capacidad `native`).
- **Consentimiento de capacidades.** Las instalaciones listan las capacidades de cada paquete, y `--deny proc,net` rechaza los paquetes que las necesitan.
- **Avisos.**
  - Los administradores del registro publican avisos (`tulpa pkg advisory <name> <affected> <severity> <summary> [--malicious]`). `install` y `audit` los comprueban.
  - Un paquete marcado como malicioso no se instala en absoluto.
  - Cualquiera puede denunciar un paquete con `tulpa pkg issue <name> ... --kind security` o `--kind malicious`.
- **Transporte.** Los registros `https://` usan TLS 1.3 (rustls). Incluso por HTTP sin cifrar o con una réplica comprometida, la integridad la garantizan los hashes del archivo de bloqueo y las firmas de los publicadores.

El análisis lee el texto fuente, y en Tulpa toda operación privilegiada es un módulo con nombre, así que el análisis las ve todas. Es un control y una declaración, no un entorno aislado. Ejecuta el código en el que no confíes bajo tu propia política de procesos (`TULPA_PROC=deny`) y tus políticas de red.

## Ejecutar un registro

⟦CODE 2⟧

Además de la estructura estática, el servidor responde a estas peticiones:

| Petición | Devuelve o hace |
|---|---|
| `GET /api/search?q=&kind=&category=&tag=` | Resultados de búsqueda |
| `GET /api/package/<name>` | Metadatos, versiones, perfiles de los propietarios, valoración, reseñas, incidencias, avisos |
| `GET /api/docs/<name>/<version>` | README, registro de cambios, guía de contribución, ejemplos y una referencia de la API generada a partir de los comentarios `#` sobre las declaraciones `fn`, `struct` y `const` de nivel superior |
| `POST /api/publish`, `/api/yank`, `/api/owners`, `/api/review`, `/api/issue`, `/api/comment`, `/api/profile`, `/api/advisory`, `/api/verify-publisher` | Las escrituras firmadas descritas en [Seguridad](#security) |

Se niega a escuchar más allá de loopback sin TLS.

**Alojamiento estático.** Un directorio de registro también funciona como sitio estático, que es como funciona el registro público: la carpeta `registry/` del repositorio se publica con el sitio web. Los registros estáticos sirven instalaciones, búsqueda (`search.json`) y avisos. Publicar en uno significa ejecutar `tulpa pkg publish --registry file://…` y hacer commit del resultado.

## Distribución en todo el ecosistema

- **El mismo archivo en todas partes.** Los archivos `.tpkg` contienen fuentes de Tulpa más metadatos, y son canónicos: las mismas fuentes dan siempre los mismos bytes y el mismo hash. Por eso el mismo archivo se instala en cualquier sistema operativo de escritorio, en CI, en proyectos de .RAV IDE y en Tulpa Field.
- **Integración con los IDE.** Los IDE llaman a `tulpa pkg search|info|install|list --json`.
- **Firmware.** Los paquetes que declaran `firmware` en `platforms` se incluyen en el firmware con `tulpa bundle` / `tulpa deploy` como cualquier otra importación.
- **Código nativo.** Los paquetes que necesitan código nativo declaran `native` y se marcan al publicarse. Consulta las compilaciones por plataforma más abajo.

### Compilaciones nativas por plataforma

Un paquete lleva sus compilaciones nativas en `native/<os>-<arch>/`, una carpeta por destino (os `linux`, `macos`, `windows`, `android`, `ios`; arch `x86_64`, `aarch64`, `armv7`, `x86`, `riscv64`):

⟦CODE 3⟧

- **Una sola versión firmada.** Todos los destinos van en el mismo archivo, así que la firma del publicador y el hash del archivo de bloqueo cubren todas las compilaciones. El índice lista los `targets` de la versión.
- **La instalación conserva uno.** `tulpa pkg install` extrae solo `native/<esta máquina>/` (marcado como ejecutable). `--platform <os>-<arch>` o `TULPA_PKG_PLATFORM` instala para otra máquina, como una Raspberry Pi o un dispositivo Android. Se rechaza un paquete con compilaciones nativas pero sin ninguna para la plataforma, y el error lista los destinos que tiene.
- **Encontrar la compilación.** `proc::native(package, program)` devuelve la ruta de la compilación instalada para esta máquina (con `.exe` añadido en Windows). `proc::platform().target` es el `<os>-<arch>` de esta máquina.
- **Comprobaciones.** Las compilaciones nativas necesitan la capacidad `native`, que `--deny native` rechaza al instalar. Los nombres de carpeta deben ser destinos válidos.
- **Compilarlas.** Compila cada destino en su propio ejecutor (una matriz de CI sobre Linux, macOS y Windows, o compiladores cruzados), reúne las salidas en `native/<target>/` y ejecuta `tulpa pkg publish` una sola vez.
