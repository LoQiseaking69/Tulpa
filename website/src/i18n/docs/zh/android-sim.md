# 3D 仿真与联合仿真

Tulpa Field 内置完整的 **MuJoCo** 物理引擎和 3D 查看器。Tulpa 程序通过 `cosim::` 驱动仿真机器人，方式与桌面上的 .RAV IDE 完全相同：相同的协议、相同的 API、相同的程序。

## Sim 标签页

- 从标题（或立方体按钮）**选择模型**：内置的 *cartpole*、*starter_model* 和 *morty* 人形机器人、项目中的任意 MJCF `.xml`，或从文件中**导入**一个。
- **拖动**旋转，**双指**平移，**捏合**缩放，**双击**为模型取景。
- **▶ / ⏸** 以实时速度自由运行物理仿真；**↺** 重置；**✋** 推动机器人（朝远离相机的方向）；**real time / max speed** 设置联合仿真的节奏。
- HUD 显示仿真时间、帧率，以及是否有程序正在驱动模型。

## 三行代码实现联合仿真

⟦CODE 0⟧

当你运行使用 `cosim::` 的程序时，Tulpa Field 会加载其模型，在手机上启动联合仿真服务器，并切换到 Sim 标签页供你观看。

**用哪个模型？** 依次为：程序旁 `ravide.json` 中的 `"model"`（.RAV IDE 工作区可直接使用），否则为程序所在文件夹中的第一个 MJCF `.xml`，否则为 Sim 标签页中已打开的模型。

## 程序能做什么

| 调用 | 效果 |
|------|--------|
| `sim.info()` | 模型、时间步长、执行器（含范围）、关节、传感器、刚体、关键帧 |
| `sim.reset(key)` | 重置到某个关键帧（名称或索引），返回一个观测 |
| `sim.step(ctrl, n)` | 设置控制量，推进 `n` 步，观测 |
| `sim.observe()` | `time qpos qvel ctrl act_force sensors com com_vel root_pos bodies contacts` |
| `sim.set_ctrl(ctrl)` · `sim.set_state(qpos, qvel)` | 写入控制量 / 状态 |
| `sim.apply_force(body, f, torque)` | 对刚体施加外部力和力矩 |
| `sim.plot(name, v)` · `sim.log(text)` | 从仿真器一侧发送实时图表 / 控制台输出 |

## 示例

- **倒立摆小车平衡：** LQR 控制器使杆保持平衡，并在被推后恢复。
- **Morty — 双足行走：** Morty Mk II 是一台 24 执行器的人形机器人，在你的手机上行走。`std/walker` 库规划落脚点、在 ZMP 参考上预观质心、摆动双脚并求解腿部；带重力前馈的关节伺服负责跟踪。停下后它用捕获点保持平衡。运行参数：`20`（秒，行走）、`20 turn`（走弧线）、`20 push`（站立并从推搡中恢复）。该栈还包括物理信息跌倒预测器、FPGA 调速器链路和行为状态机。
- **双足行走，逐步讲解：** 同样的 `std/walker` 算法，无需仿真器，实时绘制 ZMP 参考、质心和摆动脚的曲线。

在 Sim 标签页的 ⓘ 面板中，**New co-sim project for this model** 会创建一个带 `ravide.json` 的项目，以及一个列出模型执行器的初始控制器。

## 改为驱动桌面上的 .RAV IDE

在 **Settings → Co-simulation** 中输入你网络中 .RAV IDE 联合仿真服务器的 `host:port`。之后程序会驱动桌面上的模型，并在 .RAV IDE 的 3D 视图中渲染。
