# Morty 项目

.RAV IDE 内置了 **Morty**，它是 [Morty 双足人形机器人](https://github.com/LoQiseaking69/Morty)的重写版，完全用 Tulpa 编写。它用到了 3.2 的每一个库，是展示完整机器人软件栈在这门语言中是什么样子的最佳端到端参考。你可以在 `workspace/morty/` 中找到它，Windows 安装后则在 `Documents\RAV IDE` 中。

![在联合仿真器中保持平衡的 Morty](../assets/img/screens/02_cosim.webp)

## 控制流水线

`main.rav` 以 **100 Hz** 运行整个栈，物理仿真为 500 Hz：

⟦CODE 0⟧

与之并行运行的还有：提前 0.3 秒预测跌倒的在线物理信息质心模型、ROS 风格的主题总线、安全包络，以及行为状态机（`Standing` / `Bracing` / `Fallen`）。

## 从原版到 Tulpa

| 原版 | Tulpa 版（`workspace/morty/`） |
|---|---|
| `rospinn.py` PINN，其质心损失是自身输出的均值 | `lib/pinn.rav`：一个质心动力学的 `nn::` 模型，基于仿真器数据在线训练，并加上来自线性倒立摆模型（`std/lipm`）的残差。提前 0.3 秒预测捕获点裕度。 |
| `rospinn.py` 中的 RL "损失" `-log_prob.mean()` | `lib/policy.rav` 和 `train.rav`：真正的 PPO（`std/rl`、GAE、截断目标）。策略在控制器之上输出一个残差。 |
| — | `lib/balance.rav`：捕获点平衡控制器（PD + 踝/髋策略）。 |
| ROS 主题 | `std/topics`：基于 Tulpa 信号的类型化发布/订阅总线，因此 `when` / `always` 规则可以监听主题。 |
| `uart_comm.v` | `fpga/governor.rav`：周期精确的 RTL 力矩调速器（`std/rtl`），带 8N1 UART 收发、CRC 校验的数据包、限幅、斜率限制和看门狗。`fpga/testbench.rav` 将其与 `fpga/protocol.rav` 逐位精确对照检查，并写出 VCD。`fpga/legacy.rav` 移植了原版的 CPU、FPGA 和 UART 模块。 |
| `mortymb.py` gEDA XML | `board/motherboard.rav`：用 `std/eda` 描述的电路板，带 ERC、经稳压器回溯的以瓦为单位的功耗预算、网表以及含成本的 BOM。 |
| `main.py`（iverilog + rosrun） | `main.rav`：上述完整流水线。 |

## 运行配置

打开项目，从运行目标框中选择一个：

| 配置 | 作用 |
|---|---|
| Morty — balance demo (sim) | 以实时速度平衡 20 秒。 |
| Morty — hard shoves (sim) | 加入超出基线控制器极限的推力。 |
| Morty — with learned policy | 加入训练好的 PPO 残差。 |
| Train residual policy (PPO) | 尽可能快地训练，并保存到 `weights/`。 |
| FPGA testbench (RTL → VCD) | 仿真调速器并打开波形。 |
| Mainboard ERC / power / BOM | 检查电路板，并把网表、BOM 和 JSON 写入 `out/`。 |
| Unit tests | `tulpa test tests/morty_test.rav`。 |

`main.rav` 接受位置参数：先是仿真时间的秒数，然后是 `hard`（额外推力）、`policy`（使用训练好的残差）和 `nogov`（绕过 FPGA 调速器）中的任意几个。

## 无界面运行

⟦CODE 1⟧

⟦CODE 2⟧

硬件部分无需仿真器即可运行：

⟦CODE 3⟧

以上输出来自在 Tulpa 3.2.0 和 MuJoCo 4.0.1 上的真实运行。耗时因机器而异。
