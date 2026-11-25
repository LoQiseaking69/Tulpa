# 机群运维与 ROS 2

`std/fleet` 是基于 Tulpa Link 的机群运维中的机器人端。`std/ros2` 将 Tulpa 桥接到现有的 ROS 2 系统。两者都让控制和遥测远离任何区块链：机器人从不需要等待区块链。

## `std/fleet`

⟦CODE 0⟧

⟦CODE 1⟧

[`examples/fleet_ops`](../examples/fleet_ops/main.rav) 在仿真网络上运行以上全部内容。

### 命令

命令是一个 kind 为 `command`、由操作员密钥签名的 [DePIN 信封](depin.md#envelopes)：

⟦CODE 2⟧

满足以下任一条件时，代理会拒绝命令：

- 签名无效，或签名者不是已配置的操作员
- 命令是发给另一台机器人的
- `seq` 不大于该操作员的上一条（重放保护）
- 已过期（墙钟时间，以毫秒计；`Console.ttl` 默认为 5 秒）
- 操作员既没有与命令同名的能力，也没有 `*`

每个决定都会写入 `agent.log`：时间、操作员、命令、结果和原因。

### 紧急停止与失效安全

- **停止。** 来自**任何**已配置操作员的 `estop` 都会被接受，无论其能力如何。停止所需的权限绝不能多于发现危险所需的权限。
- **锁存。** 停止状态会被锁存。每次停止时 `on_estop(reason)` 运行一次。停止期间，除 `estop.clear` 外的所有命令都会被拒绝。
- **解除。** 解除需要 `estop.clear` 能力。
- **失去监督。** 如果在 `failsafe_after` 时间内没有收到 `/fleet/heartbeat`，`agent.tick()` 会让机器人停止。停止状态保持锁存，直到操作员解除。
- **硬件优先。** `on_estop` 是让硬件进入安全状态的地方：关闭驱动、施加制动。再结合针对本地信号的 `always` 包络，机器人也能根据自身测量独立停止，无需网络参与。参见[证明安全性](safety.md)。

代理每隔 `status_period` 在 `/fleet/<robot>/status` 上发布 `{robot, stopped, reason, t}`。

## `std/ros2`

⟦CODE 3⟧

Tulpa Link 仍是原生中间件。ROS 2 是边缘处的适配器：

- 桥接程序是 `stdlib/ros2_bridge.py`。它通过 `proc::` 进程以 JSON 行与 Tulpa 通信，因此进程策略同样适用。
- 它使用 `rosidl_runtime_py` 转换消息，因此所有已安装的消息和服务类型都无需生成代码即可使用。
- 它需要已加载的 ROS 2 环境（Humble、Jazzy 或 Rolling）。
- `command:` 可替换桥接进程。测试套件使用一个使用相同协议的替身。

| 请求 | 事件 |
|---|---|
| `{op: "subscribe", topic, type, depth}` | `{ev: "msg", topic, msg}` |
| `{op: "publish", topic, type, msg}` | |
| `{op: "call", service, type, request, id}` | `{ev: "reply", id, response}` |
| `{op: "shutdown"}` | 启动时 `{ev: "ready", distro}`，`{ev: "error", error}` |

## MuJoCo

机群和 DePIN 程序可以在同一进程中对着仿真机器人运行。参见[用 MuJoCo 进行机器人仿真](robotics.md)和[仿真](simulation.md)。
