# Morty 项目

**Morty** 是用 Tulpa 完整重写的 [Morty 双足人形机器人](https://github.com/LoQiseaking69/Morty)，也是了解完整机器人软件栈在这门语言中是什么样子的最佳端到端参考。**Morty Mk II** 随 Tulpa Field 提供（资料库 ▸ *Morty — bipedal walking*）：一台 24 个执行器的人形机器人，黑色骨架外覆灰色装甲，用 `std/walker` 行走，然后原地保持平衡。.RAV IDE 的 `workspace/morty/`（Windows 安装后位于 `Documents\RAV IDE`）在同步到 Mk II 之前，仍是第一代 18 个执行器、只做平衡的版本。

![Morty 在协同仿真器中保持平衡](../assets/img/screens/02_cosim.webp)

## 控制流水线

`main.rav` 以 **100 Hz** 运行整个软件栈，物理仿真为 500 Hz：

⟦CODE 0⟧

行走部分就是 `std/walker`：落脚点规划器（根据速度指令直行、横移或转弯，最后双脚并拢）、这些落脚点对应的 ZMP 参考、梶田（Kajita）的 ZMP 预观控制器（增益由离散 Riccati 方程求得）、摆线摆动轨迹，以及髋部偏航-横滚-俯仰、膝、踝俯仰-横滚构型腿的解析逆运动学。双腿是高刚度位置伺服，重力负载根据实测足底力以 −Jᵀ·f 前馈，行走时骨盆比站立时低 6 cm，使膝盖永远不会伸直锁死，髋横滚关节则抵消实测的躯干横滚。

与之并行的还有：在线训练、提前 0.3 s 预测跌倒的物理信息质心模型，ROS 风格的话题总线（`/joint_states`、`/footstep`、`/disturbance`），安全包络，以及行为状态机（`Standing` / `Walking` / `Bracing` / `Fallen`）。

## 从原版到 Tulpa

| 原版 | Tulpa 版（Tulpa Field 中的 `examples/morty/`） |
|---|---|
| — | `lib/gait.rav`：行走控制器，基于 `std/walker`（落脚点、ZMP 预观、摆动、腿部逆运动学），带重力前馈和躯干横滚反馈。 |
| `rospinn.py` 中的 PINN，其质心损失只是自身输出的均值 | `lib/pinn.rav`：一个 `nn::` 质心动力学模型，用仿真数据在线训练，并加入线性倒立摆模型（`std/lipm`）的残差。提前 0.3 s 预测捕获点裕度。 |
| `rospinn.py` 中的强化学习“损失” `-log_prob.mean()` | `lib/policy.rav` 和 `train.rav`：真正的 PPO（`std/rl`、GAE、裁剪目标），观测为包含步态相位的 80 维特征。策略在任一控制器之上输出残差；`train.rav … walk` 在行走中训练它。 |
| — | `lib/balance.rav`：捕获点平衡控制器（PD + 踝/髋策略，在机器人朝向坐标系中计算）。 |
| ROS 话题 | `std/topics`：基于 Tulpa 信号的类型化发布/订阅总线，`when` / `always` 规则可以监视话题。 |
| `uart_comm.v` | `fpga/governor.rav`：周期精确的 RTL 力矩调节器（`std/rtl`），含 8N1 UART 收发、CRC 校验数据包、限幅、斜率限制和看门狗。MGP v2 有 24 个通道（51 字节命令）。`fpga/testbench.rav` 将它与 `fpga/protocol.rav` 逐位比对并写出 VCD。`fpga/legacy.rav` 移植了原版的 CPU、FPGA 和 UART 模块。 |
| `mortymb.py` 的 gEDA XML | `board/motherboard.rav`：用 `std/eda` 描述的主板，含 ERC、经由各稳压器回推的瓦特级功率预算、网表和带成本的 BOM。 |
| `main.py`（iverilog + rosrun） | `main.rav`：上面的完整流水线。`models/morty.xml` 由 `scripts/morty_model.py` 生成。 |

## 运行配置

打开项目，在运行目标框中选择一项：

| 配置 | 作用 |
|---|---|
| Morty — walking demo (sim) | 以实时速度向前行走 20 s，然后停下站立。 |
| Morty — walk a curve (sim) | 向左走一段弧线，回正后停下。 |
| Morty — push recovery (sim) | 原地站立，从预设的推搡中恢复。 |
| Morty — hard shoves (sim) | 加入仅靠踝和髋无法吸收的推搡。 |
| Morty — with learned policy | 加入训练好的 PPO 残差。 |
| Train residual policy (PPO) | 针对推搡尽可能快地训练，并保存到 `weights/`。 |
| Train walking residual (PPO) | 在行走中训练，途中施加较轻的推搡。 |
| FPGA testbench (RTL → VCD) | 仿真调节器并打开波形。 |
| Mainboard ERC / power / BOM | 检查主板，并把网表、BOM 和 JSON 写入 `out/`。 |
| Unit tests | `tulpa test tests/morty_test.rav`。 |

`main.rav` 接受位置参数：仿真时长（秒），然后是模式（`walk` 为默认；`turn`；或 `push`），以及任意 `hard`（行走时步数更多，推搡模式下加推）、`policy`（使用训练好的残差）和 `nogov`（绕过 FPGA 调节器）。

## 无界面运行

⟦CODE 1⟧

⟦CODE 2⟧

硬件部分无需仿真器即可运行：

⟦CODE 3⟧

上面的行走运行是在主机上驱动 Tulpa Field 的设备端协同仿真器，使用 MuJoCo 4.1。耗时因机器而异。
