# Compiler Tulpa Field et publier les versions

Tulpa Field se trouve dans [`android/`](https://github.com/LoQiseaking69/Tulpa/tree/main/android) au sein du dépôt Tulpa.

⟦CODE 0⟧

Le build Gradle copie dans l’APK les dossiers `examples/`, `docs/` et `stdlib/` du dépôt, plus les modèles MuJoCo inclus : l’app embarque donc toujours ce que livre la chaîne d’outils.

## Ce que fait la CI

`.github/workflows/android.yml`, à chaque pull request et push sur `main` qui touche l’app ou le langage :

1. compile MuJoCo pour l’hôte et pour `arm64-v8a`, `armeabi-v7a` et `x86_64` avec le NDK (en cache) ;
2. lance les tests hôte du pont : `phone::`, physique et co-simulation (le chariot-pendule doit s’équilibrer et Morty doit tourner), ainsi que chaque exemple inclus ;
3. compile en croisé `libtulpa_android.so` avec `cargo ndk` et empaquette `libmujoco.so` à côté ;
4. assemble l’APK de release et vérifie sa signature ;
5. démarre un émulateur Android 14, lance l’app, exécute un extrait du guide, un exemple, le REPL et les deux exemples de co-simulation, puis prend des captures d’écran ;
6. dans un job macOS parallèle, compile MuJoCo et le pont Rust (`ios/native`) en bibliothèques statiques pour les appareils iOS et le simulateur, génère le projet Xcode avec XcodeGen, lance la suite rapide XCUITest sur un simulateur d’iPhone (guide, bibliothèque, éditeur, REPL, capteurs, co-simulation du chariot-pendule), puis archive un build Release et empaquette un `TulpaField-<version>.ipa` signé ad hoc ainsi qu’une source AltStore/SideStore ;
7. publie `field-v<version>` avec l’APK et l’IPA quand `android/VERSION` change sur `main` (jusqu’à la 1.3.0, les versions étaient Android uniquement, sous `android-v<version>`).

Les étapes iOS sont des scripts dans `ios/ci/` qui tournent de la même façon sur n’importe quel Mac ; voir [ios/README.md](https://github.com/LoQiseaking69/Tulpa/blob/main/ios/README.md).

## Compiler en local

Il vous faut le SDK et le NDK Android, Rust avec les cibles Android, `cargo-ndk`, CMake, Ninja et Gradle 8.11.

⟦CODE 1⟧

## Signature

Les versions sont signées avec la clé de publication HermiTech, issue de quatre secrets (ou variables) du dépôt : `KEYSTORE_BASE64`, `KEYSTORE_PASSWORD`, `KEY_ALIAS` et `KEY_PASSWORD`. L’alias est lu dans le keystore si `KEY_ALIAS` manque. Sans keystore, l’APK est signé en mode debug, conservé comme artefact du workflow et jamais publié.
