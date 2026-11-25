# Tulpa DePIN and robotics ecosystem: audit, architecture and checklist

This is the working plan for building Tulpa into a DePIN and robotics-fleet ecosystem. It
records:

- what already exists and what each stage reuses
- the architecture
- the implementation checklist
- the decisions that belong to the owner

It's updated as each stage lands. Status words: **done** (implemented, tested, documented),
**blocked** (waiting on the named dependency), **gated** (waiting on a review) and **planned**.

## 1. Audit: what Tulpa already has (3.6.0)

| Required capability | Already in Tulpa | Plan |
|---|---|---|
| Secure device communication | Tulpa Link: Noise_XX end-to-end encryption, pinned keys, replay window, rekeying, revocation, Keystore-backed identities on Android, firmware nodes (ESP32 and Linux over UDP, UART bridge) | **Reuse as the transport.** No new protocol. |
| Peer discovery, node orchestration | Link discovery over UDP and LAN, `peers:` for routed hosts, graph, services, parameters | Reuse. Fleet orchestration is built on Link services. |
| Hardware abstraction | GPIO, I2C, SPI, UART, PWM, Servo, PID, CAN, BLE; Driver SDK; C HAL ports (linux, pico, esp_idf, sim); firmware VM | Reuse. DePIN hardware adapters are Driver SDK interfaces. |
| Robotics middleware | `std/link` (deliberately not a ROS 2/DDS clone), `std/plan`, `std/world`, `std/mujoco`, `std/rl` | Reuse. **ROS 2 becomes a bridge** (Link ⇄ ROS 2 topics), not the core. |
| Simulation | Deterministic sim network, virtual clock, MuJoCo native and co-simulation, emulated chips | Reuse for fleet and DePIN simulation (see `examples/depin`). |
| Safety, e-stop, fail-safe | `always` envelopes on remote data, `when … for` timing rules, deadlines, `tulpa prove` | Reuse. Command authorization is added on Link services. |
| Remote administration | `proc::` remote execution over secure Link nodes, tighten-only process policy | Reuse. Gate it behind operator capabilities. |
| Signed updates and plugins | `tulpa pkg` / `tulpa registry`: signed releases, lockfiles, security scan, advisories, per-platform native builds; `tulpa deploy` | Reuse for firmware/app OTA and third-party plugins. |
| Desktop IDE | .RAV IDE (separate repo): co-simulation, Proofs dock, Link Network dock, deploy, firmware builds | Extend with fleet and DePIN docks (audit of that repo pending access). |
| Mobile | Tulpa Field (native Kotlin/Compose + SwiftUI) running the full runtime offline | Extend with operator screens; see decision D3 about Capacitor. |
| Device identity for chains | none | **New: `depin::`** (this stage) |
| Contribution verification, anti-sybil, settlement roots, reward math | none | **New: `depin::` ledger** (this stage) |
| Token, staking, governance programs | none | New: Anchor workspace (stage 3) |
| Backend services | none (HermiTech-web is a website plus n8n automation) | New: verifier and settlement services (stage 5) |

**Conclusion.** About 60% of the spec's robotics and infrastructure surface already exists and
must not be rebuilt. The new work is the trust and economics layer:

- identity
- verification
- settlement
- the chain programs
- the services that coordinate them
- the operator UIs on top

## 2. Architecture

```
 devices (Linux / ESP32 / RP2040 / phones)            verifier & settlement (off-chain)          Solana
 ┌──────────────────────────────────┐   Tulpa Link   ┌──────────────────────────────────┐   ┌────────────────┐
 │ Tulpa program                    │ (Noise_XX,UDP) │ depin.serve_verifier(node, led)  │   │ tlp_rewards    │
 │  real-time control  ← never on   │ ─────────────▶ │  admit: attestation+endorsement  │   │  epoch root +  │
 │  telemetry topics     chain      │  receipts only │  accept: replay/cap/dup checks   │──▶│  totals, claim │
 │  depin.Device: Ed25519 identity  │                │  close(epoch) → Merkle root      │   │  with proof    │
 │   attest / receipt / bind_link   │                │  rewards(score, pool) exact split│   │ tlp_registry   │
 └──────────────────────────────────┘                │  export/load (persistence)       │   │ tlp_stake      │
                                                     └──────────────────────────────────┘   └────────────────┘
        operators: .RAV IDE (desktop) · Tulpa Field (mobile) · wallet signs endorsements with signMessage
```

The design follows a few rules:

- **The chain is never in the control loop.** Devices sign compact receipts that summarize
  work. Only epoch roots, totals and claims go on chain.
- **Every artifact verifies on its own.** Envelopes are signed over
  `tulpa-depin/v1\n<kind>\n<canonical JSON>`. The same bytes verify in Tulpa, in a backend
  and in the Solana Ed25519 program.
- **One source of reward math.** Largest-remainder integer splitting runs in `depin::rewards`.
  The on-chain claim checks a Merkle proof against a root and doesn't recompute weights.
- **Chain-agnostic core.** `depin::` knows nothing about Solana. A settlement adapter turns a
  closed epoch into a chain transaction, so other chains are additional adapters.

## 3. Decisions (owner, 2026-11-24)

| Area | Decision |
|---|---|
| Tokenomics | Fixed maximum supply of 1,000,000,000 TLP, 9 decimals, enforced on chain: the supply is minted once and the mint authority removed. Weekly epochs. Contributor rewards only against verifiable contributions, on a declining schedule (halving every 104 epochs). Provisional allocation: 50% contributors, 15% ecosystem, 15% treasury, 10% team (enforceable vesting), 5% liquidity, 5% community. These are **proposed parameters, not validated economics**: they must be modelled before the token program is finalized. |
| Token-2022 | Extensions evaluated one by one; only metadata pointer and token metadata are allowed. |
| Authorities | Multisig with hardware signers, timelocks and documented upgrade procedures; never a single developer's key on mainnet. |
| Launch | Local validator → devnet (isolated keys and test tokens) → integration → adversarial testing → independent audits → economic validation → controlled mainnet. Devnet is never presented as production financial infrastructure. |
| Apps | New products: Tauri v2 **TULPA DePIN Operations** (desktop) and Capacitor **TULPA DePIN Operator** (mobile). .RAV IDE and Tulpa Field stay the development environments. Both new apps consume the same versioned API, identity services and SDK. |
| Repositories | Hybrid. Language-level work stays in Tulpa. Independently deployable infrastructure and commercial products go in a HermiTech repository. Tulpa stays usable with no token and no chain. |

## 4. Repository organization

| Repository | Contents |
|---|---|
| **Tulpa** (this repo) | `crates/tulpa-depin` (the stable, chain-agnostic core crate); `depin::` and `std/depin` (identity, envelopes, ledger, settlement adapters, payout trees, emission); `std/fleet` (robot command authorization, e-stop, fail-safe); `std/ros2` (bridge); the `tulpa depin` CLI; examples, tests, docs |
| **HermiTech DePIN infrastructure** ([tulpa-depin-infra](https://github.com/LoQiseaking69/tulpa-depin-infra)) | `crates/tlp-math`; Anchor programs `tlp_token`, `tlp_rewards`, `tlp_vesting` with Token-2022 tests; `services/depin-api` (backend `/v1`); `services/settler`; `packages/api-client`, `packages/ops-ui`; `apps/desktop` (Tauri); `apps/mobile` (Capacitor); `tools/tokenomics`; `deploy/`; CI |

Contracts between them: the `tulpa-depin/v1` message format, the `tulpa-depin/v1/payout` leaf,
the `tulpa-depin-ledger/1` and `tulpa-depin-settlement/1` documents, and API `/v1`. The
infrastructure pins `tulpa-depin` by git revision, and cross-language tests check every format
byte for byte.

## 5. Implementation checklist

| Stage | Item | Status |
|---|---|---|
| Audit | Reuse map and architecture | **done** |
| SDK | `tulpa-depin` crate: identity, envelopes, ledger (admission, receipts, epochs), Merkle, payout trees, emission, rewards, export/load | **done** (unit tests, RFC 8032 vector) |
| SDK | `depin::` / `std/depin`: Device, ledger, Link verifier services, Settlement interface (Null/File adapters), external wallet envelopes | **done** (`examples/depin`, `tests/depin.rs`) |
| SDK | `tulpa depin` CLI: id, message, sign, verify, attest, ledger, payout, emission | **done** |
| Robotics | `std/fleet`: signed commands, capabilities, replay and expiry protection, latched e-stop from any operator, supervision-loss fail-safe, status topic, audit log | **done** (`examples/fleet_ops`) |
| Robotics | `std/ros2` bridge (rclpy, JSON lines) | **done** up to the boundary: protocol tested with a stand-in; needs a ROS 2 host to run against real ROS (dependency register #11) |
| Robotics | MuJoCo | existing (`std/mujoco`); fleet programs run against simulated robots |
| Solana | tlp-math, `tlp_token`, `tlp_rewards`, `tlp_vesting` | **done** for local testing: 5 end-to-end tests against the real Token-2022 program; SBF build and validator deployment in CI |
| Solana | Devnet deployment, genesis rehearsal | blocked: devnet keys and RPC |
| Solana | Independent audit; mainnet | gated (launch stages 5–7) |
| Economics | Tokenomics model (circulating supply, contribution economics, velocity, treasury runway, three scenarios) | **done** as a model; validation needs pilot data |
| Backend | depin-api `/v1`: signed-request auth, roles, replay protection, rate limits, hash-chained journal and snapshots, fleet relay, workloads, SSE, metrics, audit | **done** (integration tests) |
| Backend | settler (devnet send, mainnet multisig proposals) | **done** (builds; instruction bytes tested against Anchor) |
| Desktop | TULPA DePIN Operations (Tauri v2) | **done**: native build verified on Linux; macOS and Windows builds in CI; signing and notarization pending |
| Mobile | TULPA DePIN Operator (Capacitor 7) | **done**: web layer built, Android and iOS projects generated with permissions; store builds and push pending |
| Integration | Shared API, envelope formats, identities across Rust, TypeScript and Tulpa | **done** (cross-language fixtures) |
| Hardware | TPM / secure-element attestation in `claims`; Keystore / Secure Enclave device keys | planned |
| Firmware | `depin::` on the firmware VM (Ed25519 in `runtime/dyn`) | planned |

Outstanding dependencies are kept in the infrastructure repo: `docs/dependency-register.md`,
with step-by-step owner instructions in `docs/owner-actions.md`.

## 6. Documentation coverage

| Component | Documentation | Status |
|---|---|---|
| `tulpa-depin`, `depin::`, `std/depin`, CLI | [depin.md](depin.md), crate docs, README docs list, roadmap, site nav | complete |
| `std/fleet`, `std/ros2` | [fleet.md](fleet.md), libraries guide, site nav | complete |
| Examples | `examples/depin`, `examples/fleet_ops` (output checked by `cargo test`) | complete |
| Programs | infra `programs/README.md`, module docs, `docs/token-2022-extensions.md`, `docs/authorities.md` | complete; audit report pending |
| Tokenomics | infra `docs/tokenomics-model.md` (generated), model script | complete as a model |
| Backend and settler | infra `docs/api.md`, `docs/operations.md`, `services/depin-api/README.md` | complete |
| Apps | infra `apps/desktop/README.md`, `apps/mobile/README.md` | complete; store listings pending |
| Launch and dependencies | infra `docs/launch.md`, `docs/dependency-register.md` | complete |
| .RAV IDE, Tulpa Field, HermiTech-web | not changed by this work; cross-links to add once the infra repo is published | outstanding |

No component is production-ready yet. The software is implemented and tested, but the external
gates (audit, economic validation, multisig, legal review) have not been passed.
