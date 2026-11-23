# Processes and subprocesses

`proc::` starts and controls operating-system processes. `std/proc` adds supervision, worker
pools and message-passing workers on top of it.

```tulpa
let r = proc::run("git", ["rev-parse", "HEAD"], {"cwd": "firmware", "timeout": 5[s], "check": true})
print(r.stdout.trim())

let cam = proc::start("python3", ["camera.py"], {"interactive": true})
cam.send({"cmd": "exposure", "ms": 8})       # one JSON document per line
print(cam.recv(1[s]))                        # next JSON line from the child, or nil
cam.shutdown(2[s])                           # close stdin → SIGTERM → SIGKILL after 2 s
```

## Running to completion

The calls are `proc::run(cmd, args, opts)`, `proc::shell(line, opts)` (through `/bin/sh -c` or
`cmd /C`), and `proc::pipeline([[cmd, args], ...], opts)`. A pipeline connects its stages with
real OS pipes.

The result is a dict with these keys:
- `code` is the exit code. It is `nil` if the process was killed by a signal.
- `signal` is the signal that killed it, Unix only.
- `ok` is true for exit code 0 that didn't time out.
- `timed_out`, `stdout`, `stderr`, `duration` (in seconds), `pid`, and `truncated`.
- A pipeline result also has `codes`, one exit code per stage.

| Option | Meaning |
|---|---|
| `cwd`, `env` (dict), `clear_env` | Working directory and environment. `clear_env` keeps only `PATH`. |
| `stdin` | String or bytes fed to the child |
| `timeout` | Seconds or a time quantity. The child is killed when it runs out. |
| `check` | Raise an error unless `ok` |
| `capture` (default true), `merge_stderr`, `text` (default true), `max_output` (default 16 MiB per stream) | Output handling |
| `limits: {cpu: [s], memory: bytes, files: n, procs: n}` | Resource limits set with `setrlimit` in the child before `exec` (Unix) |

Output is drained by background threads into bounded buffers. A child that writes a lot can't
deadlock against a full pipe, and it can't exhaust memory.

## Live processes

`proc::start(cmd, args, opts)` returns a `Process`. It takes the options above plus
`interactive: true`, which keeps stdin open for writing. (The function isn't called `spawn`
because `spawn` is the Tulpa keyword for tasks.)

| Method | |
|---|---|
| `pid() cmd() running() elapsed()` | Identity and lifecycle |
| `poll()` | Exit code, or `nil` while running. Death by signal gives `-signal`. |
| `wait(timeout)` | The result dict, or `nil` if the process is still running when `timeout` expires |
| `read()`, `read_stderr()` | New output since the last read, without blocking |
| `read_line(timeout)` | Next stdout line |
| `write(data)`, `close_stdin()` | Raw stdin |
| `send(obj)`, `recv(timeout)` | JSON-lines message passing |
| `terminate()`, `kill()`, `signal(n)` | SIGTERM, SIGKILL, any signal. On Windows anything but 0 terminates. |
| `shutdown(grace)` | Close stdin and wait briefly, then SIGTERM, then SIGKILL after `grace`. Returns the result. |

A `Process` that is dropped while still running is killed and reaped, so no orphans are left
behind. `proc::tulpa(script, args, opts)` runs a Tulpa program in a child interpreter (the same
binary) and returns a `Process`.

## Introspection

`proc::native(package, program)` finds an installed package's native build of `program`
for this machine (see [per-platform builds](packages.md#per-platform-native-builds));
`proc::platform()` includes `target`, the `<os>-<arch>` name packages use.

The functions are `proc::pid() ppid() cwd() env(name, default) environ() which(name)
platform() native(package, program)`. `platform()` returns `{target, os, family, arch,
can_spawn, signals, limits, cpus}`.

## Process policy

Every process start is checked against a per-interpreter policy:

```tulpa
proc::policy({"allow": ["git", "python3"], "shell": false, "max_spawns": 20})
proc::allowed("curl")     # false
```

- **Tighten only.** Allowlists are intersected, `deny` lists grow, `enabled` and `shell` can only
  be switched off, and `max_spawns` can only shrink. Code that runs later can't loosen the policy.
- **`TULPA_PROC=deny`** disables process creation for a whole run. **`TULPA_PROC=noshell`**
  disables `proc::shell` only.
- **Embedding hosts** (Tulpa Field, sandboxes) call `tulpa::proc::restrict(enabled, allow)` before
  running user code.
- **iOS** can't start processes, so `can_spawn` is `false` there.

Limits on what an allowed program can do once it is running come from the OS: resource
`limits`, and the container or user the process runs as. The policy decides *whether* a program
may start. It is not a sandbox for what the program does.

## `std/proc`

```tulpa
import "std/proc" as sp

let sup = sp.Supervisor(restart: "on-failure", max_restarts: 5, window: 60[s], backoff: 0.5)
sup.add("lidar", "lidar_driver", ["--port", "/dev/ttyUSB0"])
every!(100[ms], { sup.tick() })      # restarts crashed children with exponential backoff
print(sup.status())                  # {lidar: {running, restarts, last_code, gave_up, done, pid}}
sup.stop(2[s])

let results = sp.Pool(size: 4).map([["gzip", ["-k", "a.log"]], ["gzip", ["-k", "b.log"]]])

let ik = sp.Worker("python3", ["ik_server.py"])
print(ik.call({"target": [0.3, 0.1, 0.2]}))
```

- **`Supervisor` restart policies:** `always`, `on-failure` or `never`. The supervisor gives up on
  a child after `max_restarts` restarts within `window`. Restart delays grow `backoff · 2ⁿ`, up to
  `max_backoff`. Set `on_event(name, event, detail)` to observe `started`, `exited`, `gave_up`
  and `stopped`.
- **`Pool`** runs at most `size` processes at a time and returns their results in order.
- **`Worker`** is a long-lived child with request/reply over JSON lines and a reply `timeout`.

## Platform support

| | Linux | macOS | Windows | Android | iOS |
|---|---|---|---|---|---|
| run / start / pipeline | yes | yes | yes | yes (app sandbox) | no |
| signals, `limits` | yes | yes | no | yes | no |

## Remote execution over Tulpa Link

A node can run programs for authenticated peers. `serve_exec` exposes
`/proc/<node name>/{run,start,poll,kill}`, and `sp.Remote` calls them:

```tulpa
import "std/link"
import "std/proc" as sp

# on the robot
let robot = link.node("lab-pc", security: "required")
sp.serve_exec(robot, allow: ["ros2", "/opt/tools/calibrate"], keys: [ops_laptop_key],
              timeout: 120.0, limits: {"memory": 512_000_000})

# on the laptop
let lab = sp.Remote(node: link.node("laptop", security: "required"), target: "lab-pc")
print(lab.run("ros2", ["node", "list"]).stdout)
let job = lab.start("/opt/tools/calibrate", ["--arm", "left"])
let p = lab.poll(job)                  # {running, code, stdout, stderr}: output since the last poll
lab.kill(job)
```

`serve_exec(node, allow, keys, timeout, max_output, limits, env)`:

| Option | Meaning |
|---|---|
| `allow` | Required. Programs peers may run, matched exactly: a bare name resolves through this node's `PATH`, a path must be listed as it will be sent. |
| `keys` | Public keys (hex) allowed to call. `nil` allows any peer the node's trust policy accepts. |
| `timeout` | Upper bound on a run or job, in seconds. Requests can ask for less, not more. |
| `max_output`, `limits` | Output cap and resource limits, as for `proc::run` |
| `env` | Environment for the programs. Set here only. |

What it enforces:

- **Authentication.** It refuses to start unless the node has `security: "required"`, so every
  request arrives over Noise and carries the caller's verified key.
- **Authorisation.** Every request is checked against `keys` and `allow`, and recorded in the
  returned server's `log` (peer, key, program, time).
- **No environment from peers.** Peers can pass `args`, `cwd` and `stdin`, but not `env`:
  variables like `LD_PRELOAD` would let them run code the allow list doesn't permit.
- **Job ownership.** A job started by one key can only be polled or killed by that key, and it's
  killed when its deadline passes.

Allowing a shell or an interpreter (`sh`, `python3`) lets authorised peers run anything, so keep
`allow` to the programs you mean. The process policy (`proc::restrict`) still applies on top.
