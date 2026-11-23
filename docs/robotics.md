# Robot simulation with MuJoCo

Tulpa drives [MuJoCo](https://mujoco.org) in two ways, behind one API:

| Backend | Where MuJoCo runs | What you get | How to get it |
|---|---|---|---|
| `native` | In the Tulpa process, via MuJoCo's C API (`mujoco::`) | Everything below, including parallel environments | Build Tulpa with `--features mujoco` |
| `cosim` | In a co-simulator over TCP (`cosim::`): .RAV IDE, Tulpa Field's on-device server, a remote machine, or a bridge to another engine | Stepping, observation, reset, state, forces; with a protocol-2 server (.RAV IDE 2.4+, Tulpa Field) also fields, snapshots, Jacobians, mass matrix, contacts, scene, physics options | Run under .RAV IDE (*Run in Simulator*), or set `TULPA_COSIM=host:port` |

Programs use `std/mujoco`, which picks the backend:

```tulpa
import "std/mujoco" as mj

let sim = mj.open("arm.xml")                 # MJCF or URDF; backend: "auto" | "native" | "cosim"
let elbow = sim.joint("elbow")
let motor = sim.actuator("elbow_motor")
sim.reset()                                  # first keyframe if the model has one

while sim.time() < 2[s] {
    let err = (elbow.pos() - 45[deg]) / 1[rad]
    motor.command(-20.0 * err - 2.0 * elbow.vel() / 1[rad/s])
    sim.step(5)                              # 5 physics steps with the staged commands
}
print(elbow.pos().in("deg"), sim.body("hand").pos())
```

The same program gives the same numbers on both backends. The test suites check this: a PD
hold on the bundled pendulum settles at 40.4° on both.

## Building with native MuJoCo

```sh
pip install mujoco                       # or download a MuJoCo release and set MUJOCO_DIR
cargo build --release --features mujoco
```

The build compiles `native/mujoco/tulpa_mj.c` against the headers of the MuJoCo it finds, then
links that library. Because the shim is compiled against the installed headers, no MuJoCo
struct layout is hard-coded in Tulpa, so any MuJoCo 3.x or 4.x release works. Search order:

1. `$MUJOCO_DIR` (a release archive or install prefix with `include/` and `lib/`)
2. `android/mujoco/<abi>` (Tulpa Field's builds from `android/ci/build-mujoco.sh`; `host` for desktop targets), so the core and Field's host tests link the same MuJoCo
3. the `mujoco` Python package's directory (`include/` + `libmujoco.so.*`)

Without the feature, `mujoco::available()` is `false` and `mujoco::load` says how to enable it.

## `std/mujoco` reference

**Opening:** `mj.open(model, backend: "auto", envs: 1, addr: nil)` returns a `Sim`. `"auto"`
uses native when this Tulpa has it, otherwise cosim when `TULPA_COSIM` is set. A relative model
path is tried from the working directory first, then from the folder of the program being run,
so `mj.open("arm.xml")` finds a model kept next to the program however it's launched.

**`Sim`**

| Method | Returns / does |
|---|---|
| `joint(name)`, `actuator(name)`, `sensor(name)`, `body(name)` | Typed handles (error lists valid names) |
| `joint_names() actuator_names() sensor_names() body_names() info()` | Model structure |
| `reset(key: nil, env: 0)`, `reset_all(key)` | Reset to a keyframe (name or index); `-1` = model defaults |
| `step(n: 1, env: 0)` | Applies staged commands, advances `n` steps, returns time `[s]` |
| `step_all(n)` | Steps every environment (threads on native) |
| `run(duration, controller, every: 1)` | Calls `controller(sim, t)` every `every` steps |
| `time() timestep() observe() qpos() qvel() set_state(qpos, qvel)` | State |
| `snapshot()`, `restore(snap)` | Full integration state, bit-exact |
| `physics()`, `configure(timestep:, gravity:, wind:, density:, viscosity:, iterations:, tolerance:, integrator:)` | Physics options, in units |
| `jacobian(body: / site:)`, `mass_matrix()`, `inverse_dynamics()`, `contacts()`, `scene()` | Dynamics queries |
| `field(name)`, `set_field(name, values)` | Raw MuJoCo arrays (`qpos`, `xfrc_applied`, `body_mass`, `geom_friction`, ...) |
| `set_mass(body, mass)`, `save(path)` | Model edits (native); derived constants are recomputed |
| `supports(cap)`, `capabilities()` | What this backend can do |

**Handles**

- `Joint`: `pos()` in `[rad]` or `[m]`, `vel()` in `[rad/s]` or `[m/s]`, `range()`, `set(value)` (range-checked when limited), `qpos()` for ball/free joints.
- `Actuator`: `command(u)` stages a command, clamped to `ctrlrange` when limited and counted in `saturations`. Also `commanded()`, `force()`, `range()`.
- `Sensor`: `read()` returns a float for 1-D sensors, a list otherwise.
- `Body`: `pos()` in `[m]`, `push(force, torque)` (a persistent external wrench; `push()` clears it), `jacobian()`.
- `Recorder`: `record({name: value, ...})` and `csv(path)`. It streams to .RAV IDE plots when telemetry is on.

## `mujoco::` (native module)

`mujoco::load(path, envs)` returns an `MjSim` that answers the co-simulator's methods (`info reset
observe step set_ctrl set_state apply_force close`), so `cosim::` code runs on it unchanged. It
adds:

- `advance(n, env)`: step without building an observation.
- `step_all(ctrls, n, threads)`: step every environment on parallel threads. Results equal serial stepping exactly.
- `get / set / get_all(field)`: raw arrays.
- `state / restore / copy_env`, `option / set_option`, `jacobian(kind, name)`, `mass_matrix`, `inverse`.
- `contacts`, `scene`, `id / name`, `joints / actuators / sensors`, `warnings`, `set_const`, `save_xml`.

Every model has `envs` independent `mjData`s sharing one `mjModel`. Stepping distinct
environments from different threads is safe, because MuJoCo only reads the model while
stepping. This is the CPU path for parallel rollouts. For GPU-batched simulation, `gym.MjxEnv` runs the
model on MJX (see [`gym.MjxEnv` in rl.md](rl.md)).

## Co-simulation protocol 2

.RAV IDE's server (`tulpa_bridge/cosim_server.py`) and Tulpa Field's on-device co-simulator add
these methods to the original protocol:
`capabilities get set state restore option set_option jacobian mass_matrix inverse contacts
scene time warnings`. `info` reports `"protocol": 2`. `std/mujoco` asks a server for
`capabilities` and falls back to the protocol-1 subset when it gets no answer.

Tulpa Field answers protocol 2 with the core's own `mujoco::` code running over the model it has
loaded, so the results match the native backend exactly; the Field test suite runs
`std/mujoco` programs against it and checks this. Any engine can join
by implementing the protocol-1 methods, which is how Genesis or Gazebo bridges plug in.

## Editor support (LSP)

`tulpa lsp` reads the models a program loads: string literals ending in `.xml`, `.mjcf` or
`.urdf`, resolved against the file's folder, the project root and the working directory. It
uses them for:

- **Diagnostics.**
  - `.joint("…")`, `.actuator("…")`, `.sensor("…")`, `.body("…")` and `jacobian(site: …)`
    names that the model doesn't define are reported, with a "did you mean" suggestion.
  - So are model files that can't be found.
  - So are model problems: empty joint ranges or control ranges, `ctrllimited` without a
    `ctrlrange`, and actuators driving joints that don't exist.
- **Completion.** Inside `.joint("`, `.actuator("`, `.sensor("`, `.body("` and `site: "`, it
  offers the model's names, each with its type, range and target.
- **Hover.** A name shows its joint type, unit and range, or its actuator target, gear and
  control range, plus the line of the model file it comes from. A model path shows a summary of
  the model. Handle methods show their physical units: `pos()` is `[rad]` or `[m]`, `time()` is
  `[s]`, and so on.
- **Go to definition.** Jumps from a name to its element in the MJCF or URDF file.

Tulpa Field has the same workspace on the phone (Sim tab ▸ Robotics): the model tree with
validation from this language server, actuator and joint sliders, physics options, snapshots,
trajectory recording with CSV export, and the experiment browser.

.RAV IDE adds a **Robotics** panel and menu:
- **Model:** a tree of joints, actuators, sensors, bodies and sites, plus **Validate**.
- **Control:** sliders for joints and actuators.
- **Physics:** timestep, gravity, integrator and solver iterations.
- **Record:** trajectory recording with replay and CSV export, and exact snapshots.
- **Experiments:** a browser for `rl.Experiment` runs, with metric plots.

## Platform notes

| Platform | native | cosim |
|---|---|---|
| Linux, macOS, Windows | yes (`--features mujoco`) | yes |
| Android (Tulpa Field) | yes: `core-mujoco`, on by default in `android/native`; tested on the host and in CI's emulator smoke test | yes: the on-device co-simulator, protocol 2 |
| iOS | opt-in `core-mujoco` feature of `ios/native`, not yet built for devices | yes: the on-device co-simulator, or a remote one |
| Microcontrollers | no (`mujoco::` is host-only, like `nn::` and `cosim::`) | no |

Pixel rendering stays with the IDEs: .RAV IDE renders with MuJoCo's renderer, and Tulpa Field
renders with its own GL view. `scene()` exports geom types, sizes, poses and colours, so any
viewer can draw the current state.
