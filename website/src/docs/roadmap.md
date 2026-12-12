# Roadmap

## Shipped

### Tulpa

| Release | Highlights |
|---|---|
| **Tulpa 3.7** | The package registry for outside developers: author handles and pages, publish checks with a preview and confirmation, `tulpa pkg outdated`, `pin` and `resolve`, an offline cache, proxy support, and the hosted registry as the default. Includes the SephOS additions: the `x86_64-kernel` target, `os::`, `crypto::` and process I/O. |
| **Tulpa 3.6** | The robotics ecosystem: native MuJoCo and the typed `std/mujoco` API (native or co-simulated, protocol 2); a robotics-aware LSP; `proc::` / `std/proc` with remote execution over Link; Tulpa Link end-to-end encryption on host and firmware nodes, and TLS 1.3 for co-simulation; packages and the community registry with signed releases and per-platform native builds; reinforcement learning (PPO, SAC, TD3, DQN) on MuJoCo, MJX and MuJoCo Warp, with JAX/PyTorch backends, experiments and ONNX export. |
| **Tulpa 3.5** | The whole language on microcontrollers: the Tulpa VM for firmware, used automatically by `tulpa build --target <board>` for programs outside the static subset; a Tulpa Link node in firmware over UDP and UART, with `tulpa link bridge`; `pack::` and `json::` in firmware. Licensed under the Business Source License 1.1. |
| **Tulpa 3.4** | Autonomy (`std/plan`: behavior trees, GOAP, HTN, missions); Tulpa Link middleware (`std/link`); static proofs (`tulpa prove`); deterministic physics and emulated chips (`std/world`, `std/emu`); exhaustive exploration (`std/verify`); native `match`; standalone bundles and `tulpa deploy`. |
| **Tulpa 3.3** | Interfaces and the Driver SDK (`std/driver`, MPU-6050 / PCA9685 / MCP3008 drivers); native compilation of structs, devices, state machines, `always` monitors and `every!` loops; standalone executables; embedded targets for RP2040, ESP32, ESP32-S2/S3/C3/C6 and generic Cortex-M / RISC-V, with `tulpa new` firmware projects. |
| **Tulpa 3.2** | The `nn`, `pack`, `json`, `tlm` and `cosim` modules; the `std/` library (rtl, eda, rl, lipm, topics, frame); operator overloading for native objects; the library search path. |
| **Tulpa 3.1** | Unit-typed native code, CAN and Bluetooth LE, timestamped replay, the VS Code extension and release packaging. |
| **Tulpa 3.0** | Bytecode VM, LLVM code generation, the gpiochip backend, timing rules (`when … for`, `after … within … ensure`), the virtual clock and the LSP. |
| **Tulpa 2.0** | Units of measure, runtime-checked types, keyword arguments, `\|>`, structs with invariants, state machines, signals and `when` rules, `always` monitors, modules, contract fuzzing (`tulpa verify`), record/replay, PWM and Servo. |

### .RAV IDE

| Release | Highlights |
|---|---|
| **.RAV IDE 2.7** | Tulpa 3.7: the Packages view (browse, install, update, pin and publish registry packages) and a registry setting. 2.7.1 fits the screen on launch: maximised on laptops and VM windows, with the editor kept as the main area. Preinstalled on SephOS, where the Packages view works through the SephOS permission broker from the r4 desktop image. |
| **.RAV IDE 2.6** | A VS Code-style activity bar and side bar, and the Tulpa AI chat column, with the API key in the OS credential store. |
| **.RAV IDE 2.5** | Tulpa 3.6: the Robotics panel and menu (model validation, controls, physics, record/replay, RL experiments), co-simulation protocol 2, and a headless co-simulation server over TLS 1.3 for remote programs. |
| **.RAV IDE 2.4** | New identity and screenshots; the installer upgrades earlier installs in place and keeps existing projects and settings. The repository is now [dotRAV_IDE](https://github.com/LoQiseaking69/dotRAV_IDE). |
| **.RAV IDE 2.3** | Tulpa 3.5: firmware builds report the tier they used (static native code or the Tulpa VM), a Link Bridge action for boards on a serial port, and the Firmware VM lab project. |
| **.RAV IDE 2.2** | Proofs dock, Deploy Project to Board, Bundle, a Tulpa Link Network dock, and the bundled Autonomy lab project. |
| **.RAV IDE 2.1** | Tulpa 3.3 workflows: Run Natively, Build Firmware for Board…, New Firmware Project…, `native`/`firmware` run kinds, Driver SDK highlighting and docs. |
| **.RAV IDE 2.0** | The Tulpa IDE: LSP editor, lock-step MuJoCo co-simulation, telemetry, waveform / machine / BOM viewers, Tulpa terminal, headless CLI, Windows installer and the Morty project. |

### Tulpa Field

| Release | Highlights |
|---|---|
| **Tulpa Field 1.6** | The Tulpa 3.6 runtime with native MuJoCo: a robotics workspace (model validation, controls, physics, snapshots, recording, RL experiments), co-simulation protocol 2 on the device, and a Keystore-backed Tulpa Link identity for encrypted Link. |
| **Tulpa Field 1.5** | Tulpa Field on iPhone and iPad (a SwiftUI app, released as an IPA and an AltStore source) alongside Android, on the Tulpa 3.5 runtime, with a guide and example for running the whole language on a microcontroller. |
| **Tulpa Field 1.3** | The Tulpa 3.4 runtime on Android: planning, Tulpa Link, physics and chip emulation, with new examples and guides. |
| **Tulpa Field 1.2** | The Tulpa 3.3 runtime on Android with the Driver SDK, and *Your phone as an Imu*: `std/driver`'s `Imu` interface implemented on the phone's sensors. |

### TulpaTutor

| Release | Highlights |
|---|---|
| **TulpaTutor 1.1** | An animated startup with the wings-spread Tutor logo, and black native launch screens that hand off to it. |
| **TulpaTutor 1.0** | The interactive course on Tulpa 3.5 compiled to WebAssembly: 60 lessons in 10 modules, 306 runnable snippets, 60 checked exercises, 122 quiz questions, 14 challenges and the Mastery Certification. Web, Android and iOS. |

### Tulpa AI

| Release | Highlights |
|---|---|
| **Tulpa AI 0.2 (preview)** | The agentic assistant for Tulpa developers on Android and iOS: streaming chat, an agent that checks and repairs its code with the real toolchain, and a model specialized on compiler-verified Tulpa data that is promoted only when it beats its predecessor on the exam. |

## Planned

- CAN-FD and ISO-TP (UDS diagnostics) on top of the CAN layer.
- BLE peripheral (GATT server) mode, so a Raspberry Pi can act as a sensor.
- Static and VM code in one firmware image (a native control loop calling into a VM program).
- More reference drivers (BMP280, VL53L0X, INA219) and an STM32 board-support package.
- Publishing the VS Code extension to the Marketplace and Open VSX.

## Current scope

Being clear about boundaries is part of the design:

- Static native compilation covers structs, devices, state machines, monitors, `match` and timing
  loops. Dicts, closures, `try`, tasks and signals run on the interpreter, in bundles, and on
  microcontrollers on the Tulpa VM for firmware, at interpreter speed. A firmware image is
  either static native code or a VM program, not a mix.
- `nn::`, `cosim::`, the fieldbus modules, file access and contract fuzzing run on desktop and
  Linux targets only.
- `tulpa prove` works on individual functions over linear arithmetic and treats floats as reals.
- Contract fuzzing explores test cases. It isn't a mathematical proof of correctness.
- Runtime safety envelopes detect violations at defined checkpoints. They aren't independent
  hardware safety interlocks.
- Record/replay validates recorded software interactions and timing. It doesn't establish
  equivalence between a simulation and the physical world.

Applications that need functional-safety certification still need an appropriate independent
safety architecture, hardware protections and a certification process.
