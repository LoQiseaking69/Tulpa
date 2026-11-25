# 快速入门

本教程大约需要十分钟。你将编写一个使用单位、契约、状态机和安全包络的小型 Tulpa 程序，在仿真设备后端上运行它，对其契约进行模糊测试，然后在 .RAV IDE 中打开它。

## 1. 你好，物理世界

创建 `conveyor.rav`。本页每个代码片段都在 Tulpa 3.5 上运行过，显示的输出都是真实的。

⟦CODE 0⟧

运行它：

⟦CODE 1⟧

⟦CODE 2⟧

单位贯穿整个计算，因此 `travel_time` 返回秒。在需要 `[m]` 的地方传入裸数字，或把米和秒相加，都会产生带有易读消息的运行时错误，而不是悄无声息的缺陷。

## 2. 添加状态机和安全包络

把这段代码追加到同一个文件：

⟦CODE 3⟧

默认情况下，每个设备都连接确定性的**仿真器**后端，因此它可以在任何机器上运行。加上 `--trace` 可查看每次设备调用，在树莓派上加上 `--hw` 可驱动真实引脚。

⟦CODE 4⟧

⟦CODE 5⟧

`tulpa graph` 会输出 Mermaid 源码，你可以把它粘贴到任何能渲染图表的 Markdown 中：

⟦CODE 6⟧

## 3. 让 Tulpa 替你找缺陷

`tulpa verify` 会生成满足每个函数 `require` 子句的输入，检查 `ensure` 子句，并把任何失败收缩为最小反例。

⟦CODE 7⟧

⟦CODE 8⟧

## 4. 在 .RAV IDE 中打开

1. 启动 .RAV IDE，使用 **File ▸ Open** 打开包含 `conveyor.rav` 的文件夹。
2. 在运行目标框中选择 **current file**，然后按 **▶ Run**。
3. 按工具栏中的 **Diagram**，查看以状态图呈现的 `Sorter`（旁边还有 **Mermaid source** 标签页）。
4. 打开 **Tulpa Terminal**，试试 `$ verify conveyor.rav`。

如果要驱动物理模型，请参阅[联合仿真](cosimulation.md)。内置的 [Morty 项目](morty.md)是一个完整的实例。

## 下一步

- [语言指南](language-guide.md)深入讲解了上面用到的每个结构。
- [设备集成](device-integration.md)介绍了仿真器、`--hw`、录制/回放、CAN 和 BLE。
- [示例库](examples.html)提供了带预期输出的可运行程序。
