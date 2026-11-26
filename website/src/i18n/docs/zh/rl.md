# 强化学习

`std/rl` 提供学习算法、实验和部署工具。`std/gym` 提供环境：MuJoCo 机器人、向量化环境、奖励编写、域随机化和课程学习。

⟦CODE 0⟧

## 算法

| | 动作 | 说明 |
|---|---|---|
| `rl.PPO` | 连续 | 截断代理目标，按环境流分别计算 GAE，在时间上限处做价值自举 |
| `rl.SAC` | 连续 | tanh 压缩的高斯行动者，带 Polyak 目标的双评论家，自动熵温度 |
| `rl.TD3` | 连续 | 确定性行动者、双评论家、目标策略平滑、延迟的行动者更新 |
| `rl.DQN` | 离散 | 目标网络、Huber 损失、ε-greedy 衰减、Double DQN 目标 |

四者共享同一个智能体协议：`explore`、`act`、`observe`、`ready`、`update`、`save`、`load`、`config`、`policy_net` 和 `export_onnx`。因此 `rl.train`、`rl.evaluate`、检查点和导出对它们都适用。连续动作位于 [-1, 1] 区间，由环境映射到执行器范围。`rl.ReplayBuffer` 是离策略智能体使用的均匀经验回放。

## 训练后端

`rl.make(algo, backend: "nn" | "jax" | "torch", ...)` 选择梯度步在哪里运行：

- **`nn`**（默认）使用 Tulpa 的 `nn::` 自动微分在进程内训练。凡是 Tulpa 能运行的地方都能用。
- **`jax` 和 `torch`** 在一个 Python 工作进程中（`rl_backend.py`，通过 `proc::` 启动，在 stdio 上使用 JSON 行）运行 SAC、TD3 或 DQN，设备由框架选择：CPU、CUDA、Metal 或 TPU。
- **留在 Tulpa 中的部分。** 对于 Python 后端，回放、探索、环境和日志都留在 Tulpa 中。只有网络和优化器位于工作进程里。
- **不变的部分。** `rl.train`、检查点（`<prefix>.jax.pkl` / `.torch.pkl`）和 ONNX 导出的行为与 `nn` 完全相同。导出时会根据工作进程的权重把策略重建为 `nn::MLP`。

两个工作进程都用与原生智能体相同的任务进行测试：JAX 工作进程测试 TD3，PyTorch 工作进程测试 SAC、TD3 和 DQN，包括检查点和 ONNX 导出。每次更新都以 JSON 发送其批次，因此只有在网络很大或使用 GPU 时，Python 后端才可能比 `nn` 快。

## 环境

环境使用一个向量协议：`num_envs`、`obs_dim`、`act_dim` 或 `n_actions`、`reset_all()`，以及返回 `{obs, rewards, dones, truncated, infos}` 的 `step(actions)`。结束的环境会自动重置，回合的最终观测位于 `infos[i].final_obs`，因此时间上限截断能被正确自举。

### `gym.MujocoEnv`

`gym.MujocoEnv` 运行在 `std/mujoco` 之上，原生或联合仿真均可。

**设置**

| 选项 | 含义 |
|---|---|
| `model` | MuJoCo 模型文件 |
| `envs` | 环境数量。原生后端并行推进它们。 |
| `frame_skip` | 每个控制步的物理步数 |
| `max_steps` | 回合长度上限 |

**任务函数**

| 选项 | 含义 |
|---|---|
| `obs` | 观测函数。默认为 `qpos ++ qvel`。 |
| `reward` | 一个 `gym.Reward` 或普通函数 |
| `done` | 终止函数 |
| `on_reset` | 每次重置后调用，用于自定义初始状态 |
| `reset_key`、`reset_noise` | 重置到的关键帧，以及加到初始状态上的噪声 |

**仿真到现实**

| 选项 | 含义 |
|---|---|
| `randomizer` | 每次重置时应用的域随机化（见下文） |
| `obs_noise` | 加到观测上的高斯噪声 |
| `action_noise` | 加到动作上的高斯噪声 |
| `action_delay` | 控制延迟，以控制步计 |
| `curriculum` | 一个 `gym.Curriculum`；其当前阶段的参数以 `env.params` 呈现 |

任务函数可用的辅助函数：`e.qpos(i)`、`e.qvel(i)`、`e.observe(i)`、`e.sensor(i, name)`、`e.body_pos(i, name)`、`e.time(i)`、`e.sim(i)`。

### 奖励、随机化与课程

- **`gym.Reward(terms: [[name, weight, fn(env, i, action)]])`** 对加权项求和，并在 `infos[i].reward_terms` 中报告各项明细。
- **`gym.Randomizer(rules)`** 是域随机化，在每次重置时应用。
  - 规则类型：`{"field": f, "scale": [lo, hi]}`、`{"field": f, "add": [lo, hi]}`、`"same": true`（所有元素使用同一个系数），以及 `{"gravity": [[lo, hi] × 3]}`。
  - `field` 可以是 `std/mujoco` 暴露的任何 MuJoCo 模型数组：质量、惯量、摩擦、阻尼、电枢惯量、执行器增益、传感器噪声等。
  - 每个环境都有自己的模型，因此每个回合看到的物理都不同。
- **`gym.Curriculum(stages: [{name, params, until: fn(stats)}])`** 根据 `rl.train` 期间计算的评估统计推进阶段。

### `gym.MjxEnv`：GPU 批量仿真

`gym.MjxEnv` 在工作进程中，用 [MJX](https://mujoco.readthedocs.io/en/stable/mjx.html) 运行同一个 MJCF 模型，或在设置 `engine: "warp"` 时用 [MuJoCo Warp](https://github.com/google-deepmind/mujoco_warp) 运行。所有环境在一次经过 jit 和 vmap 的 `mjx.step` 中一起推进；若 JAX 找到 GPU 或 TPU 就在其上运行，否则在 CPU 上运行。它与 `gym.MujocoEnv` 有相同的向量环境接口，因此 `rl.train` 和每个智能体都无需修改即可使用它。

⟦CODE 1⟧

| 选项 | 含义 |
|---|---|
| `model` | MJCF 路径。MJX 不读取 URDF，请先转换。 |
| `envs`、`frame_skip`、`max_steps` | 同 `gym.MujocoEnv` |
| `obs`、`reward`、`done` | 任务函数，以 `f(env, i, ...)` 形式调用 |
| `reset_noise`、`seed` | 初始状态噪声及其种子 |
| `engine` | `"mjx"`（JAX，默认）或 `"warp"`（NVIDIA Warp 内核） |
| `device` | 仅限 Warp：`"cuda:0"`、`"cpu"` 等（默认：有 CUDA 时用 CUDA，否则用 CPU） |
| `python` | 安装了 `jax` 和 `mujoco-mjx`，或 `warp-lang` 和 `mujoco-warp` 的解释器（默认 `python3`） |

- **辅助函数。** `e.qpos(i)`、`e.qvel(i)` 和 `e.time(i)`。结束的环境在工作进程中重置，`infos[i].final_obs` 携带最后一次观测，与 `gym.MujocoEnv` 相同。
- **与 `gym.MujocoEnv` 的区别。** 没有域随机化、课程、传感器或刚体辅助函数，也没有观测/动作噪声或延迟。需要这些时请使用 `gym.MujocoEnv`。
- **何时划算。** MJX 是为在加速器上运行大批量而构建的。在 CPU 上，或只有几十个环境时，`gym.MujocoEnv(envs:)` 通常更快。
- **与原生 MuJoCo 对照检查。** 无论哪种引擎，相同的动作都给出与 `gym.MujocoEnv` 相同的状态（在 CPU 上误差约 1e-7），并且 SAC 能在其上训练（已测试）。
- **CPU 上的 Warp。** Warp 在首次使用时编译内核（几十秒，之后会缓存）。它面向 NVIDIA GPU；CPU 路径用于开发和测试。

安装：`pip install jax mujoco-mjx`（NVIDIA GPU 用 `"jax[cuda12]"`），或为 Warp 引擎安装 `pip install warp-lang mujoco-warp`。

### 其他环境

- **`gym.VecEnv(make: fn(k), n)`** 把任意单个环境（`reset()` / `step(action)`）向量化。
- **`gym.PendulumEnv`**（摆起，连续）和 **`gym.CartPoleEnv`**（平衡，离散）是解析模型，因此无需 MuJoCo 即可运行。它们适合快速检查设置和比较算法。

## 实验

`rl.train(agent, env, steps, experiment, eval_env, eval_every, eval_episodes, checkpoint_every, updates_per_step, curriculum, log_every, on_eval, success)` 运行整个循环：探索、回放或采样、更新、评估、课程和检查点。它返回一份摘要。

`rl.Experiment(name, root: "runs", config, seed)` 为每次运行提供一个目录：

⟦CODE 2⟧

- **可复现性。** 种子驱动 `nn::seed`，它是 std/rl 和 std/gym 中所有随机数的来源，因此种子和代码相同的运行可以完全复现（已测试）。
- **实时图表。** 开启 .RAV IDE 遥测时，每个数值指标也会实时绘图。
- **评估。** `rl.evaluate(agent, env, episodes)` 返回回报的均值和标准差、平均回合长度以及成功率。

## 部署与仿真到现实

- **在 Tulpa 中。** `rl.deploy(agent, act_space)` 和 `rl.load_policy(checkpoint_prefix, act_space)` 给出一个 `Policy`，其 `action(obs)` 以执行器单位返回确定性动作，供机器人程序、`std/link` 节点或 Tulpa Field 使用。
- **ONNX。** `agent.export_onnx(path, {obs_mean, obs_std, act_low, act_high})` 写出部署策略的 ONNX 模型（IR 8，opset 13），包含观测归一化、SAC 的 tanh 压缩和动作缩放。它可在 ONNX Runtime、TensorRT、ROS 2 节点和移动端运行时中运行。导出的模型用 `onnx.checker` 检查，其输出与 Tulpa 在 float32 精度上一致（已在 ONNX Runtime 中测试）。
- **为迁移而训练。** 使用随机化物理、观测和动作噪声以及延迟（`action_delay`）进行训练，避免策略过拟合某一个仿真器。

## 不包括

- **端到端 JAX 训练。** 使用 `gym.MjxEnv` 时，奖励和观测函数在 Tulpa 中运行，每一步的状态都要跨越进程边界，因此仿真是批量的，但训练循环并未融合为一个 JAX 程序。
- **更多算法和特性。** 暂不支持优先经验回放、循环策略或图像观测。
- **ONNX 导入。** 只支持导出：在别处训练的模型无法加载回来。
