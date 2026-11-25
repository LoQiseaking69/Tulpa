# 遥测与查看器

程序通过 `tlm::` 模块与 IDE 通信。设置了 `TULPA_TELEMETRY=1` 时（.RAV IDE 每次运行都会设置），每次调用都会在标准输出打印一行 `@@tlm {json}`，供 IDE 读取。未设置时这些调用不做任何事，因此同一个程序在命令行和 CI 中保持安静。

## `tlm::` 调用

| 调用 | 在 .RAV IDE 中的效果 |
|---|---|
| `tlm::plot(name, value, t=nil)` | 向 **Telemetry** 中的命名序列添加一个样本。不提供 `t` 时，x 轴为程序启动以来的时间。 |
| `tlm::event(name, data)` | 发送标记或日志事件。 |
| `tlm::status(text)` | 替换状态栏文字，例如 `Standing margin=11.1 cm`。 |
| `tlm::artifact(path, kind)` | 提示打开程序生成的文件：VCD、CSV 或网表。 |
| `tlm::enabled()` | 遥测开启时为 `true`。 |

⟦CODE 0⟧

在命令行上它只打印 `ticks: 5 telemetry: false`。开启遥测后，IDE 解析的数据流如下：

⟦CODE 1⟧

⟦CODE 2⟧

## 遥测面板

序列随数据到达而出现。在列表中逐个开关，用 **Auto-range** 重新适配范围，用 **Clear** 在两次运行之间重置。

## 波形查看器

`std/rtl` 用 `sim.trace("out.vcd")` 写出标准 VCD 文件。可从资源管理器打开，或发出 `tlm::artifact("out/governor.vcd", "vcd")`，让 IDE 在运行结束时提示打开该文件。查看器支持缩放、平移、光标和信号过滤，也能读取 Verilog 仿真器生成的 VCD。

![显示 Morty 力矩调速器的波形查看器](../assets/img/screens/03_vcd.webp)

## 状态机图

按工具栏中的 **Diagram**，可把当前文件中的每个 `machine` 渲染为状态图，旁边还有 **Mermaid source** 标签页。在命令行上，`tulpa graph file.rav` 以 Mermaid 格式打印同样的图。

## BOM / 网表查看器

用 `std/eda` 编写的电路板可以导出 BOM、网表和 JSON 描述（`write_bom`、`write_netlist`、`write_json`）。从资源管理器打开 CSV，.RAV IDE 会将其显示为表格：数量、类型、值、封装、MPN 和位号。运行电路板程序时，ERC 结果和功耗预算会打印到控制台。

![Morty 主板的 BOM 查看器](../assets/img/screens/05_bom.webp)
