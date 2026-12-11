# 路线图

## 已发布

### Tulpa

| 版本 | 亮点 |
|---|---|
| **Tulpa 3.7** | 面向外部开发者的包注册表：作者标识与作者页面、带预览和确认的发布检查、`tulpa pkg outdated`、`pin` 和 `resolve`、离线缓存、代理支持，并默认使用托管注册表。包含 SephOS 所需的功能：`x86_64-kernel` 目标、`os::`、`crypto::` 和进程 I/O。 |
| **Tulpa 3.6** | 机器人生态：原生 MuJoCo 和带类型的 `std/mujoco` API（原生或联合仿真，协议 2）；理解机器人领域的 LSP；`proc::` / `std/proc`，支持通过 Link 远程执行；主机和固件节点上的 Tulpa Link 端到端加密，以及联合仿真的 TLS 1.3；包管理与社区注册表，支持签名发布和按平台的原生构建；在 MuJoCo、MJX 和 MuJoCo Warp 上的强化学习（PPO、SAC、TD3、DQN），提供 JAX/PyTorch 后端、实验管理和 ONNX 导出。 |
| **Tulpa 3.5** | 在微控制器上运行整个语言：固件版 Tulpa VM，`tulpa build --target <board>` 会为静态子集之外的程序自动使用它；固件中基于 UDP 和 UART 的 Tulpa Link 节点，以及 `tulpa link bridge`；固件中的 `pack::` 和 `json::`。依据 Business Source License 1.1 授权。 |
| **Tulpa 3.4** | 自主（`std/plan`：行为树、GOAP、HTN、任务）；Tulpa Link 中间件（`std/link`）；静态证明（`tulpa prove`）；确定性物理和仿真芯片（`std/world`、`std/emu`）；穷举探索（`std/verify`）；原生 `match`；独立包和 `tulpa deploy`。 |
| **Tulpa 3.3** | 接口和驱动 SDK（`std/driver`，MPU-6050 / PCA9685 / MCP3008 驱动）；结构体、设备、状态机、`always` 监视器和 `every!` 循环的原生编译；独立可执行文件；面向 RP2040、ESP32、ESP32-S2/S3/C3/C6 以及通用 Cortex-M / RISC-V 的嵌入式目标，以及 `tulpa new` 固件项目。 |
| **Tulpa 3.2** | `nn`、`pack`、`json`、`tlm` 和 `cosim` 模块；`std/` 库（rtl、eda、rl、lipm、topics、frame）；原生对象的运算符重载；库搜索路径。 |
| **Tulpa 3.1** | 带单位类型的原生代码、CAN 和低功耗蓝牙、带时间戳的回放、VS Code 扩展和发布打包。 |
| **Tulpa 3.0** | 字节码 VM、LLVM 代码生成、gpiochip 后端、时序规则（`when … for`、`after … within … ensure`）、虚拟时钟和 LSP。 |
| **Tulpa 2.0** | 计量单位、运行时检查的类型、关键字参数、`\|>`、带不变式的结构体、状态机、信号和 `when` 规则、`always` 监视器、模块、契约模糊测试（`tulpa verify`）、录制/回放、PWM 和 Servo。 |

### .RAV IDE

| 版本 | 亮点 |
|---|---|
| **.RAV IDE 2.7** | Tulpa 3.7：Packages 视图（浏览、安装、更新、固定和发布注册表中的包）和注册表设置。2.7.1 启动时适配屏幕：在笔记本和虚拟机窗口中最大化，编辑器保持为主区域。预装于 SephOS。 |
| **.RAV IDE 2.6** | VS Code 风格的活动栏和侧边栏，以及 Tulpa AI 聊天栏，API 密钥保存在系统凭据存储中。 |
| **.RAV IDE 2.5** | Tulpa 3.6：Robotics 面板和菜单（模型验证、控制、物理、录制/回放、RL 实验）、联合仿真协议 2，以及供远程程序使用的、基于 TLS 1.3 的无界面联合仿真服务器。 |
| **.RAV IDE 2.4** | 由 HermiSim 更名为 .RAV IDE，启用新标识和新截图。现有安装、`hermisim.json` 项目和 `Documents\HermiSim` 文件夹继续可用，安装程序会就地升级。仓库现为 [dotRAV_IDE](https://github.com/LoQiseaking69/dotRAV_IDE)。 |
| **.RAV IDE 2.3** | Tulpa 3.5：固件构建会报告所用的层级（静态原生代码或 Tulpa VM）、为串口上的开发板提供 Link Bridge 操作，以及 Firmware VM lab 项目。 |
| **.RAV IDE 2.2** | Proofs 面板、Deploy Project to Board、Bundle、Tulpa Link Network 面板，以及内置的 Autonomy lab 项目。 |
| **.RAV IDE 2.1** | Tulpa 3.3 工作流：Run Natively、Build Firmware for Board…、New Firmware Project…、`native`/`firmware` 运行类型、驱动 SDK 高亮和文档。 |
| **.RAV IDE 2.0** | Tulpa IDE：LSP 编辑器、同步 MuJoCo 联合仿真、遥测、波形 / 状态机 / BOM 查看器、Tulpa 终端、无界面 CLI、Windows 安装程序和 Morty 项目。 |

### Tulpa Field

| 版本 | 亮点 |
|---|---|
| **Tulpa Field 1.6** | 带原生 MuJoCo 的 Tulpa 3.6 运行时：机器人工作区（模型验证、控制、物理、快照、录制、RL 实验）、设备上的联合仿真协议 2，以及用于加密 Link 的、由 Keystore 支持的 Tulpa Link 身份。 |
| **Tulpa Field 1.5** | 除 Android 外，Tulpa Field 也登陆 iPhone 和 iPad（SwiftUI 应用，以 IPA 和 AltStore 源发布），基于 Tulpa 3.5 运行时，并附带在微控制器上运行整个语言的指南和示例。 |
| **Tulpa Field 1.3** | Android 上的 Tulpa 3.4 运行时：规划、Tulpa Link、物理和芯片仿真，以及新的示例和指南。 |
| **Tulpa Field 1.2** | Android 上带驱动 SDK 的 Tulpa 3.3 运行时，以及 *Your phone as an Imu*：在手机传感器上实现 `std/driver` 的 `Imu` 接口。 |

### TulpaTutor

| 版本 | 亮点 |
|---|---|
| **TulpaTutor 1.1** | 带展翅 Tutor 标志的启动动画，以及衔接它的黑色原生启动画面。 |
| **TulpaTutor 1.0** | 基于编译为 WebAssembly 的 Tulpa 3.5 的互动课程：10 个模块 60 节课、306 个可运行片段、60 道自动检查的练习、122 道测验题、14 个挑战和精通认证。支持网页、Android 和 iOS。 |

### Tulpa AI

| 版本 | 亮点 |
|---|---|
| **Tulpa AI 0.2（预览）** | 面向 Tulpa 开发者的 Android 和 iOS 智能体助手：流式聊天、用真实工具链检查并修复自身代码的智能体，以及一个基于经编译器验证的 Tulpa 数据专门训练、只有在考试中胜过前代才会上线的模型。 |

## 计划中

- 在 CAN 层之上实现 CAN-FD 和 ISO-TP（UDS 诊断）。
- BLE 外设（GATT 服务器）模式，让树莓派可以充当传感器。
- 在一个固件镜像中同时包含静态代码和 VM 代码（原生控制回路调用 VM 程序）。
- 更多参考驱动（BMP280、VL53L0X、INA219）以及 STM32 板级支持包。
- 将 VS Code 扩展发布到 Marketplace 和 Open VSX。

## 当前范围

清楚说明边界是设计的一部分：

- 静态原生编译涵盖结构体、设备、状态机、监视器、`match` 和定时循环。字典、闭包、`try`、任务和信号在解释器上、在包中，以及在微控制器上的固件版 Tulpa VM 上运行，速度与解释器相当。一个固件镜像要么是静态原生代码，要么是 VM 程序，不能混合。
- `nn::`、`cosim::`、现场总线模块、文件访问和契约模糊测试仅在桌面和 Linux 目标上运行。
- `tulpa prove` 作用于单个函数，处理线性算术，并把浮点数视为实数。
- 契约模糊测试探索的是测试用例，不是正确性的数学证明。
- 运行时安全包络在规定的检查点检测违规，它们不是独立的硬件安全联锁。
- 录制/回放验证的是录制下来的软件交互和时序，并不能确立仿真与物理世界之间的等价性。

需要功能安全认证的应用，仍然需要合适的独立安全架构、硬件保护和认证流程。
