# 简介

<img src="../assets/img/tulpa-logo-768.webp" alt="Tulpa" width="220" style="border-radius:16px;margin:0 0 8px">

欢迎阅读 **Tulpa** 的文档。Tulpa 是一门带有 Python 风格、由 Rust 驱动的编程语言，面向机器人、嵌入式系统和物理计算；本文档也涵盖围绕它构建的各款产品。

Tulpa 的核心理念是：与物理世界交互的软件，应当能够表达这个世界的规则。计量单位、工程契约、状态机、响应式规则、时序约束和安全包络都是语言本身的一部分，而不是外部库。

## 生态系统

| 产品 | 是什么 | 运行平台 | 版本 |
|---|---|---|---|
| **Tulpa** | 语言与工具链：解释器、字节码虚拟机、LLVM 编译器、固件虚拟机、LSP | Linux、macOS、树莓派、RP2040、ESP32 | 3.7.0 |
| **.RAV IDE** | 桌面 IDE 与仿真套件：MuJoCo 联合仿真、遥测、证明、部署 | Windows 安装程序；Linux 和 macOS 从源码运行 | 2.7.0 |
| **Tulpa Field** | 手机上的完整运行时：编辑器、传感器、3D 联合仿真、REPL | Android 8.0+、iOS 16+ | 1.6.0 |
| **TulpaTutor** | 基于编译为 WebAssembly 的真实运行时的互动课程 | 网页、Android、iOS | 1.1.0 |
| **Tulpa AI** | 编写、修复和解释 Tulpa，并用编译器检查结果的智能体助手 | 网页、Android、iOS（公开预览） | 0.2.0 |

[各部分如何协同](ecosystem.md)说明了该选用哪款产品，以及它们如何共享同一套工具链。

## 文档的组织方式

| 部分 | 内容 |
|---|---|
| **入门** | 安装工具链和 IDE，编写并运行你的第一个程序，以及各产品如何协同。 |
| **Tulpa 语言** | 完整的语言指南、库、设备集成、驱动 SDK、原生与嵌入式目标（RP2040、ESP32）、自主、Tulpa Link 中间件、仿真与证明、CLI 与编辑器设置，以及可运行示例库。 |
| **.RAV IDE** | IDE 导览、项目文件与运行配置、联合仿真协议、遥测、集成终端、无界面 CI 用法，以及内置的 Morty 人形机器人项目。 |
| **Tulpa Field** | 在 Android 和 iOS 上安装、`phone::` 模块、3D 联合仿真，以及构建应用。 |
| **TulpaTutor** 和 **Tulpa AI** | 各自涵盖的内容及工作原理。 |
| **项目** | 路线图、许可，以及如何为本文档做贡献。 |

> [!TIP]
> 初来乍到？先读[快速入门](quickstart.md)，再浏览[语言指南](language-guide.md)中关于**单位**、**状态机**和**安全包络**的章节。正是它们让 Tulpa 与众不同。如果你更喜欢互动学习，[TulpaTutor](tutor.md) 可以直接在浏览器中运行。

## 源码仓库

- [Tulpa](https://github.com/LoQiseaking69/Tulpa)：语言、工具链、标准库和 VS Code 扩展。
- [dotRAV_IDE](https://github.com/LoQiseaking69/dotRAV_IDE)：IDE、联合仿真器、Windows 安装程序和 Morty 项目。
- [TulpaTutor](https://github.com/LoQiseaking69/TulpaTutor)：面向网页、Android 和 iOS 的互动课程。
- Tulpa Field 位于本仓库的 `android/` 和 `ios/` 目录下。
