//! std/rl and std/gym: algorithms learn tasks with known optima, protocols, experiments,
//! checkpoints, deployment, ONNX export (checked in ONNX Runtime when available), the JAX
//! backend (when available) and MuJoCo environments (with --features mujoco).

fn run(src: &str) -> String {
    tulpa::run_captured_in(src, env!("CARGO_MANIFEST_DIR"))
        .unwrap_or_else(|e| panic!("{e}\n--- program ---\n{src}"))
}

/// One-step tasks with known optimal policies: reach a = target(obs) (continuous), and pick the
/// action matching the sign of the observation (discrete).
const TASKS: &str = r#"
import "std/rl"
import "std/gym"
struct Reach {
    obs_dim: int = 2
    act_dim: int = 1
    n_actions: int = 0
    act_space = nil
    o = [0.0, 0.0]
    fn init(self) { self.act_space = gym.Box(low: [-1.0], high: [1.0]) }
    fn reset(self) { self.o = [nn::uniform() * 2.0 - 1.0, nn::uniform() * 2.0 - 1.0]; self.o }
    fn target(self, o) { 0.5 * o[0] - 0.3 * o[1] }
    fn step(self, a) {
        let d = a[0] - self.target(self.o)
        {"obs": self.reset(), "reward": -d * d, "done": true}
    }
}
struct Sign {
    obs_dim: int = 1
    act_dim: int = 0
    n_actions: int = 2
    act_space = nil
    o = [0.0]
    fn init(self) { self.act_space = gym.Discrete(n: 2) }
    fn reset(self) { self.o = [nn::uniform() * 2.0 - 1.0]; self.o }
    fn step(self, a) {
        let good = (a == 1) == (self.o[0] > 0)
        {"obs": self.reset(), "reward": if good { 1.0 } else { 0.0 }, "done": true}
    }
}
"#;

#[test]
fn sac_and_td3_learn_a_continuous_target() {
    let out = run(&format!(
        "{TASKS}
nn::seed(3)
for algo in [\"sac\", \"td3\"] {{
    let agent = rl.make(algo, obs_dim: 2, act_dim: 1, hidden: [32, 32], batch: 32, warmup: 100, lr: 3e-3, gamma: 0.0, seed: 3)
    let env = gym.VecEnv(make: |k| Reach(), n: 1)
    let before = rl.evaluate(agent, env, 50).mean_return
    rl.train(agent, env, steps: 900)
    let after = rl.evaluate(agent, env, 50).mean_return
    print(algo, after > before, after > -0.02)
}}
"
    ));
    assert_eq!(out, "sac true true\ntd3 true true\n", "{out}");
}

#[test]
fn dqn_learns_a_discrete_rule() {
    let out = run(&format!(
        "{TASKS}
nn::seed(4)
let agent = rl.DQN(obs_dim: 1, n_actions: 2, hidden: [32], warmup: 64, batch: 32, eps_decay_steps: 300, target_every: 50, gamma: 0.0, lr: 5e-3)
let env = gym.VecEnv(make: |k| Sign(), n: 2)
rl.train(agent, env, steps: 1200)
let e = rl.evaluate(agent, env, 100)
print(e.mean_return > 0.9, agent.epsilon() < 0.1)
"
    ));
    assert_eq!(out.trim(), "true true", "{out}");
}

#[test]
fn ppo_trains_on_vector_envs_with_per_stream_gae() {
    let out = run(&format!(
        "{TASKS}
nn::seed(5)
let agent = rl.PPO(obs_dim: 2, act_dim: 1, hidden: [32], horizon: 256, epochs: 4, lr: 3e-3)
let env = gym.VecEnv(make: |k| Reach(), n: 4)
let before = rl.evaluate(agent, env, 50).mean_return
let s = rl.train(agent, env, steps: 3072)
let after = rl.evaluate(agent, env, 50).mean_return
print(after > before, s.last_update.update >= 10, s.algo)
"
    ));
    assert_eq!(out.trim(), "true true ppo", "{out}");
}

#[test]
fn replay_buffer_spaces_rewards_curriculum() {
    let out = run(r#"
import "std/rl"
import "std/gym"
nn::seed(1)
let b = rl.ReplayBuffer(capacity: 3)
for k in 0..5 { b.add([k * 1.0], [0.0], k * 1.0, [k + 1.0], k == 4) }
print(b.size(), b.obs, b.terminals)
let s = b.sample(4)
print(s.obs.shape(), s.rewards.shape(), len(s.actions))
let box = gym.Box(low: [-2.0, 0.0], high: [2.0, 10.0])
print(box.scale([-1.0, 1.0]), box.scale([0.0, 0.0]), box.clip([5.0, -1.0]), box.contains(box.sample()))
let d = gym.Discrete(n: 3)
print(d.contains(d.sample()), d.contains(3))
let r = gym.Reward(terms: [["alive", 1.0, |e, i, a| 1.0], ["effort", -0.5, |e, i, a| a[0] * a[0]]])
print(r.eval(nil, 0, [2.0]))
let c = gym.Curriculum(stages: [{"name": "a", "params": {"g": 1}, "until": |s| s.mean_return > 10}, {"name": "b", "params": {"g": 2}}])
print(c.update({"mean_return": 5}), c.params().g, c.update({"mean_return": 11}), c.params().g, c.done())
"#);
    assert_eq!(
        out,
        "3 [[3.0], [4.0], [2.0]] [0.0, 1.0, 0.0]\n[4, 1] [4, 1] 4\n[-2.0, 10.0] [0.0, 5.0] [2.0, 0.0] true\ntrue false\n[-1.0, {\"alive\": 1.0, \"effort\": -2.0}]\nfalse 1 true 2 true\n"
    );
}

#[test]
fn analytic_envs_and_vecenv_autoreset() {
    let out = run(r#"
import "std/gym"
nn::seed(2)
let v = gym.VecEnv(make: |k| gym.CartPoleEnv(max_steps: 5), n: 2)
v.reset_all()
let truncs = 0
let finals = 0
for t in 0..12 {
    let r = v.step([1, 0])
    for i in 0..2 { if r.truncated[i] or r.dones[i] { truncs += 1; if "final_obs" in r.infos[i] { finals += 1 } } }
}
print(truncs > 0, truncs == finals, v.obs_dim, v.n_actions)
let p = gym.PendulumEnv()
let o = p.reset()
let r = p.step([1.0])
print(len(o), r.reward <= 0, r.done)
"#);
    assert_eq!(out, "true true 4 2\n3 true false\n");
}

#[test]
fn experiments_checkpoints_and_deployment() {
    let dir = std::env::temp_dir().join(format!("tulpa_rl_exp_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let out = run(&format!(
        "{TASKS}
let exp = rl.Experiment(name: \"reach\", root: \"{root}\", config: {{\"task\": \"reach\"}}, seed: 9)
let agent = rl.TD3(obs_dim: 2, act_dim: 1, hidden: [16], batch: 16, warmup: 32)
let env = gym.VecEnv(make: |k| Reach(), n: 1)
let s = rl.train(agent, env, steps: 300, experiment: exp, eval_env: env, eval_every: 100, eval_episodes: 3, log_every: 100, checkpoint_every: 150)
let m = exp.metrics()
print(len(m) >= 6, m[0].step, \"eval_return\" in m[1] or \"eval_return\" in m[0])
let pol = rl.load_policy(s.checkpoint, env.act_space)
let o = [0.3, -0.2]
print(abs(pol.action(o)[0] - agent.act(o, true)[0]) < 1e-9, len(pol.action(o)))
",
        root = dir.display()
    ));
    assert_eq!(out, "true 100 true\ntrue 1\n", "{out}");
    for f in [
        "reach/config.json",
        "reach/metrics.jsonl",
        "reach/summary.json",
        "reach/checkpoints/step-150.json",
        "reach/checkpoints/step-300.actor.nn",
    ] {
        assert!(dir.join(f).exists(), "missing {f}");
    }
    let cfg = std::fs::read_to_string(dir.join("reach/config.json")).unwrap();
    assert!(
        cfg.contains("\"seed\":9") && cfg.contains("\"task\":\"reach\""),
        "{cfg}"
    );
}

#[test]
fn seeded_training_is_reproducible() {
    let prog = format!(
        "{TASKS}
nn::seed(21)
let agent = rl.SAC(obs_dim: 2, act_dim: 1, hidden: [16], batch: 16, warmup: 32)
let s = rl.train(agent, gym.VecEnv(make: |k| Reach(), n: 2), steps: 200)
print(agent.act([0.1, 0.2], true), s.last_update.q_loss)
"
    );
    assert_eq!(run(&prog), run(&prog));
}

fn python_has(module: &str) -> bool {
    std::process::Command::new("python3")
        .args(["-c", &format!("import {module}")])
        .output()
        .is_ok_and(|o| o.status.success())
}

#[test]
fn onnx_export_matches_the_policy() {
    let dir = std::env::temp_dir().join(format!("tulpa_rl_onnx_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = run(&format!(
        "{TASKS}
nn::seed(8)
let sac = rl.SAC(obs_dim: 2, act_dim: 1, hidden: [16, 16])
let td3 = rl.TD3(obs_dim: 2, act_dim: 1, hidden: [16, 16])
let dqn = rl.DQN(obs_dim: 1, n_actions: 2, hidden: [8])
sac.export_onnx(\"{d}/sac.onnx\", {{\"act_low\": [-2.0], \"act_high\": [2.0]}})
td3.export_onnx(\"{d}/td3.onnx\")
dqn.export_onnx(\"{d}/dqn.onnx\", {{\"obs_mean\": [0.5], \"obs_std\": [2.0]}})
print(sac.act([0.3, -0.4], true)[0] * 2.0, td3.act([0.3, -0.4])[0], dqn.q.forward(nn::tensor([[(0.7 - 0.5) / 2.0]])).flat())
",
        d = dir.display()
    ));
    for f in ["sac", "td3", "dqn"] {
        let b = std::fs::read(dir.join(format!("{f}.onnx"))).unwrap();
        assert!(
            b.len() > 200 && b.windows(4).any(|w| w == b"Gemm"),
            "{f}.onnx"
        );
    }
    if !(python_has("onnx") && python_has("onnxruntime")) {
        eprintln!("onnx/onnxruntime not installed: skipped the runtime comparison");
        return;
    }
    let py = format!(
        "import onnx, onnxruntime as ort, numpy as np
for f in ['sac', 'td3', 'dqn']: onnx.checker.check_model(onnx.load('{d}/'+f+'.onnx'), full_check=True)
r = lambda f, x: ort.InferenceSession('{d}/'+f+'.onnx').run(None, {{'obs': np.array([x], dtype=np.float32)}})[0][0].tolist()
print(r('sac', [0.3, -0.4])[0], r('td3', [0.3, -0.4])[0], r('dqn', [0.7]))",
        d = dir.display()
    );
    let o = std::process::Command::new("python3")
        .args(["-c", &py])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let ours: Vec<f64> = out
        .replace(['[', ']', ','], " ")
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    let theirs: Vec<f64> = String::from_utf8_lossy(&o.stdout)
        .replace(['[', ']', ','], " ")
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    assert_eq!(ours.len(), theirs.len(), "{out} vs {theirs:?}");
    for (a, b) in ours.iter().zip(&theirs) {
        assert!((a - b).abs() < 1e-4, "tulpa {a} vs onnxruntime {b}");
    }
}

#[test]
fn jax_backend_trains_through_the_same_protocol() {
    if !python_has("jax") {
        eprintln!("jax not installed: skipped");
        return;
    }
    let dir = std::env::temp_dir().join(format!("tulpa_rl_jax_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = run(&format!(
        "{TASKS}
nn::seed(6)
let agent = rl.make(\"td3\", backend: \"jax\", obs_dim: 2, act_dim: 1, hidden: [32, 32], batch: 32, warmup: 64, lr: 3e-3, gamma: 0.0, seed: 6)
let env = gym.VecEnv(make: |k| Reach(), n: 1)
let before = rl.evaluate(agent, env, 30).mean_return
rl.train(agent, env, steps: 600)
let after = rl.evaluate(agent, env, 30).mean_return
print(agent.info.framework, after > before, after > -0.05)
let o = [0.25, -0.5]
agent.save(\"{d}/ck\")
let a1 = agent.act(o, true)[0]
agent.export_onnx(\"{d}/jax.onnx\")
let m = agent.policy_net()
print(abs(m.forward(nn::tensor([o])).flat()[0] - a1) < 1e-4)
agent.close()
",
        d = dir.display()
    ));
    assert_eq!(out, "jax true true\ntrue\n", "{out}");
    assert!(dir.join("ck.jax.pkl").exists());
}

#[test]
fn torch_backend_trains_sac_td3_and_dqn_through_the_same_protocol() {
    if !python_has("torch") {
        eprintln!("torch not installed: skipped");
        return;
    }
    let dir = std::env::temp_dir().join(format!("tulpa_rl_torch_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = run(&format!(
        "{TASKS}
nn::seed(8)
for algo in [\"sac\", \"td3\"] {{
    let agent = rl.make(algo, backend: \"torch\", obs_dim: 2, act_dim: 1, hidden: [32, 32], batch: 32, warmup: 64, lr: 3e-3, gamma: 0.0, seed: 8)
    let env = gym.VecEnv(make: |k| Reach(), n: 1)
    let before = rl.evaluate(agent, env, 30).mean_return
    rl.train(agent, env, steps: 700)
    let after = rl.evaluate(agent, env, 30).mean_return
    let o = [0.25, -0.5]
    let a1 = agent.act(o, true)[0]
    agent.save(\"{d}/\" + algo)
    agent.export_onnx(\"{d}/\" + algo + \".onnx\")
    let raw = agent.policy_net().forward(nn::tensor([o])).flat()[0]
    let deployed = if algo == \"sac\" {{ (exp(2.0 * raw) - 1.0) / (exp(2.0 * raw) + 1.0) }} else {{ raw }}   # SAC deploys tanh(mean)
    print(algo, agent.info.framework, after > before, after > -0.05, abs(deployed - a1) < 1e-4)
    agent.close()
}}
let q = rl.make(\"dqn\", backend: \"torch\", obs_dim: 1, n_actions: 2, hidden: [32], batch: 32, warmup: 64, lr: 3e-3, gamma: 0.0, seed: 8)
let env = gym.VecEnv(make: |k| Sign(), n: 1)
rl.train(q, env, steps: 800)
print(\"dqn\", rl.evaluate(q, env, 40).mean_return > 0.85)
q.close()
",
        d = dir.display()
    ));
    assert_eq!(
        out, "sac torch true true true\ntd3 torch true true true\ndqn true\n",
        "{out}"
    );
    assert!(dir.join("sac.onnx").exists() && dir.join("td3.onnx").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn make_validates_algorithm_and_backend() {
    let e = tulpa::run_captured_in(
        "import \"std/rl\"\nrl.make(\"a2c\")",
        env!("CARGO_MANIFEST_DIR"),
    )
    .unwrap_err();
    assert!(e.contains("unknown algorithm 'a2c'"), "{e}");
    let e = tulpa::run_captured_in(
        "import \"std/rl\"\nrl.make(\"ppo\", backend: \"jax\")",
        env!("CARGO_MANIFEST_DIR"),
    )
    .unwrap_err();
    assert!(e.contains("PPO runs on the nn backend"), "{e}");
}

#[cfg(feature = "mujoco")]
#[test]
fn mujoco_env_randomizes_rewards_and_trains() {
    let out = run(r#"
import "std/rl"
import "std/gym"
nn::seed(11)
fn wrap(a) { atan2(sin(a), cos(a)) }
let env = gym.MujocoEnv(model: "examples/mujoco/pendulum.xml", envs: 3, frame_skip: 10, max_steps: 20,
    obs: |e, i| { let q = e.qpos(i)[0]; [cos(q), sin(q), e.qvel(i)[0] / 8.0] },
    reward: gym.Reward(terms: [["upright", -1.0, |e, i, a| { let d = wrap(e.qpos(i)[0] - PI); d * d }]]),
    randomizer: gym.Randomizer(rules: [{"field": "body_mass", "scale": [0.5, 1.5]}]),
    obs_noise: 0.01, action_delay: 1, reset_key: -1)
let masses = env.sims.map(|s| s.field("body_mass")[1])
print(env.num_envs, env.obs_dim, env.act_dim, len(env.sims), masses[0] != masses[1])
let r = env.step([[1.0], [0.0], [-1.0]])
print(keys(r.infos[0].reward_terms), r.rewards.all(|x| x <= 0))
let agent = rl.SAC(obs_dim: 3, act_dim: 1, hidden: [16], batch: 16, warmup: 32)
let s = rl.train(agent, env, steps: 150)
print(s.episodes >= 6, rl.deploy(agent, env.act_space).action([1.0, 0.0, 0.0])[0] <= 2.0)
let single = gym.MujocoEnv(model: "examples/mujoco/pendulum.xml", envs: 4)
print(len(single.sims), single.obs_dim)
"#);
    assert_eq!(
        out, "3 3 1 3 true\n[\"upright\"] true\ntrue true\n1 2\n",
        "{out}"
    );
}

#[cfg(feature = "mujoco")]
#[test]
fn mjx_env_matches_native_mujoco_and_trains() {
    if !python_has("mujoco.mjx") {
        eprintln!("mujoco-mjx not installed: skipped");
        return;
    }
    let out = run(r#"
import "std/gym"
import "std/rl"
nn::seed(2)
let f = |e, i, a| -e.qpos(i)[0] * e.qpos(i)[0]
let mjx = gym.MjxEnv(model: "examples/mujoco/pendulum.xml", envs: 3, frame_skip: 10, reset_noise: 0.0, max_steps: 8, reward: f)
let nat = gym.MujocoEnv(model: "examples/mujoco/pendulum.xml", envs: 3, frame_skip: 10, reset_noise: 0.0, reset_key: -1, max_steps: 8, reward: f)
mjx.reset_all()
nat.reset_all()
let worst = 0.0
let finals = 0
for t in 0..12 {
    let acts = [[0.8], [-0.4], [0.1]]
    let a = mjx.step(acts)
    let b = nat.step(acts)
    for i in 0..3 {
        worst = max(worst, abs(a.obs[i][0] - b.obs[i][0]) + abs(a.rewards[i] - b.rewards[i]))
        if a.truncated[i] { finals += 1 }
    }
}
print(worst < 1e-4, finals, mjx.obs_dim, mjx.act_space.high)
let s = rl.train(rl.SAC(obs_dim: 2, act_dim: 1, hidden: [8], batch: 16, warmup: 32), mjx, steps: 150)
print(s.episodes >= 3)
mjx.close()
"#);
    assert_eq!(out, "true 3 2 [2.0]\ntrue\n", "{out}");
}

#[cfg(feature = "mujoco")]
#[test]
fn warp_engine_matches_native_mujoco_and_trains() {
    if !python_has("mujoco_warp") {
        eprintln!("mujoco-warp not installed: skipped");
        return;
    }
    let out = run(r#"
import "std/gym"
import "std/rl"
nn::seed(2)
let f = |e, i, a| -e.qpos(i)[0] * e.qpos(i)[0]
let mjx = gym.MjxEnv(engine: "warp", model: "examples/mujoco/pendulum.xml", envs: 3, frame_skip: 10, reset_noise: 0.0, max_steps: 8, reward: f)
let nat = gym.MujocoEnv(model: "examples/mujoco/pendulum.xml", envs: 3, frame_skip: 10, reset_noise: 0.0, reset_key: -1, max_steps: 8, reward: f)
mjx.reset_all()
nat.reset_all()
let worst = 0.0
let finals = 0
for t in 0..12 {
    let acts = [[0.8], [-0.4], [0.1]]
    let a = mjx.step(acts)
    let b = nat.step(acts)
    for i in 0..3 {
        worst = max(worst, abs(a.obs[i][0] - b.obs[i][0]) + abs(a.rewards[i] - b.rewards[i]))
        if a.truncated[i] { finals += 1 }
    }
}
print(worst < 1e-4, finals, mjx.obs_dim, mjx.act_space.high)
let s = rl.train(rl.SAC(obs_dim: 2, act_dim: 1, hidden: [8], batch: 16, warmup: 32), mjx, steps: 150)
print(s.episodes >= 3)
mjx.close()
"#);
    assert_eq!(out, "true 3 2 [2.0]\ntrue\n", "{out}");
}
