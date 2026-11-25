# Configurer l’éditeur pour `tulpa lsp`

Compilez ou installez `tulpa` pour qu’il soit dans votre `PATH`, puis faites pointer le client LSP de votre éditeur vers `tulpa lsp` pour les fichiers en `.rav` ou `.tlp`.

## Neovim (LSP intégré, 0.10+)

⟦CODE 0⟧

## VS Code

Installez l’extension Tulpa. Elle fournit la coloration syntaxique, le serveur de langage et les commandes Run/Test/Verify/Build.

⟦CODE 1⟧

Si `tulpa` n’est pas dans votre `PATH`, définissez `"tulpa.serverPath"`.

## Helix (`languages.toml`)

⟦CODE 2⟧
