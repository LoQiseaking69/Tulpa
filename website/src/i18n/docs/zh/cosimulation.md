# 联合仿真

.RAV IDE 让 Tulpa 程序与 MuJoCo 模型**同步**运行。时间由 Tulpa 程序掌控：每次 `sim.step(ctrl, n)` 施加控制量，推进 `n` 个物理步，并返回一个观测。两次调用之间什么都不会动，因此控制回路是确定的，并且可以比实时更快地运行。

## 一个完整的例子

单关节摆模型 `pendulum.xml`：

⟦CODE 0⟧

用 Tulpa 编写的 PD 控制器 `hold.rav`：

⟦CODE 1⟧

在 IDE 中按 **▶ Run** 运行（通过 **File ▸ Open Model…** 加载 `pendulum.xml`），或无界面运行：

⟦CODE 2⟧

⟦CODE 3⟧

摆最终停在离 30° 差几度的位置，因为纯 PD 控制器在重力作用下存在稳态误差。加入积分项或使用内置的 `PID::new` 即可消除这一差距。在 IDE 中，`angle_deg` 序列会实时出现在 **Telemetry** 面板中。

## `cosim::` API

| 调用 | 返回 / 作用 |
|---|---|
| `cosim::connect()` | 连接到 `$TULPA_COSIM`（由 .RAV IDE 设置）。 |
| `sim.info()` | `{timestep, gravity, nq, nv, nu, total_mass, actuators, joints, sensors, bodies, keys, ...}`。每个执行器列出其 `name`、`joint`、`ctrlrange`、`gear` 以及在 `qpos` / `qvel` 中的地址。 |
| `sim.reset(key?)` | 重置（可选重置到命名关键帧，例如 `"stand"`）并返回一个观测。 |
| `sim.observe()` | 不推进仿真，返回当前观测。 |
| `sim.step(ctrl, substeps)` | 施加 `ctrl`，推进 `substeps` 个物理步，返回一个观测。 |
| `sim.set_ctrl(ctrl)` | 设置控制量但不推进。 |
| `sim.set_state(...)` | 覆盖 `qpos` / `qvel`。 |
| `sim.apply_force(body, f, torque)` | 对刚体施加外部力和力矩。 |
| `sim.plot(...)`、`sim.log(...)` | 向 IDE 发送一个绘图样本或一行日志。 |
| `sim.call(method, params)` | 调用服务器上注册的自定义方法。 |
| `sim.close()`、`sim.addr()` | 关闭会话 / 显示服务器地址。 |

**观测**包含 `time`、`qpos`、`qvel`、`ctrl`、`sensors`（从传感器名到数值的映射）、`com`、`com_vel`、`bodies` 和 `contacts`。

## 速度与扰动

- 工具栏的速度滑块（或运行配置的 `realtime`）设置节奏：`0` 为尽可能快，`1` 为实时，`2` 为 2 倍速，依此类推。
- 视口下方的 **Shove** 按钮可在程序运行时推动刚体（向后、向前、向左、向右），以测试抗扰能力。
- 加载模型前，视口显示地面舞台，并会自动为每个模型取景。双击视口或按 **⌖ Frame** 可重新取景。

## 线协议

服务器通过 TCP 使用以换行分隔的 JSON 通信，每行一个对象（UTF-8）：

⟦CODE 4⟧

内置方法有 `info`、`reset`、`observe`、`step`、`set_ctrl`、`set_state` 和 `apply_force`，以及通过 `CoSimServer.register` 注册的任何方法。由于协议如此精简，只需实现相同的方法就能桥接另一个物理引擎。

> [!NOTE]
> 同步联合仿真是用物理模型验证控制逻辑，并不能证明模型与真实机器人一致。这一方面的测试请对真实硬件使用录制/回放。
