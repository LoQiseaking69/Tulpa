# Construire l’installateur

L’installateur Windows réunit l’IDE, MuJoCo, la chaîne d’outils Tulpa (`tulpa.exe` + `std/`) et l’extension VS Code dans un seul `RAVIDE-Setup-<version>-x64.exe`.

## Construire en local

Sous Windows, avec Rust, Python, Node.js et [Inno Setup 6](https://jrsoftware.org/isinfo.php) installés, et le dépôt Tulpa cloné à côté de .RAV IDE :

⟦CODE 0⟧

Le script :

1. compile Tulpa et l’extension VS Code
2. prépare la chaîne d’outils (`installer/stage_toolchain.py`)
3. génère les ressources de marque (`tools/make_brand_assets.py`)
4. construit le paquet PyInstaller (`installer/ravide.spec`) et le teste rapidement
5. compile `installer/windows/ravide.iss` avec Inno Setup

## Construire en CI

Le workflow `windows-installer` fait la même chose à chaque tag `v*` et joint l’installateur à la version GitHub. Si le dépôt Tulpa est privé, ajoutez un secret `TULPA_REPO_TOKEN` avec un accès en lecture pour que le workflow puisse le récupérer.

## Ce que fait l’installateur

- Il s’installe par utilisateur sans droits d’administrateur, ou pour tous les utilisateurs.
- Il peut ajouter `tulpa` au `PATH`.
- Il peut associer les fichiers `.rav` et `.tlp` à .RAV IDE.
- Il copie les projets modifiables (dont Morty) dans `Documents\RAV IDE`.
