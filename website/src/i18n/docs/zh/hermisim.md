# IDE 导览

> [!NOTE]
> .RAV IDE 在 2.3 及之前的版本中名为 **HermiSim**。2.4 版会就地升级 HermiSim 安装，并保留现有项目和设置。

.RAV IDE 是一个工程工作台，可以在同一个窗口中用 Tulpa 编写机器人软件并进行测试：由 Tulpa 程序同步驱动的 MuJoCo 物理仿真、在波形查看器中查看的周期精确 RTL 模型、以代码描述的电路板，以及实时遥测。

![.RAV IDE 在联合仿真器中运行 Morty 项目](../assets/img/screens/02_cosim.webp)

## 布局

| 区域 | 内容 |
|---|---|
| **工具栏** | 运行目标框（当前文件或项目运行配置）、**▶ Run**、**■ Stop**、**Test**、**Verify**、**Build**、**Diagram**，以及仿真速度滑块。 |
| **资源管理器 / 大纲** | 项目树，以及打开文件中常量、函数、结构体和状态机（及其状态）的大纲。 |
| **编辑器** | 带语法高亮和语言服务器客户端的多标签 Tulpa 编辑器。 |
| **仿真器** | MuJoCo 视口、仿真时间和步数、相机控制和 **Shove** 按钮。旁边有一个 **Sensors** 标签页。 |
| **底部面板** | **Console**、**Tulpa Terminal**、**Problems**、**Telemetry** 和 **Logs**。 |
| **状态栏** | 运行状态、`tlm::status` 文字、后端、光标位置和工具链版本。 |

## 编辑器

- 为 `.rav` 和 `.tlp` 文件提供语法高亮。
- `tulpa lsp` 客户端：实时诊断（包括单位不匹配）、悬停提示、补全、未定义名称建议、文档符号和跳转到定义。
- 大纲、查找/替换和多标签页。

![带诊断和大纲的编辑器](../assets/img/screens/01_editor.webp)

## 运行代码

一个 **▶ Run** 按钮运行运行目标框中选中的任何内容：

- **当前文件**运行打开的文件。如果程序调用 `cosim::connect()`，会自动启动 MuJoCo 会话。
- 来自 `ravide.json` 的**项目运行配置**。参见[项目与运行配置](projects.md)。

工具栏上的 **Test**、**Verify**、**Build**、**Native** 和 **Diagram** 按钮分别对应 `tulpa test`、`tulpa verify`、`tulpa build`、Run Natively 和状态机查看器。

使用 Tulpa 3.3 或更新版本时，**Run** 菜单还提供以下命令：

- **Run Natively**（Ctrl+Shift+F5）用 `tulpa build --target sim --exe` 编译整个程序，并在控制台中运行可执行文件。
- **Build Firmware for Board…**（Ctrl+Shift+B）让你选择 RP2040、ESP32、ESP32-S2/S3/C3/C6、Cortex-M 或 RISC-V 等目标，然后运行 `tulpa build --target`。
- **New Firmware Project…** 用 `tulpa new` 搭建一个 Pico SDK 或 ESP-IDF 项目并打开它。

这些命令需要 clang 14 或更新版本。参见[原生与嵌入式目标](embedded.md)。

使用 Tulpa 3.4 或更新版本时（.RAV IDE 2.2）：

- **Prove Contracts**（Ctrl+Alt+P，或工具栏上的 **Prove** 按钮）对当前文件运行 `tulpa prove`。**Proofs** 面板按函数列出每项证明义务，并标记为已证明、已驳斥（附反例）或未证明。双击某行可跳转到代码。参见[证明安全性](safety.md)。
- **Deploy Project to Board…** 对打开的固件项目运行 `tulpa deploy`。可选择试运行、仅构建，或构建并烧录。参见[仿真与验证](simulation.md)。
- **Bundle Standalone Executable** 运行 `tulpa bundle`，生成一个包含整个语言的可执行文件。
- **Network** 面板列出局域网中的 [Tulpa Link](link.md) 节点及其主题和服务。选择域，然后按 Refresh 或勾选自动刷新。

使用 Tulpa 3.5 或更新版本时（.RAV IDE 2.3）：

- **Build Firmware for Board…** 可接受任何程序。适合静态编译器的程序会成为原生代码；其他程序则构建到固件版 Tulpa VM 上。构建输出会说明是哪一种（`dynamic tier: …`）。参见[在微控制器上运行整个语言](embedded.md#the-whole-language-on-a-microcontroller)。
- **Run on the Firmware VM**（Ctrl+Alt+F5）为仿真开发板把当前文件构建到同一个 VM 上并运行，这样你在烧录前就能看到开发板会做什么。
- **Link Bridge to Board…** 在串口上运行 `tulpa link bridge`（Linux 主机）。Tulpa Link 节点使用 UART 的开发板随后会出现在 **Network** 面板中。用 **Stop** 停止它。
- 欢迎页上的 **Firmware VM lab** 项目包含一辆带行为树、状态机和 Tulpa Link 节点的漫游车，并提供针对解释器、固件 VM 以及 Pico 和 ESP32-C3 固件的运行配置。

欢迎页还可以打开 **Autonomy lab**，这是一个内置项目，包含任务规划器、仿真网络上的 Tulpa Link 机群、通过仿真芯片模拟的漫游车，以及一个待证明的契约文件。

## 查看器

| 查看器 | 打开 |
|---|---|
| **Telemetry**（底部面板） | 由 `tlm::plot` 提供数据的实时 pyqtgraph 图表。 |
| **Waveforms**（打开 `.vcd`） | 来自 `std/rtl`（或任何 Verilog 仿真器）的 VCD 文件，支持缩放、平移、光标和信号过滤。 |
| **State diagrams**（工具栏 **Diagram**） | 当前文件中的每个 `machine`，以及它的 Mermaid 源码。 |
| **BOM / netlist**（打开 CSV） | `std/eda` 导出的 CSV 的表格。 |

<div class="shots">

![波形查看器](../assets/img/screens/03_vcd.webp)

![状态机图](../assets/img/screens/04_machines.webp)

![BOM 查看器](../assets/img/screens/05_bom.webp)

</div>

程序如何为它们提供数据，请参见[遥测与查看器](telemetry.md)。

## 经典查看器

原版模型查看器和模型构建向导仍然可用：

⟦CODE 0⟧
