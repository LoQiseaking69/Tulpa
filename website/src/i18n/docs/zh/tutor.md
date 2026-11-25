# TulpaTutor

TulpaTutor 是 Tulpa 的互动课程。它运行**编译为 WebAssembly 的 Tulpa 3.5**，使用与桌面工具链相同的解释器、字节码虚拟机、单位、契约、状态机、信号、仿真硬件总线和 `std/` 库。没有服务器：你的代码在你自己的设备上运行。

它以[网页应用](https://loqiseaking69.github.io/TulpaTutor/)、Android APK 和 iOS IPA 的形式提供。参见[下载页](../download.html#tutor)。

![TulpaTutor 首页](../assets/img/tutor/home.webp)

## 课程

十个模块、60 节课，带你从 `print` 走到自主机器人：

| 模块 | 课程 |
|---|---|
| 入门 | 欢迎、值、变量、初识单位、阅读错误、工作流程 |
| 语法与基础 | 数字、字符串、布尔值、位运算、表达式、格式化 |
| 数据类型与结构 | 列表、字典、范围、深入单位、注解、字节 |
| 函数与模块 | 函数、关键字参数与管道、闭包、契约、递归、模块 |
| 控制流与逻辑 | 分支、`while` 和 `for` 循环、`match`、错误、状态机 |
| 高级特性 | 宏、信号、`when` 规则、`always` 监视器、验证、高级状态机 |
| 面向对象 | 结构体、方法、不变式、运算符、接口、组合 |
| 并发与异步 | 任务、流水线、时间、`every!`、时序规则、Tulpa Link |
| 硬件与嵌入式 | GPIO、I2C、SPI 和 UART、PWM 与舵机、PID、驱动 |
| 机器人与仿真 | 运动学、滤波、行为树、规划、物理世界、毕业项目漫游车 |

课程包含 306 个可运行、可编辑的片段、60 道练习和 122 道测验题。练习通过运行你的程序来检查：它必须产生预期输出并通过隐藏检查。

> [!NOTE]
> 课程在 CI 中经过验证。每次发布前，每个片段和每道练习的答案都会在运行时上运行，并且会检查每道练习的初始代码，确保它不会直接通过。

## 课程之外

- **练习**：间隔重复复习、来自已完成课程的代码练习，以及限时闪电轮。
- **挑战**：14 道独立题目，从易到难，带隐藏测试。
- **探索**：带实时诊断和补全的编辑器、REPL、状态机图、契约模糊测试、`define_test!` 运行器、示例程序和可搜索的语言参考。
- **精通认证**：从 32 道题库中抽取 20 道题，外加 3 个由运行时检查的毕业程序，并颁发可保存为图片的证书。
- **进度**：经验值和等级、连续学习天数、技能分析和 14 项成就。

## 安装

| 平台 | 方式 |
|---|---|
| 网页 | 打开[网页应用](https://loqiseaking69.github.io/TulpaTutor/)。加载后可离线使用。 |
| Android | 安装 `TulpaTutor-<version>.apk`（Android 8.0+）。 |
| iPhone 和 iPad | 用 AltStore、SideStore 或 Sideloadly 侧载 `TulpaTutor-<version>.ipa`（iOS 15+）。 |
| 自托管 | 将 `TulpaTutor-web-<version>.zip` 解压到任意静态文件服务器。 |

源码、构建说明和课程格式见 [TulpaTutor 仓库](https://github.com/LoQiseaking69/TulpaTutor)。
