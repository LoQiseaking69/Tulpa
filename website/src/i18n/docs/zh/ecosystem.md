# 各部分如何协同

Tulpa 生态中的每款产品运行的都是同一门语言。Tulpa 只有一份实现，位于 Tulpa 仓库中，各产品都嵌入它，而不是重新实现：

| 产品 | 如何运行 Tulpa |
|---|---|
| **Tulpa**（CLI） | 由 Tulpa 仓库构建的原生二进制文件，包含解释器、字节码虚拟机和 LLVM 后端 |
| **.RAV IDE** | 打包 `tulpa` 二进制文件，通过 `tulpa lsp`、REPL 和联合仿真桥与之通信 |
| **Tulpa Field** | 将 Tulpa 运行时链接进 Android 和 iOS 应用，因此可离线使用 |
| **TulpaTutor** | 将 Tulpa 运行时编译为 WebAssembly，因此课程无需服务器即可在浏览器和应用中运行 |
| **Tulpa AI** | 在沙箱中运行 `tulpa check`、`run`、`test` 和 `prove`，以验证模型编写的代码 |

所以在一处能运行的程序，在其他地方也能运行；本文档、TulpaTutor 课程和 Tulpa Field 指南中的示例都会在 CI 中对照真实工具链进行检查。

## 我该用哪一个？

| 你想要 | 使用 |
|---|---|
| 从零开始学习这门语言 | [TulpaTutor](tutor.md)：课程、练习和演练场，无需安装 |
| 在电脑上编写和测试机器人软件 | [.RAV IDE](hermisim.md)，或 [CLI](cli.md) 加[编辑器扩展](editors.md) |
| 对着物理仿真来模拟机器人 | 桌面上用 [.RAV IDE 联合仿真](cosimulation.md)，手机上用 [Tulpa Field](android-sim.md) |
| 为手机传感器编程 | [Tulpa Field 和 `phone::` 模块](android-phone.md) |
| 为 Pico 或 ESP32 构建固件 | CLI 的[嵌入式目标](embedded.md)，或 .RAV IDE 中的 **Build Firmware for Board…** |
| 获得编写或修复 Tulpa 的帮助 | [Tulpa AI](ai.md) |
| 在 CI 中运行检查 | CLI，加上用于联合仿真的[无界面 .RAV IDE 运行器](headless.md) |

## 工作流程

1. 在 TulpaTutor 中**学习**，网页或手机均可。
2. 在桌面上用 .RAV IDE、在路上用 Tulpa Field 进行**构建**，并借助 Tulpa AI 编写或修复代码。
3. **仿真与验证**：契约与 `tulpa verify`、`tulpa prove`、确定性物理、仿真芯片和 MuJoCo 联合仿真。
4. 用 `tulpa build` 和 `tulpa deploy` **交付**：原生可执行文件、独立包，以及面向 RP2040、ESP32、Cortex-M 和 RISC-V 的固件。

## 版本

各产品的发布保持同步。Tulpa 发布新版本时，.RAV IDE、Tulpa Field 和 TulpaTutor 会迁移到该运行时，本文档也随之更新。[路线图](roadmap.md)列出了每个版本新增的内容，[下载页](../download.html)始终提供最新构建。

## 许可

Tulpa、.RAV IDE、Tulpa Field 和 TulpaTutor 依据 Business Source License 1.1 源码可用。Tulpa AI 处于公开预览阶段：网页聊天免费，智能体和工具需订阅 Pro。参见[许可](licensing.md)。
