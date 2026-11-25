# Configurar el editor para `tulpa lsp`

Compila o instala `tulpa` para que esté en tu `PATH` y luego apunta el cliente LSP de tu editor a `tulpa lsp` para los archivos que terminan en `.rav` o `.tlp`.

## Neovim (LSP integrado, 0.10+)

⟦CODE 0⟧

## VS Code

Instala la extensión de Tulpa. Ofrece resaltado de sintaxis, el servidor de lenguaje y los comandos Run/Test/Verify/Build.

⟦CODE 1⟧

Si `tulpa` no está en tu `PATH`, define `"tulpa.serverPath"`.

## Helix (`languages.toml`)

⟦CODE 2⟧
