# Compilar Tulpa Field y publicar versiones

Tulpa Field está en [`android/`](https://github.com/LoQiseaking69/Tulpa/tree/main/android) dentro del repositorio de Tulpa.

⟦CODE 0⟧

La compilación de Gradle copia en el APK los directorios `examples/`, `docs/` y `stdlib/` del repositorio, además de los modelos MuJoCo incluidos, así que la app siempre incluye lo mismo que la cadena de herramientas.

## Qué hace CI

`.github/workflows/android.yml`, en cada pull request y push a `main` que afecte a la app o al lenguaje:

1. compila MuJoCo para el host y para `arm64-v8a`, `armeabi-v7a` y `x86_64` con el NDK (con caché);
2. ejecuta las pruebas del puente en el host: `phone::`, física y cosimulación (el carro con péndulo debe equilibrarse y Morty debe funcionar), y cada ejemplo incluido;
3. compila de forma cruzada `libtulpa_android.so` con `cargo ndk` y empaqueta `libmujoco.so` a su lado;
4. ensambla el APK de release y verifica su firma;
5. arranca un emulador de Android 14, abre la app, ejecuta un fragmento de la guía, un ejemplo, el REPL y los dos ejemplos de cosimulación, y toma capturas;
6. en un trabajo paralelo de macOS, compila MuJoCo y el puente de Rust (`ios/native`) como bibliotecas estáticas para dispositivos iOS y el simulador, genera el proyecto de Xcode con XcodeGen, ejecuta la batería rápida de XCUITest en un simulador de iPhone (guía, biblioteca, editor, REPL, sensores, cosimulación del carro con péndulo) y después archiva una compilación Release y empaqueta un `TulpaField-<version>.ipa` con firma ad hoc y una fuente para AltStore/SideStore;
7. publica `field-v<version>` con el APK y el IPA cuando cambia `android/VERSION` en `main` (las versiones hasta la 1.3.0 eran solo para Android, como `android-v<version>`).

Los pasos de iOS son scripts en `ios/ci/` y funcionan igual en cualquier Mac; consulta [ios/README.md](https://github.com/LoQiseaking69/Tulpa/blob/main/ios/README.md).

## Compilar en local

Necesitas el SDK y el NDK de Android, Rust con los destinos de Android, `cargo-ndk`, CMake, Ninja y Gradle 8.11.

⟦CODE 1⟧

## Firma

Las versiones se firman con la clave de publicación de HermiTech a partir de cuatro secretos (o variables) del repositorio: `KEYSTORE_BASE64`, `KEYSTORE_PASSWORD`, `KEY_ALIAS` y `KEY_PASSWORD`. Si falta `KEY_ALIAS`, el alias se lee del almacén de claves. Sin almacén de claves, el APK se firma en modo depuración, se guarda como artefacto del flujo y nunca se publica.
