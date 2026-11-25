# 仿真与验证

Tulpa 分层测试机器人程序，从头到尾使用同一个源文件，一直到开发板：

| 层 | 工具 | 你得到什么 |
|---|---|---|
| 确定性时间 | `--virtual-time`、`sim::virtual_time(true)` | 从 0 开始的仿真时钟。每次运行完全可重复。 |
| 仿真总线 | `sim::` 钩子、录制/回放 | 无需硬件即可使用 GPIO、I2C、SPI、UART、PWM、CAN 和 BLE。 |
| 仿真芯片 | `std/emu` | 寄存器级模型，你的真实驱动与之通信，并支持故障注入。 |
| 物理 | `std/world`、`cosim::` | 面向移动机器人的内置二维世界，或通过 .RAV IDE 使用 MuJoCo。 |
| 仿真网络 | `std/link` | 为多节点系统提供延迟、丢包和网络分区。 |
| 探索 | `std/verify` | 在给定深度内，以真实语义遍历每一种事件顺序。 |
| 证明 | `tulpa prove` | 对所有输入成立的契约和不变式。参见[证明安全性](safety.md)。 |
| 原生等价 | `tulpa build --target sim --exe` | 编译后的程序运行在同一条仿真总线上。 |
| 部署 | `tulpa deploy` | 证明、检查、构建、烧录。 |

## 驱动在环仿真

控制器使用它的真实驱动。驱动与仿真总线上的仿真芯片通信。芯片由物理模型提供数据，执行器寄存器再反过来驱动物理模型。

⟦CODE 0⟧

`examples/sim_rover` 是完整程序：一辆避开柱子的漫游车，在注入的故障使其 IMU 脱离总线时停下。

### `std/world`

- `World(dt: 10[ms], seed: 1)`、`wall(x1, y1, x2, y2)`、`arena(width, height)`、`disc(x, y, r)`、`step(n)`。每一步也会推进虚拟时钟（用 `advance_clock: false` 关闭）。
- `world.rover(x, y, heading, max_speed, wheel_base, radius)` 返回一个差速驱动的 `Rover`：
  - `drive(left, right)`，命令取值 -1..1，以及 `stop()`。
  - 传感器：`range(angle, limit, sigma)`、`imu(sigma)`、`speed()`、`yaw_rate()`、`yaw()`、`position()`、`odo_l`、`odo_r`、`battery`。
  - 碰撞会使漫游车停止，并计入 `bumps`。
- 电机有一阶滞后（`tau`），电池随使用而消耗，传感器噪声来自世界的带种子生成器。同一个种子在每台机器上产生相同的运行结果。

如需完整的三维刚体动力学，请在 .RAV IDE 中通过 `cosim::` 使用 MuJoCo。

### `std/emu`

| 模型 | 输入 | 读回 |
|---|---|---|
| `emu.Mpu6050(addr)` | 以物理单位调用 `set(ax:, ay:, az:, gx:, gy:, gz:, temp:)`；它遵循驱动配置的量程 | — |
| `emu.Pca9685(addr)` | — | 根据驱动写入的寄存器得到 `duty(ch)`、`pulse(ch)`、`frequency()` |
| `emu.Mcp3008()` | `feed(volts)` 把答案排队给下一次转换 | — |

故障注入在每个模型上都一样：`chip.fault("offline")` 把它从总线上移除，`"stuck"` 冻结其输出，`"noise"` 加入带种子的噪声，`chip.heal()` 清除故障。

## 探索每一种事件顺序

⟦CODE 1⟧

`explore(make, events, depth, property, key)` 为每次运行构建一个全新的系统，并按广度优先重放事件序列。守卫、动作、`always` 包络、结构体不变式和契约都会运行，其中任何一个失败都会附上导致它的最短序列一并报告。事件可以是用 `.send()` 发送的名称，也可以是 `[name, |sys| ...]` 对，用于其他任何操作。`complete: true` 表示在该深度内访问了所有可达状态。

`verify.deterministic(|seed| ..., seeds)` 对每个种子运行两次场景，并报告第一个两次运行结果不同的种子。

## 从仿真到硬件

在由 `tulpa new <dir> --board <board>` 创建的项目中：

⟦CODE 2⟧

| 步骤 | 会发生什么 | 何时中止部署 |
|---|---|---|
| 1. prove | 对 `app.rav` 运行 `tulpa prove`，然后测试它未能确定的部分 | 某项义务被驳斥（用 `--force` 覆盖） |
| 2. check | `tulpa build --target sim --exe`：程序能被原生编译 | 不能编译时 |
| 3. build | Pico SDK（`cmake`）、ESP-IDF（`idf.py build`）或 `make` | 构建失败时 |
| 4. flash | RP2040：把 UF2 复制到 `RPI-RP2` 盘，或用 `picotool load`。ESP32：`idf.py flash`（`--port`）。Linux：`scp` 到 `--host user@board`。 | 烧录失败时 |

`--no-flash` 在构建后停止。
