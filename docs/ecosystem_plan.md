# Tulpa DePIN and robotics ecosystem: audit, architecture and checklist

This is the working plan for building Tulpa into a DePIN and robotics-fleet ecosystem. It
records:

- what already exists and what each stage reuses
- the architecture
- the implementation checklist
- the decisions that belong to the owner

It's updated as each stage lands. Status words: **done** (implemented, tested, documented),
**in progress**, **blocked** (waiting on the named dependency) and **planned**.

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

## 3. Implementation checklist

| # | Stage | Item | Status |
|---|---|---|---|
| 1 | Audit | Repository audit, reuse map, architecture (this document) | **done** for this repo; .RAV IDE, Tulpa Field releases, HermiTech-web pending |
| 2 | Native DePIN | `depin::` Ed25519 identity on disk (0600) and ephemeral | **done** |
| 2 | Native DePIN | Domain-separated signed envelopes, canonical JSON, base58 | **done** |
| 2 | Native DePIN | Ledger: challenge-bound attestation + owner endorsement, per-owner device cap | **done** |
| 2 | Native DePIN | Receipts: replay protection, epoch window, per-resource caps, duplicate-work flags, revocation | **done** |
| 2 | Native DePIN | Epoch close → Merkle root, proofs, exact reward split, export/load with re-verification | **done** |
| 2 | Native DePIN | `std/depin` wrapper and Link verifier services; `examples/depin`; tests; `docs/depin.md` | **done** |
| 2 | Native DePIN | `tulpa depin` CLI (`id`, `verify`, `ledger inspect`) | planned |
| 2 | Native DePIN | Hardware attestation in `claims` (TPM 2.0 quote, ATECC608 / secure element) | planned |
| 2 | Native DePIN | Firmware VM `depin::` (Ed25519 in `runtime/dyn/crypto.c`) | planned |
| 2 | Native DePIN | Android Keystore / iOS Secure Enclave backed device keys (Link already does this) | planned |
| 3 | TLP on Solana | Anchor workspace: `tlp_registry`, `tlp_rewards` (root posting, proof claims), `tlp_stake` | blocked on D1 and D2 |
| 3 | TLP on Solana | Token-2022 mint with extension-by-extension evaluation | blocked on D1 |
| 3 | TLP on Solana | Devnet deployment, upgrade authority multisig, audit | blocked on D1 and D2 |
| 4 | Robotics/fleet | Fleet services on Link: inventory, health, task queue, command authorization by operator capability | planned |
| 4 | Robotics/fleet | ROS 2 bridge (Link ⇄ rclcpp/rclpy topics and services) | planned |
| 4 | Robotics/fleet | Signed OTA through registry signatures + `tulpa deploy` | planned |
| 5 | Backend | Verifier service (persistent ledger, HTTP + Link intake), settlement adapter, indexer | planned |
| 6 | Desktop | Fleet, DePIN and wallet docks | blocked on D3 |
| 7 | Mobile | Operator screens: QR provisioning, alerts, wallet endorsement | blocked on D3 |
| 8 | Integration | Shared schemas (envelope JSON schema), CI for all components, reproducible builds | planned |
| 9 | Docs | Per-component docs, doc coverage report (below) | in progress |

## 4. Decisions that belong to the owner

- **D1. Tokenomics parameters.** Total supply or uncapped, decimals, allocation (contributors,
  treasury, team with vesting, ecosystem), emission curve per epoch, epoch length. The code
  takes these as inputs. They aren't chosen here, and no figure in this repo is a financial
  projection.
- **D2. Legal and launch posture.** Whether TLP launches on mainnet, in which jurisdiction, and
  under what classification, before any mint authority exists outside devnet.
- **D3. Desktop and mobile shells.** The spec asks for Tauri v2 and Capacitor. Tulpa already has
  .RAV IDE on desktop and native Tulpa Field on Android and iOS, which embed the runtime
  directly. The options:
  - extend those apps (no duplication, full runtime access)
  - or build new Tauri/Capacitor operator consoles that talk to the backend, keeping Field as
    the on-device IDE
- **D4. Where the programs and services live.** Inside this repo (like `android/` and `ios/`)
  or in new repositories under HermiTech.

## 5. Documentation coverage

| Component | Docs | Status |
|---|---|---|
| `depin::`, `std/depin` | [`docs/depin.md`](depin.md), README docs list and roadmap, website nav | done |
| Example | [`examples/depin`](../examples/depin/main.rav) with `expected.txt` (checked by `cargo test`) | done |
| Architecture and checklist | this document | in progress |
| Anchor programs, backend, fleet, apps | written with each stage | not started |

No component is marked production-ready until its implementation, tests, integration, security
review and documentation are verified. `depin::` today is a complete, tested core library. It
hasn't had an external security review.
