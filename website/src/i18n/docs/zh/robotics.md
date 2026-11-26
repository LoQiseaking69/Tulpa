# 用 MuJoCo 进行机器人仿真

Tulpa 以两种方式驱动 [MuJoCo](https://mujoco.org)，背后是同一套 API：

| 后端 | MuJoCo 运行在哪里 | 你得到什么 | 如何获得 |
|---|---|---|---|
| `native` | 在 Tulpa 进程内，通过 MuJoCo 的 C API（`mujoco::`） | 以下全部功能，包括并行环境 | 用 `--features mujoco` 构建 Tulpa |
| `cosim` | 在通过 TCP 连接的联合仿真器中（`cosim::`）：.RAV IDE、Tulpa Field 的设备端服务器、远程机器，或通往其他引擎的桥接 | 步进、观测、重置、状态、力；若服务器支持协议 2（.RAV IDE 2.4+、Tulpa Field），还有字段、快照、雅可比矩阵、质量矩阵、接触、场景和物理选项 | 在 .RAV IDE 下运行（*Run in Simulator*），或设置 `TULPA_COSIM=host:port` |

程序使用 `std/mujoco`，由它选择后端：

⟦CODE 0⟧

同一个程序在两种后端上给出相同的数值。测试套件会检查这一点：在内置的摆上做 PD 保持，两种后端都稳定在 40.4°。

## 构建原生 MuJoCo 支持

⟦CODE 1⟧

构建过程会针对找到的 MuJoCo 头文件编译 `native/mujoco/tulpa_mj.c`，然后链接该库。由于这层适配是针对已安装的头文件编译的，Tulpa 中没有硬编码任何 MuJoCo 结构体布局，因此任何 MuJoCo 3.x 或 4.x 版本都能使用。查找顺序：

1. `$MUJOCO_DIR`（包含 `include/` 和 `lib/` 的发布压缩包或安装前缀）
2. `android/mujoco/<abi>`（Tulpa Field 用 `android/ci/build-mujoco.sh` 构建的版本；桌面目标使用 `host`），这样核心和 Field 的主机测试链接的是同一个 MuJoCo
3. `mujoco` Python 包所在目录（`include/` + `libmujoco.so.*`）

不启用该特性时，`mujoco::available()` 为 `false`，`mujoco::load` 会说明如何启用它。

## `std/mujoco` 参考

**打开：** `mj.open(model, backend: "auto", envs: 1, addr: nil)` 返回一个 `Sim`。`"auto"` 在当前 Tulpa 支持原生后端时使用原生，否则在设置了 `TULPA_COSIM` 时使用 cosim。相对模型路径先从工作目录查找，再从正在运行的程序所在文件夹查找，因此无论程序如何启动，`mj.open("arm.xml")` 都能找到放在程序旁边的模型。

**`Sim`**

| 方法 | 返回 / 作用 |
|---|---|
| `joint(name)`、`actuator(name)`、`sensor(name)`、`body(name)` | 带类型的句柄（出错时列出有效名称） |
| `joint_names() actuator_names() sensor_names() body_names() info()` | 模型结构 |
| `reset(key: nil, env: 0)`、`reset_all(key)` | 重置到某个关键帧（名称或索引）；`-1` 表示模型默认值 |
| `step(n: 1, env: 0)` | 应用已暂存的命令，推进 `n` 步，返回时间 `[s]` |
| `step_all(n)` | 推进每个环境（原生后端使用多线程） |
| `run(duration, controller, every: 1)` | 每隔 `every` 步调用一次 `controller(sim, t)` |
| `time() timestep() observe() qpos() qvel() set_state(qpos, qvel)` | 状态 |
| `snapshot()`、`restore(snap)` | 完整的积分状态，逐位精确 |
| `physics()`、`configure(timestep:, gravity:, wind:, density:, viscosity:, iterations:, tolerance:, integrator:)` | 物理选项，带单位 |
| `jacobian(body: / site:)`、`mass_matrix()`、`inverse_dynamics()`、`contacts()`、`scene()` | 动力学查询 |
| `field(name)`、`set_field(name, values)` | 原始 MuJoCo 数组（`qpos`、`xfrc_applied`、`body_mass`、`geom_friction` 等） |
| `set_mass(body, mass)`、`save(path)` | 模型修改（原生）；派生常量会重新计算 |
| `supports(cap)`、`capabilities()` | 当前后端能做什么 |

**句柄**

- `Joint`：`pos()` 以 `[rad]` 或 `[m]` 为单位，`vel()` 以 `[rad/s]` 或 `[m/s]` 为单位，`range()`，`set(value)`（有限位时检查范围），球关节/自由关节用 `qpos()`。
- `Actuator`：`command(u)` 暂存一条命令，有限位时限制在 `ctrlrange` 内并计入 `saturations`。另有 `commanded()`、`force()`、`range()`。
- `Sensor`：`read()` 对一维传感器返回浮点数，否则返回列表。
- `Body`：`pos()` 以 `[m]` 为单位，`push(force, torque)`（持续施加的外部力和力矩；`push()` 清除它），`jacobian()`。
- `Recorder`：`record({name: value, ...})` 和 `csv(path)`。开启遥测时会流式输出到 .RAV IDE 的图表。

## `mujoco::`（原生模块）

`mujoco::load(path, envs)` 返回一个 `MjSim`，它响应联合仿真器的方法（`info reset observe step set_ctrl set_state apply_force close`），因此 `cosim::` 代码无需修改即可在其上运行。它还增加了：

- `advance(n, env)`：步进但不构建观测。
- `step_all(ctrls, n, threads)`：在并行线程上推进每个环境。结果与串行步进完全一致。
- `get / set / get_all(field)`：原始数组。
- `state / restore / copy_env`、`option / set_option`、`jacobian(kind, name)`、`mass_matrix`、`inverse`。
- `contacts`、`scene`、`id / name`、`joints / actuators / sensors`、`warnings`、`set_const`、`save_xml`。

每个模型有 `envs` 个独立的 `mjData`，共享同一个 `mjModel`。从不同线程推进不同环境是安全的，因为 MuJoCo 在步进时只读取模型。这是并行采样的 CPU 路径。若要在 GPU 上批量仿真，`gym.MjxEnv` 会在 MJX 上运行模型（参见 [rl.md 中的 `gym.MjxEnv`](rl.md)）。

## 联合仿真协议 2

.RAV IDE 的服务器（`tulpa_bridge/cosim_server.py`）和 Tulpa Field 的设备端联合仿真器在原协议基础上增加了这些方法：`capabilities get set state restore option set_option jacobian mass_matrix inverse contacts scene time warnings`。`info` 会报告 `"protocol": 2`。`std/mujoco` 会向服务器询问 `capabilities`，得不到应答时回退到协议 1 子集。

Tulpa Field 以核心自身的 `mujoco::` 代码在其已加载的模型上应答协议 2，因此结果与原生后端完全一致；Field 的测试套件会对它运行 `std/mujoco` 程序并检查这一点。任何引擎只要实现协议 1 的方法就能接入，Genesis 或 Gazebo 的桥接正是这样接入的。

## 编辑器支持（LSP）

`tulpa lsp` 会读取程序加载的模型：以 `.xml`、`.mjcf` 或 `.urdf` 结尾的字符串字面量，相对于文件所在文件夹、项目根目录和工作目录解析。它用这些模型提供：

- **诊断。**
  - 模型中未定义的 `.joint("…")`、`.actuator("…")`、`.sensor("…")`、`.body("…")` 和 `jacobian(site: …)` 名称会被报告，并给出"你是不是想用"的建议。
  - 找不到的模型文件也会被报告。
  - 模型本身的问题同样会被报告：空的关节范围或控制范围、有 `ctrllimited` 却没有 `ctrlrange`，以及驱动不存在关节的执行器。
- **补全。** 在 `.joint("`、`.actuator("`、`.sensor("`、`.body("` 和 `site: "` 中，它会给出模型中的名称，每个都附带类型、范围和目标。
- **悬停。** 名称会显示其关节类型、单位和范围，或其执行器目标、传动比和控制范围，以及它来自模型文件的哪一行。模型路径会显示模型摘要。句柄方法会显示其物理单位：`pos()` 是 `[rad]` 或 `[m]`，`time()` 是 `[s]`，依此类推。
- **跳转到定义。** 从名称跳转到 MJCF 或 URDF 文件中对应的元素。

Tulpa Field 在手机上提供同样的工作区（Sim 标签页 ▸ Robotics）：带有本语言服务器验证结果的模型树、执行器和关节滑块、物理选项、快照、支持 CSV 导出的轨迹录制，以及实验浏览器。

.RAV IDE 增加了 **Robotics** 面板和菜单：
- **Model：** 关节、执行器、传感器、刚体和站点组成的树，外加 **Validate**。
- **Control：** 关节和执行器的滑块。
- **Physics：** 时间步长、重力、积分器和求解器迭代次数。
- **Record：** 支持回放和 CSV 导出的轨迹录制，以及精确快照。
- **Experiments：** `rl.Experiment` 运行记录的浏览器，带指标图表。

## 平台说明

| 平台 | native | cosim |
|---|---|---|
| Linux、macOS、Windows | 是（`--features mujoco`） | 是 |
| Android（Tulpa Field） | 是：`core-mujoco`，在 `android/native` 中默认开启；已在主机和 CI 的模拟器冒烟测试中测试 | 是：设备端联合仿真器，协议 2 |
| iOS | `ios/native` 中可选的 `core-mujoco` 特性，尚未为设备构建 | 是：设备端联合仿真器，或远程联合仿真器 |
| 微控制器 | 否（`mujoco::` 与 `nn::`、`cosim::` 一样仅限主机） | 否 |

像素渲染仍由 IDE 负责：.RAV IDE 使用 MuJoCo 的渲染器，Tulpa Field 使用自己的 GL 视图。`scene()` 导出几何体类型、尺寸、位姿和颜色，因此任何查看器都能绘制当前状态。
