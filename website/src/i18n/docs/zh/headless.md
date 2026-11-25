# 无界面 CLI 与 CI

IDE 能运行的一切也都能在没有显示器的情况下运行，.RAV IDE 自己的测试和 CI 就是这样工作的。

## `tulpa_bridge`

在源码检出中，使用 `python -m tulpa_bridge`。安装的 Windows 版本以 `ravide-cli` 名义提供同一工具，`python main.py run|exec|doctor` 与之等价。

| 命令 | 作用 |
|---|---|
| `run <script> --model <m.xml> [--realtime X] [--timeout S] [--quiet] [-- args...]` | 为模型启动联合仿真服务器，设置 `TULPA_COSIM`，并同步运行脚本。`--realtime 0`（默认）以最快速度运行。 |
| `exec <script> [-- args...]` | 在没有仿真器的情况下运行 Tulpa 程序。 |
| `doctor` | 报告工具链、标准库、MuJoCo、联合仿真自检和渲染后端的状态。 |

⟦CODE 0⟧

⟦CODE 1⟧

当工具链或联合仿真自检失败时，`doctor` 以非零状态退出。渲染探测失败只有在使用 `--render` 时才是致命的，因为 CI 运行器通常没有 GPU。

## GitHub Actions 任务示例

⟦CODE 2⟧

## IDE 冒烟测试与截图

⟦CODE 3⟧

`ide_smoke.py` 在屏幕外驱动真实的 IDE 并写出截图。本文档中的图片就是这样生成的。
