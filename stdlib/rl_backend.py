"""Tulpa RL training backend worker (JAX or PyTorch), and batched MJX / MuJoCo Warp simulation.

Tulpa's std/rl drives this process over JSON lines on stdin/stdout (rl.Remote). The experience
replay, environments, exploration schedule and experiment logging stay in Tulpa; this worker
holds the networks and optimisers and performs the gradient updates, on whatever device the
framework picks (CPU, CUDA, Metal, TPU).

Requests: {"op": "init", "algo": "sac"|"td3"|"dqn", "config": {...}, "seed": n}
          {"op": "act", "obs": [...], "deterministic": bool}
          {"op": "update", "batch": {"obs", "actions", "rewards", "next_obs", "terminals"}}
          {"op": "weights"}            -> policy network layers [[W, b], ...] (for ONNX export)
          {"op": "save"|"load", "path": p}   (pickle: load only checkpoints you wrote)
          {"op": "info"}
          {"op": "mjx_init", "model": path, "envs": n, "frame_skip": k, "seed": s, "reset_noise": x,
           "engine": "mjx" | "warp", "device": "cuda:0" | "cpu" (warp; default: CUDA if present)}
          {"op": "mjx_reset", "indices": [i, ...]}   (all environments when omitted)
          {"op": "mjx_step", "ctrl": [[...] * envs]}  -> batched qpos/qvel/time after k steps
Each request gets one JSON reply line; errors come back as {"error": "..."}.

The mjx_* ops batch environments with MuJoCo XLA (MJX): every environment is stepped in one
vmapped, jit-compiled call on JAX's default device (GPU/TPU when present, else CPU). With
"engine": "warp" (worker started as `rl_backend.py warp`) they run on MuJoCo Warp instead.
"""
import json
import os
import pickle
import sys

import numpy as np

BACKEND = sys.argv[1] if len(sys.argv) > 1 else "jax"


# ===================================================================== JAX

def jax_backend():
    import jax
    import jax.numpy as jnp

    def init_mlp(key, sizes):
        params = []
        for i, (m, n) in enumerate(zip(sizes[:-1], sizes[1:])):
            key, k = jax.random.split(key)
            scale = np.sqrt(2.0 / m) if i < len(sizes) - 2 else 0.01
            params.append([jax.random.normal(k, (m, n)) * scale, jnp.zeros((n,))])
        return params

    def mlp(params, x, out=None):
        for i, (w, b) in enumerate(params):
            x = x @ w + b
            if i < len(params) - 1:
                x = jax.nn.relu(x)
        return jnp.tanh(x) if out == "tanh" else x

    def adam_init(p):
        z = jax.tree_util.tree_map(jnp.zeros_like, p)
        return {"m": z, "v": z, "t": 0}

    def adam_step(p, g, s, lr, b1=0.9, b2=0.999, eps=1e-8):
        t = s["t"] + 1
        m = jax.tree_util.tree_map(lambda m, g: b1 * m + (1 - b1) * g, s["m"], g)
        v = jax.tree_util.tree_map(lambda v, g: b2 * v + (1 - b2) * g * g, s["v"], g)
        p = jax.tree_util.tree_map(
            lambda p, m, v: p - lr * (m / (1 - b1 ** t)) / (jnp.sqrt(v / (1 - b2 ** t)) + eps), p, m, v)
        return p, {"m": m, "v": v, "t": t}

    def polyak(t, s, tau):
        return jax.tree_util.tree_map(lambda a, b: (1 - tau) * a + tau * b, t, s)

    class Agent:
        def __init__(self, algo, c, seed):
            self.algo, self.c = algo, c
            self.key = jax.random.PRNGKey(seed)
            h = c.get("hidden", [256, 256])
            o = c["obs_dim"]
            self.lr = c.get("lr", 3e-4)
            self.gamma = c.get("gamma", 0.99)
            self.tau = c.get("tau", 0.005)
            self.updates = 0
            k = self.split
            if algo == "dqn":
                n = c["n_actions"]
                self.p = {"q": init_mlp(k(), [o] + h + [n])}
                self.p["qt"] = self.p["q"]
                self.opt = adam_init(self.p["q"])
                self._build_dqn()
                return
            a = c["act_dim"]
            self.a = a
            q = [o + a] + h + [1]
            self.p = {"q1": init_mlp(k(), q), "q2": init_mlp(k(), q)}
            self.p["q1t"], self.p["q2t"] = self.p["q1"], self.p["q2"]
            if algo == "sac":
                self.p["pi"] = init_mlp(k(), [o] + h + [2 * a])
                self.p["log_alpha"] = jnp.log(jnp.array(c.get("init_alpha", 0.2)))
                self.opt_a = adam_init(self.p["log_alpha"])
            else:
                self.p["pi"] = init_mlp(k(), [o] + h + [a])
                self.p["pit"] = self.p["pi"]
            self.opt_pi = adam_init(self.p["pi"])
            self.opt_q = adam_init([self.p["q1"], self.p["q2"]])
            self._build_ac()

        def split(self):
            self.key, k = jax.random.split(self.key)
            return k

        # --------------------------------------------------------- SAC / TD3
        def _build_ac(self):
            a, gamma, algo = self.a, self.gamma, self.algo

            def pi_sample(pi, obs, key):
                out = mlp(pi, obs)
                mu, log_std = out[:, :a], jnp.clip(out[:, a:], -20.0, 2.0)
                eps = jax.random.normal(key, mu.shape)
                act = jnp.tanh(mu + jnp.exp(log_std) * eps)
                logp = (-0.5 * eps ** 2 - log_std - 0.5 * np.log(2 * np.pi)).sum(1) \
                    - jnp.log(1 - act ** 2 + 1e-6).sum(1)
                return act, logp

            def q(p, obs, act):
                x = jnp.concatenate([obs, act], 1)
                return mlp(p, x)[:, 0]

            def critic_loss(qs, p, b, key):
                if algo == "sac":
                    a2, lp2 = pi_sample(p["pi"], b["next_obs"], key)
                    tq = jnp.minimum(q(p["q1t"], b["next_obs"], a2), q(p["q2t"], b["next_obs"], a2)) \
                        - jnp.exp(p["log_alpha"]) * lp2
                else:
                    noise = jnp.clip(jax.random.normal(key, (b["obs"].shape[0], a)) * self.c.get("target_noise", 0.2),
                                     -self.c.get("noise_clip", 0.5), self.c.get("noise_clip", 0.5))
                    a2 = jnp.clip(mlp(p["pit"], b["next_obs"], "tanh") + noise, -1, 1)
                    tq = jnp.minimum(q(p["q1t"], b["next_obs"], a2), q(p["q2t"], b["next_obs"], a2))
                y = jax.lax.stop_gradient(b["rewards"] + gamma * (1 - b["terminals"]) * tq)
                return ((q(qs[0], b["obs"], b["actions"]) - y) ** 2).mean() + \
                    ((q(qs[1], b["obs"], b["actions"]) - y) ** 2).mean()

            def actor_loss(pi, p, b, key):
                if algo == "sac":
                    act, lp = pi_sample(pi, b["obs"], key)
                    qa = jnp.minimum(q(p["q1"], b["obs"], act), q(p["q2"], b["obs"], act))
                    return (jnp.exp(p["log_alpha"]) * lp - qa).mean(), lp
                act = mlp(pi, b["obs"], "tanh")
                return -q(p["q1"], b["obs"], act).mean(), jnp.zeros(())

            self._critic = jax.jit(jax.value_and_grad(critic_loss))
            self._actor = jax.jit(jax.value_and_grad(actor_loss, has_aux=True))
            # J(α) = -α (log π + H̄) with target entropy H̄ = -act_dim
            self._alpha = jax.jit(jax.value_and_grad(lambda la, lp: -(la * (lp - a)).mean()))
            self._pi_sample = jax.jit(pi_sample)
            self._mlp_tanh = jax.jit(lambda p, x: mlp(p, x, "tanh"))
            self._mlp = jax.jit(mlp)

        def act(self, obs, deterministic):
            x = jnp.asarray([obs], dtype=jnp.float32)
            if self.algo == "dqn":
                return int(jnp.argmax(self._q(self.p["q"], x)[0]))
            if self.algo == "td3":
                return np.asarray(self._mlp_tanh(self.p["pi"], x))[0].tolist()
            if deterministic:
                return np.tanh(np.asarray(self._mlp(self.p["pi"], x))[0, :self.a]).tolist()
            act, _ = self._pi_sample(self.p["pi"], x, self.split())
            return np.asarray(act)[0].tolist()

        def update(self, b):
            b = {k: jnp.asarray(v, dtype=jnp.float32) for k, v in b.items()}
            for k in ("rewards", "terminals"):
                b[k] = b[k].reshape(-1)
            if self.algo == "dqn":
                return self._update_dqn(b)
            p = self.p
            lq, gq = self._critic([p["q1"], p["q2"]], p, b, self.split())
            (p["q1"], p["q2"]), self.opt_q = adam_step([p["q1"], p["q2"]], gq, self.opt_q, self.lr)
            self.updates += 1
            out = {"updates": self.updates, "q_loss": float(lq)}
            if self.algo == "sac" or self.updates % self.c.get("policy_delay", 2) == 0:
                (la, lp), gpi = self._actor(p["pi"], p, b, self.split())
                p["pi"], self.opt_pi = adam_step(p["pi"], gpi, self.opt_pi, self.lr)
                out["pi_loss"] = float(la)
                if self.algo == "sac":
                    lal, gal = self._alpha(p["log_alpha"], jax.lax.stop_gradient(lp))
                    p["log_alpha"], self.opt_a = adam_step(p["log_alpha"], gal, self.opt_a, self.lr)
                    out["alpha"] = float(jnp.exp(p["log_alpha"]))
                    out["entropy"] = float(-lp.mean())
                else:
                    p["pit"] = polyak(p["pit"], p["pi"], self.tau)
                p["q1t"] = polyak(p["q1t"], p["q1"], self.tau)
                p["q2t"] = polyak(p["q2t"], p["q2"], self.tau)
            return out

        # --------------------------------------------------------- DQN
        def _build_dqn(self):
            gamma = self.gamma
            double = self.c.get("double", True)

            def loss(qp, qt, b):
                qs = mlp(qp, b["obs"])
                qsa = jnp.take_along_axis(qs, b["actions"].astype(jnp.int32).reshape(-1, 1), 1)[:, 0]
                qn = mlp(qt, b["next_obs"])
                if double:
                    best = jnp.take_along_axis(qn, jnp.argmax(mlp(qp, b["next_obs"]), 1).reshape(-1, 1), 1)[:, 0]
                else:
                    best = qn.max(1)
                y = jax.lax.stop_gradient(b["rewards"] + gamma * (1 - b["terminals"]) * best)
                d = jnp.abs(qsa - y)
                qd = jnp.minimum(d, 1.0)
                return (0.5 * qd ** 2 + d - qd).mean()

            self._dqn = jax.jit(jax.value_and_grad(loss))
            self._q = jax.jit(mlp)

        def _update_dqn(self, b):
            l, g = self._dqn(self.p["q"], self.p["qt"], b)
            self.p["q"], self.opt = adam_step(self.p["q"], g, self.opt, self.lr)
            self.updates += 1
            if self.updates % self.c.get("target_every", 500) == 0:
                self.p["qt"] = self.p["q"]
            return {"updates": self.updates, "q_loss": float(l)}

        def weights(self):
            net = self.p["q"] if self.algo == "dqn" else self.p["pi"]
            return [[np.asarray(w).tolist(), np.asarray(bb).tolist()] for w, bb in net]

        def state(self):
            return jax.tree_util.tree_map(np.asarray, self.p)

        def set_state(self, s):
            self.p = jax.tree_util.tree_map(jnp.asarray, s)

    return Agent, {"framework": "jax", "version": jax.__version__, "device": str(jax.devices()[0])}


# ===================================================================== PyTorch

def torch_backend():
    import torch
    import torch.nn as tnn

    dev = torch.device("cuda" if torch.cuda.is_available() else "mps" if getattr(torch.backends, "mps", None) and torch.backends.mps.is_available() else "cpu")

    def mlp(sizes, out=None):
        layers = []
        for i, (m, n) in enumerate(zip(sizes[:-1], sizes[1:])):
            layers.append(tnn.Linear(m, n))
            if i < len(sizes) - 2:
                layers.append(tnn.ReLU())
        if out == "tanh":
            layers.append(tnn.Tanh())
        return tnn.Sequential(*layers).to(dev)

    def polyak(t, s, tau):
        with torch.no_grad():
            for a, b in zip(t.parameters(), s.parameters()):
                a.mul_(1 - tau).add_(tau * b)

    class Agent:
        def __init__(self, algo, c, seed):
            torch.manual_seed(seed)
            self.algo, self.c = algo, c
            h, o = c.get("hidden", [256, 256]), c["obs_dim"]
            self.gamma, self.tau, lr = c.get("gamma", 0.99), c.get("tau", 0.005), c.get("lr", 3e-4)
            self.updates = 0
            if algo == "dqn":
                self.q = mlp([o] + h + [c["n_actions"]])
                self.qt = mlp([o] + h + [c["n_actions"]])
                self.qt.load_state_dict(self.q.state_dict())
                self.opt = torch.optim.Adam(self.q.parameters(), lr)
                return
            a = self.a = c["act_dim"]
            self.q1, self.q2 = mlp([o + a] + h + [1]), mlp([o + a] + h + [1])
            self.q1t, self.q2t = mlp([o + a] + h + [1]), mlp([o + a] + h + [1])
            self.q1t.load_state_dict(self.q1.state_dict())
            self.q2t.load_state_dict(self.q2.state_dict())
            self.opt_q = torch.optim.Adam(list(self.q1.parameters()) + list(self.q2.parameters()), lr)
            if algo == "sac":
                self.pi = mlp([o] + h + [2 * a])
                self.log_alpha = torch.tensor(np.log(c.get("init_alpha", 0.2)), requires_grad=True, device=dev)
                self.opt_a = torch.optim.Adam([self.log_alpha], lr)
            else:
                self.pi = mlp([o] + h + [a], "tanh")
                self.pit = mlp([o] + h + [a], "tanh")
                self.pit.load_state_dict(self.pi.state_dict())
            self.opt_pi = torch.optim.Adam(self.pi.parameters(), lr)

        def _sample(self, obs):
            out = self.pi(obs)
            mu, log_std = out[:, :self.a], out[:, self.a:].clamp(-20, 2)
            eps = torch.randn_like(mu)
            act = torch.tanh(mu + log_std.exp() * eps)
            logp = (-0.5 * eps ** 2 - log_std - 0.5 * np.log(2 * np.pi)).sum(1) - torch.log(1 - act ** 2 + 1e-6).sum(1)
            return act, logp

        def _q(self, net, o, a):
            return net(torch.cat([o, a], 1))[:, 0]

        @torch.no_grad()
        def act(self, obs, deterministic):
            x = torch.tensor([obs], dtype=torch.float32, device=dev)
            if self.algo == "dqn":
                return int(self.q(x).argmax(1)[0])
            if self.algo == "td3":
                return self.pi(x)[0].cpu().tolist()
            if deterministic:
                return torch.tanh(self.pi(x)[0, :self.a]).cpu().tolist()
            return self._sample(x)[0][0].cpu().tolist()

        def update(self, b):
            t = {k: torch.tensor(v, dtype=torch.float32, device=dev) for k, v in b.items()}
            r, d = t["rewards"].reshape(-1), t["terminals"].reshape(-1)
            self.updates += 1
            if self.algo == "dqn":
                qsa = self.q(t["obs"]).gather(1, t["actions"].long().reshape(-1, 1))[:, 0]
                with torch.no_grad():
                    qn = self.qt(t["next_obs"])
                    best = qn.gather(1, self.q(t["next_obs"]).argmax(1, keepdim=True))[:, 0] if self.c.get("double", True) else qn.max(1).values
                    y = r + self.gamma * (1 - d) * best
                loss = tnn.functional.smooth_l1_loss(qsa, y)
                self.opt.zero_grad(); loss.backward(); self.opt.step()
                if self.updates % self.c.get("target_every", 500) == 0:
                    self.qt.load_state_dict(self.q.state_dict())
                return {"updates": self.updates, "q_loss": float(loss)}
            o, a, o2 = t["obs"], t["actions"], t["next_obs"]
            with torch.no_grad():
                if self.algo == "sac":
                    a2, lp2 = self._sample(o2)
                    tq = torch.min(self._q(self.q1t, o2, a2), self._q(self.q2t, o2, a2)) - self.log_alpha.exp() * lp2
                else:
                    noise = (torch.randn_like(a) * self.c.get("target_noise", 0.2)).clamp(-self.c.get("noise_clip", 0.5), self.c.get("noise_clip", 0.5))
                    a2 = (self.pit(o2) + noise).clamp(-1, 1)
                    tq = torch.min(self._q(self.q1t, o2, a2), self._q(self.q2t, o2, a2))
                y = r + self.gamma * (1 - d) * tq
            lq = ((self._q(self.q1, o, a) - y) ** 2).mean() + ((self._q(self.q2, o, a) - y) ** 2).mean()
            self.opt_q.zero_grad(); lq.backward(); self.opt_q.step()
            out = {"updates": self.updates, "q_loss": float(lq)}
            if self.algo == "sac" or self.updates % self.c.get("policy_delay", 2) == 0:
                if self.algo == "sac":
                    act, lp = self._sample(o)
                    la = (self.log_alpha.exp().detach() * lp - torch.min(self._q(self.q1, o, act), self._q(self.q2, o, act))).mean()
                else:
                    la = -self._q(self.q1, o, self.pi(o)).mean()
                self.opt_pi.zero_grad(); la.backward(); self.opt_pi.step()
                out["pi_loss"] = float(la)
                if self.algo == "sac":
                    lal = -(self.log_alpha * (lp.detach() - self.a)).mean()  # target entropy -act_dim
                    self.opt_a.zero_grad(); lal.backward(); self.opt_a.step()
                    out["alpha"] = float(self.log_alpha.exp())
                else:
                    polyak(self.pit, self.pi, self.tau)
                polyak(self.q1t, self.q1, self.tau)
                polyak(self.q2t, self.q2, self.tau)
            return out

        def weights(self):
            net = self.q if self.algo == "dqn" else self.pi
            lins = [m for m in net if isinstance(m, tnn.Linear)]
            return [[m.weight.detach().cpu().numpy().T.tolist(), m.bias.detach().cpu().numpy().tolist()] for m in lins]

        def state(self):
            return {k: v.state_dict() for k, v in vars(self).items() if isinstance(v, tnn.Module)}

        def set_state(self, s):
            for k, sd in s.items():
                getattr(self, k).load_state_dict(sd)

    return Agent, {"framework": "torch", "version": torch.__version__, "device": str(dev)}


# ===================================================================== MJX batched simulation

class MjxBatch:
    def __init__(self, req):
        import jax
        import jax.numpy as jnp
        import mujoco
        from mujoco import mjx
        self.jax, self.jnp = jax, jnp
        self.mj = mujoco.MjModel.from_xml_path(req["model"])
        self.m = mjx.put_model(self.mj)
        self.n = int(req.get("envs", 1))
        self.k = int(req.get("frame_skip", 1))
        self.noise = float(req.get("reset_noise", 0.0))
        self.key = jax.random.PRNGKey(int(req.get("seed", 0)))
        d0 = mjx.make_data(self.m)
        self.d = jax.tree_util.tree_map(lambda x: jnp.broadcast_to(x, (self.n,) + x.shape), d0)
        m, k = self.m, self.k

        def step_one(d, u):
            d = d.replace(ctrl=u)
            return jax.lax.fori_loop(0, k, lambda _, dd: mjx.step(m, dd), d)

        self._step = jax.jit(jax.vmap(step_one))
        self._fwd = jax.jit(jax.vmap(lambda d: mjx.forward(m, d)))
        self.reset(None)

    def reset(self, idx):
        jnp, jax = self.jnp, self.jax
        sel = jnp.zeros(self.n, bool).at[jnp.arange(self.n) if idx is None else jnp.asarray(idx, int)].set(True)
        self.key, k1, k2 = jax.random.split(self.key, 3)
        q0 = jnp.broadcast_to(jnp.asarray(self.mj.qpos0), (self.n, self.mj.nq))
        qpos = q0 + self.noise * jax.random.normal(k1, q0.shape)
        qvel = self.noise * jax.random.normal(k2, (self.n, self.mj.nv))
        w = sel[:, None]
        d = self.d.replace(qpos=jnp.where(w, qpos, self.d.qpos), qvel=jnp.where(w, qvel, self.d.qvel),
                           time=jnp.where(sel, 0.0, self.d.time), ctrl=jnp.where(w, 0.0, self.d.ctrl))
        self.d = self._fwd(d)
        return self.state()

    def step(self, ctrl):
        u = self.jnp.asarray(ctrl, dtype=self.jnp.float32).reshape(self.n, self.mj.nu)
        self.d = self._step(self.d, u)
        return self.state()

    def state(self):
        return {"qpos": np.asarray(self.d.qpos).tolist(), "qvel": np.asarray(self.d.qvel).tolist(),
                "time": np.asarray(self.d.time).tolist(), "nq": self.mj.nq, "nv": self.mj.nv, "nu": self.mj.nu,
                "ctrlrange": self.mj.actuator_ctrlrange.tolist(), "device": str(self.jax.devices()[0])}


class WarpBatch:
    """The same batch protocol on MuJoCo Warp (NVIDIA Warp kernels; CUDA when available, else
    the CPU)."""

    def __init__(self, req):
        import mujoco
        import warp as wp
        import mujoco_warp as mjw
        wp.config.quiet = True
        self.wp, self.mjw = wp, mjw
        self.device = req.get("device") or ("cuda:0" if wp.is_cuda_available() else "cpu")
        wp.set_device(self.device)
        self.mj = mujoco.MjModel.from_xml_path(req["model"])
        self.n = int(req.get("envs", 1))
        self.k = int(req.get("frame_skip", 1))
        self.noise = float(req.get("reset_noise", 0.0))
        self.rng = np.random.default_rng(int(req.get("seed", 0)))
        self.m = mjw.put_model(self.mj)
        self.d = mjw.make_data(self.mj, nworld=self.n)
        self.reset(None)

    def reset(self, idx):
        sel = range(self.n) if idx is None else [int(i) for i in idx]
        qpos, qvel = self.d.qpos.numpy(), self.d.qvel.numpy()
        time, ctrl = self.d.time.numpy(), self.d.ctrl.numpy()
        for i in sel:
            qpos[i] = self.mj.qpos0 + self.noise * self.rng.standard_normal(self.mj.nq)
            qvel[i] = self.noise * self.rng.standard_normal(self.mj.nv)
            time[i] = 0.0
            ctrl[i] = 0.0
        self.d.qpos.assign(qpos)
        self.d.qvel.assign(qvel)
        self.d.time.assign(time)
        self.d.ctrl.assign(ctrl)
        self.mjw.forward(self.m, self.d)
        return self.state()

    def step(self, ctrl):
        self.d.ctrl.assign(np.asarray(ctrl, dtype=np.float32).reshape(self.n, self.mj.nu))
        for _ in range(self.k):
            self.mjw.step(self.m, self.d)
        return self.state()

    def state(self):
        return {"qpos": self.d.qpos.numpy().tolist(), "qvel": self.d.qvel.numpy().tolist(),
                "time": self.d.time.numpy().tolist(), "nq": self.mj.nq, "nv": self.mj.nv, "nu": self.mj.nu,
                "ctrlrange": self.mj.actuator_ctrlrange.tolist(), "device": self.device}


# ===================================================================== main loop

def main():
    # Protocol replies get a private copy of stdout; fd 1 then points at stderr, so whatever the
    # frameworks print (import notices, compilation logs) can't corrupt the JSON channel.
    proto = os.fdopen(os.dup(1), "w", buffering=1)
    os.dup2(2, 1)
    sys.stdout = sys.stderr

    def reply(obj):
        proto.write(json.dumps(obj) + "\n")
        proto.flush()

    try:
        if BACKEND == "warp":  # simulation only: no training framework needed
            Agent, info = None, {"framework": "warp"}
        else:
            Agent, info = jax_backend() if BACKEND == "jax" else torch_backend()
    except ImportError as e:
        reply({"error": f"{BACKEND} is not installed: {e}"})
        return
    agent = None
    batch = None
    for line in sys.stdin:
        if not line.strip():
            continue
        try:
            req = json.loads(line)
            op = req.get("op")
            if op == "init":
                if req["algo"] not in ("sac", "td3", "dqn"):
                    raise ValueError(f"algorithm {req['algo']} is not supported by this backend")
                agent = Agent(req["algo"], req["config"], int(req.get("seed", 0)))
                out = dict(info, ok=True)
            elif op == "info":
                out = info
            elif op == "mjx_init":
                batch = WarpBatch(req) if req.get("engine") == "warp" else MjxBatch(req)
                out = batch.state()
            elif op in ("mjx_reset", "mjx_step"):
                if batch is None:
                    raise ValueError("send mjx_init first")
                out = batch.reset(req.get("indices")) if op == "mjx_reset" else batch.step(req["ctrl"])
            elif agent is None:
                raise ValueError("send init first")
            elif op == "act":
                out = {"action": agent.act(req["obs"], bool(req.get("deterministic", False)))}
            elif op == "update":
                out = agent.update(req["batch"])
            elif op == "weights":
                out = {"layers": agent.weights()}
            elif op == "save":
                with open(req["path"], "wb") as f:
                    pickle.dump(agent.state(), f)
                out = {"ok": True}
            elif op == "load":
                with open(req["path"], "rb") as f:
                    agent.set_state(pickle.load(f))
                out = {"ok": True}
            else:
                raise ValueError(f"unknown op {op}")
        except Exception as e:  # noqa: BLE001 - reported to Tulpa
            out = {"error": f"{type(e).__name__}: {e}"}
        reply(out)


if __name__ == "__main__":
    main()
