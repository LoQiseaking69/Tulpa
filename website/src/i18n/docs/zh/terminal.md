# Tulpa 终端

底部面板中的 **Tulpa Terminal** 标签页是一个实时的 `tulpa` REPL，在项目文件夹中启动，停靠在控制台旁边。

## 输入模式

| 你输入 | 会发生什么 |
|---|---|
| 任意 Tulpa 代码 | 在 REPL 中求值。多行输入会以 `...` 提示符继续。 |
| `$ <args>` | 运行一条 `tulpa` 命令，例如 `$ check main.rav`、`$ verify lib/pinn.rav`、`$ graph main.rav`。 |
| `! <cmd>` | 运行一条 shell 命令（Linux/macOS 上为 `$SHELL -c`，Windows 上为 `cmd /c`）。 |
| `:clear` / `clear` / `cls` | 清空视图。 |
| `:restart` / `:reset` | 重启 REPL。 |

`$` 或 `!` 任务运行期间，你输入的任何内容都会发送到它的标准输入。每个任务结束时会显示一行 `── exit N`，为 0 时显示绿色，否则显示红色。

## 从编辑器发送

在编辑器中按 **Ctrl+Enter** 可把当前选中内容发送到 REPL。这是无需运行整个程序就能试探结构体或检查单位换算的快捷方式。

⟦CODE 0⟧

REPL 也理解它自己的命令：`:log`、`:reset` 和 `:quit`。
