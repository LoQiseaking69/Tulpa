# Reinforcement learning

`std/rl` has the learning algorithms, experiments and deployment tools. `std/gym` has the
environments: MuJoCo robots, vectorised environments, reward authoring, domain randomisation and
curricula.

```tulpa
import "std/rl"
import "std/gym"

let env = gym.MujocoEnv(model: "hopper.xml", envs: 8, frame_skip: 4, max_steps: 1000,
    reward: gym.Reward(terms: [
        ["forward",  1.0,   |e, i, a| e.qvel(i)[0]],
        ["alive",    1.0,   |e, i, a| 1.0],
        ["effort",  -0.001, |e, i, a| sum(a.map(|x| x * x))],
    ]),
    done: |e, i| e.qpos(i)[1] < 0.7,
    randomizer: gym.Randomizer(rules: [{"field": "body_mass", "scale": [0.8, 1.2]},
                                       {"field": "geom_friction", "scale": [0.6, 1.4]}]),
    obs_noise: 0.01, action_delay: 1)

let agent = rl.make("sac", obs_dim: env.obs_dim, act_dim: env.act_dim)           # backend: "nn"
let exp = rl.Experiment(name: "hopper-sac", config: agent.config(), seed: 1)
let result = rl.train(agent, env, steps: 1000000, experiment: exp,
                      eval_env: gym.MujocoEnv(model: "hopper.xml"), checkpoint_every: 100000)
agent.export_onnx(exp.dir + "/policy.onnx", {"act_low": env.act_space.low, "act_high": env.act_space.high})
```

## Algorithms

| | Actions | Notes |
|---|---|---|
| `rl.PPO` | continuous | Clipped surrogate objective, GAE computed per environment stream, value bootstrap at time limits |
| `rl.SAC` | continuous | Tanh-squashed Gaussian actor, twin critics with Polyak targets, automatic entropy temperature |
| `rl.TD3` | continuous | Deterministic actor, twin critics, target policy smoothing, delayed actor updates |
| `rl.DQN` | discrete | Target network, Huber loss, ε-greedy decay, Double DQN targets |

All four share one agent protocol: `explore`, `act`, `observe`, `ready`, `update`, `save`,
`load`, `config`, `policy_net` and `export_onnx`. That's why `rl.train`, `rl.evaluate`,
checkpoints and export work with any of them. Continuous actions live in [-1, 1], and
environments map them onto actuator ranges. `rl.ReplayBuffer` is the uniform experience replay
the off-policy agents use.

## Training backends

`rl.make(algo, backend: "nn" | "jax" | "torch", ...)` picks where the gradient steps run:

- **`nn`** (the default) trains in-process with Tulpa's `nn::` autodiff. It runs everywhere
  Tulpa does.
- **`jax` and `torch`** run SAC, TD3 or DQN in a Python worker (`rl_backend.py`, started through
  `proc::`, JSON lines over stdio), on whatever device the framework selects: CPU, CUDA, Metal or
  TPU.
- **What stays in Tulpa.** For the Python backends, replay, exploration, environments and
  logging stay in Tulpa. Only the networks and optimisers live in the worker.
- **Unchanged.** `rl.train`, checkpoints (`<prefix>.jax.pkl` / `.torch.pkl`) and ONNX export
  work exactly as with `nn`. Export rebuilds the policy as an `nn::MLP` from the worker's
  weights.

Both workers are tested against the same tasks as the native agents: the JAX worker with TD3,
the PyTorch worker with SAC, TD3 and DQN, including checkpoints and ONNX export. Each update
sends its batch as JSON, so expect the Python backends to beat `nn` only with large networks or
GPUs.

## Environments

The environments speak a vector protocol: `num_envs`, `obs_dim`, `act_dim` or `n_actions`,
`reset_all()`, and `step(actions)`, which returns `{obs, rewards, dones, truncated, infos}`.
Finished environments reset automatically, and an episode's final observation is in
`infos[i].final_obs`, so time-limit truncation is bootstrapped correctly.

### `gym.MujocoEnv`

`gym.MujocoEnv` runs on `std/mujoco`, native or co-simulated.

**Setup**

| Option | Meaning |
|---|---|
| `model` | The MuJoCo model file |
| `envs` | Number of environments. The native backend steps them in parallel. |
| `frame_skip` | Physics steps per control step |
| `max_steps` | Episode length limit |

**Task functions**

| Option | Meaning |
|---|---|
| `obs` | Observation function. Defaults to `qpos ++ qvel`. |
| `reward` | A `gym.Reward` or a plain function |
| `done` | Termination function |
| `on_reset` | Called after each reset, for custom initial states |
| `reset_key`, `reset_noise` | Keyframe to reset to, and noise added to the initial state |

**Sim-to-real**

| Option | Meaning |
|---|---|
| `randomizer` | Domain randomisation applied at every reset (see below) |
| `obs_noise` | Gaussian noise added to observations |
| `action_noise` | Gaussian noise added to actions |
| `action_delay` | Control latency, in control steps |
| `curriculum` | A `gym.Curriculum`; its current stage's params appear as `env.params` |

Helpers for task functions: `e.qpos(i)`, `e.qvel(i)`, `e.observe(i)`, `e.sensor(i, name)`,
`e.body_pos(i, name)`, `e.time(i)`, `e.sim(i)`.

### Rewards, randomisation and curricula

- **`gym.Reward(terms: [[name, weight, fn(env, i, action)]])`** sums weighted terms and reports
  the breakdown in `infos[i].reward_terms`.
- **`gym.Randomizer(rules)`** is the domain randomisation, applied at every reset.
  - Rule types: `{"field": f, "scale": [lo, hi]}`, `{"field": f, "add": [lo, hi]}`,
    `"same": true` (one factor for every element), and `{"gravity": [[lo, hi] × 3]}`.
  - `field` is any MuJoCo model array `std/mujoco` exposes: masses, inertias, friction, damping,
    armature, actuator gains, sensor noise and so on.
  - Every environment gets its own model, so each episode sees different physics.
- **`gym.Curriculum(stages: [{name, params, until: fn(stats)}])`** advances from the
  evaluation statistics computed during `rl.train`.

### `gym.MjxEnv`: GPU-batched simulation

`gym.MjxEnv` runs the same MJCF model on [MJX](https://mujoco.readthedocs.io/en/stable/mjx.html)
or, with `engine: "warp"`, on [MuJoCo Warp](https://github.com/google-deepmind/mujoco_warp), in a
worker process. All environments step together in one jitted, vmapped `mjx.step`, on a
GPU or TPU if JAX finds one, otherwise on the CPU. It has the same vector-environment interface
as `gym.MujocoEnv`, so `rl.train` and every agent work with it unchanged.

```tulpa
let env = gym.MjxEnv(model: "humanoid.xml", envs: 1024, frame_skip: 5, max_steps: 1000,
                     reward: |e, i, a| e.qvel(i)[0], done: |e, i| e.qpos(i)[2] < 0.8)
print(env.device)          // e.g. "cuda:0" or "cpu"
let s = rl.train(rl.SAC(obs_dim: env.obs_dim, act_dim: env.act_dim), env, steps: 1_000_000)
env.close()
```

| Option | Meaning |
|---|---|
| `model` | MJCF path. MJX doesn't read URDF, so convert first. |
| `envs`, `frame_skip`, `max_steps` | As for `gym.MujocoEnv` |
| `obs`, `reward`, `done` | Task functions, called as `f(env, i, ...)` |
| `reset_noise`, `seed` | Initial-state noise and its seed |
| `engine` | `"mjx"` (JAX, the default) or `"warp"` (NVIDIA Warp kernels) |
| `device` | Warp only: `"cuda:0"`, `"cpu"`, ... (default: CUDA when present, else the CPU) |
| `python` | Interpreter with `jax` and `mujoco-mjx`, or `warp-lang` and `mujoco-warp`, installed (default `python3`) |

- **Helpers.** `e.qpos(i)`, `e.qvel(i)` and `e.time(i)`. Finished environments are reset in the
  worker, and `infos[i].final_obs` carries the last observation, as with `gym.MujocoEnv`.
- **Differences from `gym.MujocoEnv`.** No domain randomisation, curriculum, sensor or body
  helpers, and no observation/action noise or delay. Use `gym.MujocoEnv` when you need those.
- **When it pays off.** MJX is built for large batches on an accelerator. On the CPU, or with a
  few dozen environments, `gym.MujocoEnv(envs:)` is usually faster.
- **Checked against native MuJoCo.** With either engine, the same actions give the same states
  as `gym.MujocoEnv` (to about 1e-7 on the CPU), and SAC trains on it (tested).
- **Warp on the CPU.** Warp compiles its kernels on first use (tens of seconds, cached after
  that). It's meant for NVIDIA GPUs; the CPU path is for development and tests.

Setup: `pip install jax mujoco-mjx` (or `"jax[cuda12]"` for NVIDIA GPUs), or
`pip install warp-lang mujoco-warp` for the Warp engine.

### Other environments

- **`gym.VecEnv(make: fn(k), n)`** vectorises any single environment
  (`reset()` / `step(action)`).
- **`gym.PendulumEnv`** (swing-up, continuous) and **`gym.CartPoleEnv`** (balance, discrete) are
  analytic, so they run without MuJoCo. They're quick for checking a setup and comparing
  algorithms.

## Experiments

`rl.train(agent, env, steps, experiment, eval_env, eval_every, eval_episodes,
checkpoint_every, updates_per_step, curriculum, log_every, on_eval, success)` runs the loop:
exploration, replay or rollouts, updates, evaluation, curriculum and checkpoints. It returns a
summary.

`rl.Experiment(name, root: "runs", config, seed)` gives each run a directory:

```
runs/<name>/config.json          hyperparameters + seed
            metrics.jsonl        one row per log/eval (losses, returns, alpha, curriculum stage)
            checkpoints/step-N.* weights + agent description
            summary.json
```

- **Reproducibility.** The seed drives `nn::seed`, which is the source of every random number
  in std/rl and std/gym, so a run with the same seed and code reproduces exactly (tested).
- **Live plots.** With .RAV IDE telemetry on, every numeric metric is also plotted live.
- **Evaluation.** `rl.evaluate(agent, env, episodes)` returns mean and standard deviation of the
  return, mean episode length, and success rate.

## Deployment and sim-to-real

- **In Tulpa.** `rl.deploy(agent, act_space)` and `rl.load_policy(checkpoint_prefix, act_space)`
  give a `Policy` whose `action(obs)` returns deterministic actions in actuator units, for the
  robot program, a `std/link` node or Tulpa Field.
- **ONNX.** `agent.export_onnx(path, {obs_mean, obs_std, act_low, act_high})` writes an ONNX
  model (IR 8, opset 13) of the deployed policy, including observation normalisation, SAC's tanh
  squashing and action scaling. It runs in ONNX Runtime, TensorRT, ROS 2 nodes and mobile
  runtimes. The exported model is checked with `onnx.checker`, and its outputs match Tulpa's to
  float32 precision (tested in ONNX Runtime).
- **Training for transfer.** Train with randomised physics, observation and action noise, and
  latency (`action_delay`), so the policy doesn't overfit one simulator.

## Not included

- **End-to-end JAX training.** With `gym.MjxEnv`, reward and observation functions run in Tulpa
  and each step's states cross the process boundary, so the simulation is batched but the
  training loop isn't fused into one JAX program.
- **More algorithms and features.** No prioritised replay, recurrent policies, or image
  observations yet.
- **ONNX import.** Export only: models trained elsewhere can't be loaded back.
