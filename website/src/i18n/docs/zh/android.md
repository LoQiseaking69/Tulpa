# Tulpa Field：安装与导览

**Tulpa Field** 是面向 Android 和 iOS 的 Tulpa IDE。它在手机上离线运行完整的 Tulpa 运行时：解释器和字节码虚拟机、单位、契约、状态机、信号与时序规则，以及 `std/` 库。它还提供三样桌面无法给你的东西：把手机自带的传感器当作可编程设备、口袋里带 3D 视图的 MuJoCo 物理仿真，以及为触控设计的编辑器。

## 安装

### Android

1. 在手机上从 [Tulpa Field 页面](../android.html)或[发布列表](https://github.com/LoQiseaking69/Tulpa/releases?q=field)下载 APK。
2. 打开它。Android 会询问一次是否允许从浏览器或文件管理器安装。
3. 安装后打开 **Tulpa Field**。后续版本会覆盖安装。

发布版本由 HermiTech LLC 签名。要校验下载文件，请将证书指纹（`apksigner verify --print-certs TulpaField-*.apk`）与下面的值比对：

⟦CODE 0⟧

**要求：** Android 8.0（API 26）或更新版本，arm64 / armv7 / x86_64，OpenGL ES 3.0。

### iPhone 和 iPad

每个发布版本还附带 `TulpaField-<version>.ipa`。无需 Apple 开发者账号：IPA 采用临时签名，侧载工具会用你的免费 Apple ID 重新签名。

1. 安装 [AltStore](https://altstore.io) 或 [SideStore](https://sidestore.io)，或在电脑上使用 [Sideloadly](https://sideloadly.io)。
2. 在 AltStore/SideStore 中添加源 `https://github.com/LoQiseaking69/Tulpa/releases/download/field-v<version>/altstore-source.json`，或在应用中打开下载的 IPA。在 Sideloadly 中，把 IPA 拖进去并登录。
3. 在 设置 › 通用 › VPN 与设备管理 中信任你的 Apple ID，并在 iOS 询问时开启开发者模式。

Apple 限制免费 Apple ID 最多侧载 3 个应用，签名有效期为 7 天；AltStore 和 SideStore 会在后台刷新签名。在其支持的 iOS 版本上，TrollStore 可永久安装 IPA。**要求：** iOS 16 或更新版本，arm64，Metal。详情及从源码构建：[ios/README.md](https://github.com/LoQiseaking69/Tulpa/blob/main/ios/README.md)。

## 标签页

| 标签页 | 作用 |
|-----|--------------|
| **Home** | 欢迎页：继续上次的文件、快速开始、最近的项目 |
| **Code** | 编辑器 |
| **Run** | 控制台、实时图表和仪表、程序输入、停止 |
| **Sim** | 3D MuJoCo 视图和联合仿真 |
| **REPL** | 交互式 Tulpa 会话 |
| **Learn** | 示例库和应用内指南 |

顶栏中的网格按钮会打开各种工具：**Sensors**、**Machines**、**Verify & tests**、**Bytecode** 和 **Settings**。

## 编辑器

- 语法着色、实时诊断（红色下划线和行槽标记），以及列出所有问题的 ⚠ 计数。
- 键盘上方的补全条：关键字、你自己定义的名称，以及 `module::` 成员（输入 `phone::` 可查看所有传感器）。
- 查看、跳转到定义、大纲、查找/替换、撤销/重做。
- 一行快捷键，包括 `{ } ( ) [ ] => : " . |`、光标键、Tab 和单位键（`[m]`、`[s]`、`[deg]`，长按可打开完整面板）。
- 自动缩进和括号配对。运行或切换界面时文件会自动保存。

## 运行、图表与仪表

程序在自己的大栈线程上运行；**Stop** 能干净地中断循环、`sleep` 和 `every!`。控制台会把错误变成指向出错行的链接。`tlm::plot` 绘制实时图表，`phone::gauge` 在屏幕上显示大号读数，`tlm::event` 在时间线上做标记，`tlm::artifact` 提供生成的文件（CSV、VCD 波形）以供分享。**Virtual time** 在仿真时钟上运行时序逻辑。

## 3D 仿真与联合仿真

MuJoCo 在设备上运行。**Sim** 标签页以 3D 显示已加载的模型（拖动旋转、双指平移、捏合缩放、双击取景），可以自由运行、重置和推动它。调用 `cosim::connect()` 的程序会同步驱动它。详见 [3D 仿真与联合仿真](android-sim.html)。

## 把手机当作设备

`phone::` 模块以经单位检查的物理量读取加速度计、陀螺仪、磁力计、方向、光线、气压计、距离、电池、步数和 GPS，并驱动振动、手电筒、语音、音调、提示和通知。参见 [phone:: 模块](android-phone.html)。

## 状态机、验证与 REPL

- **Machines** 把打开文件中的每个 `machine` 绘制为状态图。点按某个状态可跳转到它；可以把图复制为 Mermaid。
- **Verify & tests** 对每个带 `ensure` 子句或返回类型的函数做模糊测试，把失败收缩为可在 REPL 中重放的最小反例，并运行 `define_test!` 块。
- **REPL** 保持一个会话常驻，支持历史记录、*load file*、中断和重置。

## 学习

**Library** 中有 37 个可运行示例：语言自带的示例（包括驱动 SDK 演示、自主任务、Tulpa Link 机群和仿真漫游车）、16 个为手机编写的示例（其中 *Your phone as an Imu* 在手机传感器上实现了 `std/driver` 的 `Imu` 接口），以及两个联合仿真项目（倒立摆小车和会行走的完整 Morty Mk II 人形机器人），以及一个逐步讲解 `std/walker` 的示例。**Guide** 包含介绍应用各部分的章节以及完整的语言参考；其中每个 Tulpa 代码块都有一个 **Run** 按钮。

## 项目与分享

项目是应用存储中的文件夹。可以从模板或任意示例开始一个项目，打开从其他应用分享过来的 `.rav` 文件（它们会进入 **Inbox**），也可以把单个文件或整个项目分享为 `.zip`。
