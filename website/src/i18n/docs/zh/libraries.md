# Tulpa 库

Tulpa 有七个原生模块（用 Rust 编写，始终可用，自 3.2 起），以及一个用 Tulpa 编写的模块组成的 `std/` 库（3.2 起；3.3 加入驱动 SDK；3.4 加入自主、中间件和仿真）。它们一起使得用 Tulpa 编写完整的机器人软件栈成为可能：学习型控制器、线协议、硬件模型和电路板设计。.RAV IDE 的 Morty 项目（`workspace/morty`）用到了它们全部。

| 模块 | 类型 | 用途 |
|---|---|---|
| `nn::` | 原生 | 带反向模式自动微分的张量、MLP、Adam/SGD、滚动缩放器、高斯策略、ONNX 导出 |
| `pack::` | 原生 | Python `struct` 风格的二进制打包、`f32` 数组、CRC-16/32、COBS |
| `json::` | 原生 | JSON 编码/解码、文件 |
| `tlm::` | 原生 | 用于 .RAV IDE 实时图表、事件和产物链接的遥测 |
| `cosim::` | 原生 | 通过 TCP 同步驱动物理引擎（.RAV IDE/MuJoCo） |
| `mujoco::` | 原生（`--features mujoco`） | 通过 C API 使用 MuJoCo：MJCF/URDF、并行环境、快照、雅可比矩阵、接触（[指南](robotics.md)） |
| `proc::` | 原生 | 进程：运行、启动、流水线、超时、信号、资源限制、进程策略（[指南](processes.md)） |
| `std/mujoco` | Tulpa | 基于原生或联合仿真后端、带类型且理解单位的机器人仿真（[指南](robotics.md)） |
| `std/gym` | Tulpa | RL 环境：MuJoCo（向量化）、MJX（GPU 批量）、奖励项、域随机化、课程、解析任务（[指南](rl.md)） |
| `std/proc` | Tulpa | 带重启策略的监管者、工作池、JSON 行工作进程、通过 Link 远程执行（[指南](processes.md#remote-execution-over-tulpa-link)） |
| `std/rtl` | Tulpa | 输出 VCD 波形的周期精确 RTL 仿真 |
| `std/eda` | Tulpa | 以代码绘制原理图：ERC、带单位的功耗预算、网表/BOM 导出 |
| `std/rl` | Tulpa | PPO、SAC、TD3、DQN、经验回放、训练循环、实验、部署、ONNX 导出、JAX/PyTorch 后端（[指南](rl.md)） |
| `std/lipm` | Tulpa | 线性倒立摆、ZMP、捕获点、支撑多边形 |
| `std/walker` | Tulpa | 双足行走：落脚点规划、ZMP 预观控制、摆动轨迹、6 自由度腿部逆运动学、重力前馈、捕获点步长调整 |
| `std/topics` | Tulpa | 基于信号构建的 ROS 风格类型化发布/订阅 |
| `std/frame` | Tulpa | 面向 UART/BLE/套接字的 COBS + CRC-16 数据包封帧 |
| `std/plan` | Tulpa | 自主：行为树、GOAP 规划、HTN 分解、效用选择、任务（3.4） |
| `std/link` | Tulpa + 原生 | Tulpa Link 中间件：带单位类型的主题、服务、参数、发现、QoS（3.4）；端到端加密、认证调用方的服务 |
| `std/world`、`std/emu` | Tulpa | 确定性二维物理；带故障注入的仿真 MPU-6050 / PCA9685 / MCP3008（3.4） |
| `std/verify` | Tulpa | 对事件顺序的有界穷举探索；确定性检查（3.4） |
| `std/driver` | Tulpa | 驱动 SDK：`Driver`/`Imu`/`Thermometer`/`Rangefinder`/`Adc`/`PwmController` 接口、位辅助函数、`Regmap`（3.3） |
| `std/drivers/*` | Tulpa | MPU-6050 IMU、PCA9685 PWM/舵机、MCP3008 ADC 驱动；可为 RP2040/ESP32 原生编译（3.3） |

`pack::` 以及 `json::encode` / `json::decode` 也内置于[固件版 Tulpa VM](embedded.md#the-whole-language-on-a-microcontroller) 中，因此封帧和配置代码可以在微控制器上运行。`nn::`、`cosim::` 以及 `json::load` / `save` 需要桌面或 Linux 目标。在固件中，`json::decode` 以字符位置报告无效文档。

## 库搜索路径

`import "std/rtl"`（如果本地没有同名文件，也可以只写 `import "rtl"`）按以下顺序解析：

1. 导入它的文件所在目录（与以前相同）
2. `$TULPA_PATH` 中的每一项
3. `<tulpa binary>/../lib/tulpa`，即 `.deb`、tarball 和 .RAV IDE 包所使用的安装布局
4. `<tulpa binary>/lib`
5. 源码树中的 `stdlib/`，用于 `cargo build` 构建

## `nn::`：张量与自动微分

张量是稠密的行主序二维 `f64` 矩阵。向量是 `1×n`，标量是 `1×1`。对需要梯度的张量所做的任何运算都会被记录。调用 `loss.backward()` 后，每个对 `loss` 有贡献的参数的 `.grad()` 都会被填充。

⟦CODE 0⟧

**构造函数：**
- `tensor(data, requires_grad=false)`、`param(data)`
- `zeros(r, c)`、`ones`、`full(r, c, v)`
- `randn(r, c, scale=1)`、`rand`、`eye(n)`
- `cat(list, dim=1)`、`stack(rows)`

**张量方法：**
- **形状与访问：** `shape rows cols numel item tolist flat row(i) get(i,j) set(i,j,v)`
- **算术：** 与张量（广播 `1×n`、`n×1`、`1×1`）或数字进行 `+ - * /`。`matmul`/`mm`、`pow`、`square`、`sqrt`、`abs`、`neg`、`scale`、`add_scalar`
- **激活函数：** `tanh relu sigmoid softplus exp log clamp(lo, hi) dropout(p, training)`
- **归约：** `sum(dim=nil)`、`mean(dim=nil)`。`dim` 为 0（对行）或 1（对列）。另有 `max min argmax norm isfinite`
- **变形：** `t()`、`slice_cols(a, b)`、`slice_rows(a, b)`
- **自动求导：** `backward grad zero_grad detach param clone`
- **目标网络：** `copy_from(t)`、`lerp_from(t, tau)`

**层：**
- `Linear(in, out, gain=1)` 有 `forward params weight bias`。
- `MLP(sizes, act, dropout, out_act, out_gain)` 有 `forward params n_params train(bool) eval save(path) load(path) copy_from(other, tau=1)`。

**优化器：** `Adam(params, lr=1e-3, weight_decay=0)` 和 `SGD(params, lr=0.01, momentum=0)`。两者都有 `step zero_grad grad_norm clip_grad(max) set_lr lr steps`。

**工具：**
- `Scaler(features, clip=10)`：用于在线归一化的 Welford 滚动均值/标准差。方法：`update(rows) transform(rows) mean std count ready(n) save load`。
- `mse(a, b)`
- `gaussian_log_prob(x, mu, log_std)`，返回 `R×1`
- `sample_gaussian(mu, log_std)`
- `save(path, params)`、`load(path, params)`
- `gauss(mu, s)`、`uniform()`、`seed(n)`

性能：矩阵内核在 Rust 中运行，因此即使从解释执行的 Tulpa 调用，一个 60→256→256→128→60 的网络也能以每秒数千个样本的速度训练。

## `pack::`：二进制布局

⟦CODE 1⟧

**格式代码：**
- 字节序：`<`（小端，默认）、`>` 或 `!`（大端）
- 代码：`x b B ? h H i I q Q f d`
- 重复计数与 Python 相同：`"<60f"`

值可以作为单独的参数传入，也可以作为一个列表传入。越界的整数是错误；它们绝不会回绕。

## `json::`

`json::encode(v, pretty=false)`、`json::decode(s)`、`json::load(path)`、`json::save(path, v)`。
- 物理量编码为其 SI 值。
- 结构体编码为对象。
- 张量编码为嵌套列表。

## `tlm::`：遥测

设置了 `TULPA_TELEMETRY=1` 时（.RAV IDE 会设置），这些调用会在 stdout 上输出 `@@tlm {json}` 行。未设置时它们不做任何事，因此程序在命令行上保持安静。

- `tlm::plot(name, value, t=nil)` 向实时图表序列添加一个样本。不提供 `t` 时，序列以程序启动以来的时间为横轴绘制。
- `tlm::event(name, data)` 发送标记或日志事件。
- `tlm::status(text)` 更新 IDE 状态栏。
- `tlm::artifact(path, kind)` 让 IDE 提示打开程序生成的文件（VCD、CSV 或网表）。
- `tlm::enabled()` 报告遥测是否开启。

## `cosim::`：联合仿真

⟦CODE 2⟧

- **协议：** 基于 TCP、以换行分隔的 JSON-RPC。请求为 `{"id", "method", "params"}`；应答为 `{"id", "result"}` 或 `{"id", "error"}`。
- **方法：** `info reset observe step(ctrl, substeps) set_ctrl set_state apply_force(body, f, torque) plot log call(method, params) close addr`。
- **观测：** `time qpos qvel ctrl sensors{name: [..]} com com_vel bodies contacts`。
- **运行：** .RAV IDE 的 *Run in Simulator* 和 `ravide-cli run prog.rav --model m.xml` 会为你启动服务器并设置 `TULPA_COSIM`。
- **其他引擎：** 任何引擎只要实现相同的少数几个方法即可桥接。

## `std/rtl`：RTL 仿真

与 Verilog 相同的寄存器传输级语义：
- 线网（`sim.sig`）在 `comb(self)` 中驱动。
- 寄存器（`sim.reg`）在 `seq(self)` 中用 `.d(v)` 加载。所有寄存器在时钟沿上一起提交。
- `sim.trace("out.vcd")` 写出标准 VCD 文件，可以在 .RAV IDE 的波形查看器或 GTKWave 中打开。

该库提供 `Divider` 和 `Fifo` 构件。Morty 的 `fpga/` 文件夹包含一个完整的 UART + 力矩调速器核心，已与行为模型做过逐位精确的对照检查。

## `std/eda`：电路板即代码

**构建电路板：** `Board.part(ref, kind, value, pins, cost, draw: [W])`、`regulator(ref, kind, value, input_rail, outputs, efficiency)`、`power(net, volts)`、`ground(net)`、`connect(net, pins)`、`decouple(part, pin, gnd, count)`。

**检查电路板：**
- `erc()` 标记未连接的引脚、接在错误类型网络上的电源或地引脚，以及单引脚或空网络。
- `power_budget()` 以真实单位（`[W]`、`[V]`、`[A]`）汇总每条电源轨的负载，并经各稳压器的效率回溯。

**输出：** `bom()`、`total_cost()`、`write_netlist`、`write_bom`、`write_json`。

## `std/rl`、`std/lipm`、`std/topics`、`std/frame`

可运行示例见 `stdlib/` 中每个文件的头部注释。
- **`rl`：** `PPO(obs_dim, act_dim, hidden, lr, clip, epochs, ...)`，提供 `act(obs, deterministic)`、`buffer.add`、`update(last_obs)`、`save/load`。
- **`lipm`：** `omega`、`capture_point`、`zmp`、`residual`、`step`、`support_polygon`、`margin`、`hull`。
- **`walker`：** `plan_steps`、`adjust_step`、`dcm`、`Gait`、`zmp_reference`、`Preview` (`step`、`reset`、`set_state`、`zmp`), `swing`、`swing_yaw`、`leg_ik`、`leg_fk`、`leg_jacobian`、`support_torques`、`Walker` (`start`、`update`、`set_landing`、`dcm_ref`)。Morty Mk II 用它行走（Tulpa Field 中的 `examples/morty/lib/gait.rav`）。
- **`topics`：** `Bus.publish/subscribe/topic`，以及 `JointState`、`Wrench`、`Imu` 和 `Float64MultiArray` 构造函数。
- **`frame`：** `encode(payload, type, seq)` 和 `Decoder.feed(bytes)`，后者在数据损坏后会在下一个 `0x00` 处重新同步。

## `std/driver` 与 `std/drivers/*`

硬件驱动实现的接口（`struct X impl Imu`）、可原生编译的整数位和字节辅助函数，以及参考驱动。完整指南见[驱动 SDK](drivers.md)，为微控制器构建驱动见[原生与嵌入式目标](embedded.md)。

## `std/plan`、`std/link`、`std/world`、`std/emu`、`std/verify`

- [自主](autonomy.md)：`std/plan`。
- [Tulpa Link](link.md)：`std/link`（原生传输层是 `tlink::`；请通过 `std/link` 使用它）。
- [仿真与验证](simulation.md)：`std/world`、`std/emu`、`std/verify`。

## `depin::` 与 `std/depin`

设备身份（Ed25519，兼容 Solana 的地址）、签名信封、验证者账本（接纳、凭证、周期、Merkle 根）以及精确的奖励拆分。参见 [DePIN](depin.md)。

## `std/fleet` 与 `std/ros2`

机器人端的机群代理和操作员控制台，以及 ROS 2 桥接。参见[机群运维](fleet.md)。
