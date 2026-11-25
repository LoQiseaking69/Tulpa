# 为 `tulpa lsp` 配置编辑器

构建或安装 `tulpa`，使其位于 `PATH` 中，然后让编辑器的 LSP 客户端对以 `.rav` 或 `.tlp` 结尾的文件使用 `tulpa lsp`。

## Neovim（内置 LSP，0.10+）

⟦CODE 0⟧

## VS Code

安装 Tulpa 扩展。它提供语法高亮、语言服务器以及 Run/Test/Verify/Build 命令。

⟦CODE 1⟧

如果 `tulpa` 不在 `PATH` 中，请设置 `"tulpa.serverPath"`。

## Helix（`languages.toml`）

⟦CODE 2⟧
