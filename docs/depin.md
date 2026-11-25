# DePIN: device identity and verifiable contributions

`depin::` and `std/depin` give a Tulpa device a cryptographic identity and let it prove the work
it contributes to a decentralized physical infrastructure network (DePIN): compute, storage,
bandwidth, sensing, robot tasks. A verifier admits devices, checks their signed receipts and
closes each epoch into a Merkle root and per-device totals. That root and those totals are
everything a settlement program needs, whichever chain pays out.

The module is chain-agnostic and has no network dependency. It adds no crates: it uses the `ring`
crate Tulpa already ships for Link security.

```tulpa
import "std/depin"

let dev = depin.Device(network: "hermi-compute", owner: wallet_pubkey)   # key in ~/.tulpa/depin
let led = depin.ledger("hermi-compute", {gpu_ms: 3600000}, max_devices_per_owner: 8)

let nonce = led.challenge(dev.pubkey())
led.admit(dev.attest(nonce), owner_endorsement)          # device + owner wallet signatures
print(led.accept(dev.receipt(0, "gpu_ms", 1200, "job-42")))   # {ok: true, leaf: ...}

let batch = led.close(0)               # {epoch, root, count, totals}
let pay = depin.rewards(depin.score(batch.totals, {gpu_ms: 1}), 1000000)
```

The full runnable program is [`examples/depin`](../examples/depin/main.rav): three devices on a
simulated Tulpa Link network, a verifier node, refused replays, caps, duplicate work and a
sybil attempt, then settlement and a Merkle proof.

## Identity

| Call | Result |
|---|---|
| `depin::identity(path=nil, create=false)` | the device key on disk. Default `$TULPA_DEPIN_HOME/device.key`, else `~/.tulpa/depin/device.key`. Created with mode 0600; refused if group or others can read it. |
| `depin::ephemeral(seed_hex=nil)` | an in-memory key. With a 64-hex-digit seed it is deterministic (simulation and tests). |

A `DeviceIdentity` has `pubkey()` (alias `address()`), `public_hex()`, `fingerprint()`,
`source()` and `sign(kind, payload)`.

Keys are **Ed25519**, so `pubkey()` is base58 and is also a valid Solana address. The device key
is separate from the Tulpa Link key (X25519, used for Noise sessions). `Device.bind_link(hex)`
signs a `link-binding` statement that ties the two together.

## Envelopes

`id.sign(kind, payload)` returns:

```
{v: 1, kind: "receipt", payload: {...}, signer: "<base58 pubkey>", sig: "<base58 64-byte sig>"}
```

The signature covers exactly these bytes:

```
tulpa-depin/v1\n<kind>\n<canonical JSON of payload>
```

Canonical JSON has object keys sorted, no whitespace, and integers written as integers. Because
the kind is inside the signed bytes, an attestation can't be replayed as a receipt.
`depin::message(kind, payload)` returns the exact string, so other signers can reproduce it:

- **A wallet** (Phantom, Solflare, a Ledger) signs it with `signMessage`. That's how the owner's
  endorsement is produced on desktop or mobile.
- **The Solana Ed25519 program** verifies it, so an on-chain program can check a device
  signature through instruction introspection.

| Call | Result |
|---|---|
| `depin::verify(env, signer=nil, kind=nil)` | `true` if the signature is valid and the signer and kind match when given |
| `depin::open(env)` | `{kind, payload, signer}`. Raises if the envelope is invalid. |
| `depin::canonical(value)` | canonical JSON |
| `depin::sha256(data)` / `depin::leaf(data)` | hex digest / Merkle leaf hash |
| `depin::base58_encode(hex_or_bytes)` / `depin::base58_decode(s)` | base58 ⇄ hex |

**Use integers for anything that is summed or paid.** Floats serialize deterministically in
Tulpa, but other languages can print them differently and that breaks signatures. Express
amounts in a base unit: `gpu_ms`, `byte_hours`, `tasks`.

## Admission (anti-sybil)

Getting a device admitted takes three steps. Each one closes a hole:

1. `led.challenge(device)` issues a fresh 16-byte nonce. It can be used once.
2. The **device** signs an `attestation`:
   `{network, device, owner, nonce, claims}`. `claims` holds hardware and firmware facts
   (model, firmware hash, and later a TPM or secure-element quote).
3. The **owner wallet** signs an `endorsement`: `{network, device, owner, nonce}`.

`led.admit(attestation, endorsement)` refuses a device when:

- either signature is bad
- the envelopes are for another network
- the owner and the device are the same key
- the nonce is stale or wasn't issued
- the device is already registered
- the owner already has `max_devices_per_owner` active devices

Without the owner's signature, anyone could flood the network with keys. With it, sybil
resistance comes down to how costly wallets are, plus the per-owner cap. Stake-weighted caps
come with the on-chain program (see [the ecosystem plan](ecosystem_plan.md)).

## Receipts

`dev.receipt(epoch, resource, amount, work_id, evidence=nil)` signs:

```
{network, device, epoch, seq, resource, amount, work_id, evidence?}
```

`led.accept(env)` returns `{ok: true, leaf}` or `{ok: false, reason}`. The reason starts with a
category: `signature`, `kind`, `network`, `signer`, `malformed`, `unregistered`, `revoked`,
`replay`, `epoch`, `resource`, `cap` or `duplicate`. `led.summary().rejected` counts rejections
by category.

| Rule | Why |
|---|---|
| `seq` strictly greater than the device's last accepted `seq` | Stops replay. `Device` uses the wall clock in milliseconds by default (`clock: true`), so the sequence survives restarts. A clock that goes backwards fails safe: the receipt is refused, never double-counted. |
| `epoch` ≤ current and ≥ current − `grace_epochs`, not closed, not before admission | Late or back-dated claims are refused. |
| `amount` ≤ the resource's per-device, per-epoch cap | Bounds what one key can claim. Overclaims are refused and recorded in `led.flags()`. |
| `work_id` unique per epoch | One job can't be paid twice. A second device claiming another device's job is flagged `duplicate_work`. |
| device not revoked | `led.revoke(device, reason)` takes effect immediately. |

`evidence` is an optional hash of the work's output. It lets an auditor or a challenge protocol
re-execute and compare. Receipts summarize work. Telemetry streams and control traffic stay on
ordinary Link topics and never go through the ledger.

## Epochs and settlement

| Call | Result |
|---|---|
| `led.advance(epoch)` | starts a later epoch. Receipts within `grace_epochs` stay accepted. |
| `led.close(epoch)` | `{epoch, root, count, totals}`. Freezes the epoch and moves past it. |
| `led.closed(epoch)` | that result again, or `nil` |
| `led.proof(epoch, i)` | `{leaf, root, proof: [{hash, left}]}` for receipt `i` |
| `depin.merkle_verify(leaf, proof, root)` | checks a proof |
| `depin::merkle_root(leaves)` / `depin::merkle_proof(leaves, i)` | the tree over your own leaves |

The tree hashes leaves as `SHA-256(0x00 ‖ signed message)` and nodes as
`SHA-256(0x01 ‖ left ‖ right)`. An odd node is promoted unchanged, never duplicated, so two
different receipt lists can't share a root. An empty epoch has the all-zero root.

## Rewards

`depin.score(totals, weights)` turns `{device: {resource: amount}}` into one integer weight per
device: the sum of `amount × weight[resource]`.

`depin::rewards(weights, pool)` splits an integer `pool` of base units (for example token base
units at the mint's decimals) in proportion to those weights. It uses largest-remainder
rounding with ties broken by key order, and the math is 128-bit. The parts always sum to
`pool` exactly, and the same inputs always give the same split. That lets a backend, an
auditor and an on-chain program agree to the last unit.

The emission schedule (how big `pool` is in each epoch) is a tokenomics decision. It isn't
encoded here.

## Persistence

`led.export()` returns the full state as canonical JSON: devices, sequence numbers, pending
receipts, closed epochs with their leaves, flags and rejection counts.

`depin.load(state)` rebuilds a ledger from that export and re-verifies everything:

- every pending receipt goes through the normal acceptance path again, signature included
- every closed epoch's root is recomputed from its leaves

A tampered export is refused.

## Over Tulpa Link

`depin.serve_verifier(node, ledger)` serves these services on a Link node:

- `/depin/<network>/challenge`
- `/depin/<network>/admit`
- `/depin/<network>/receipt`
- `/depin/<network>/summary`

On the device side, `dev.join(node, endorse_fn)` and `dev.submit(node, receipt)` call them. On
UDP these calls travel inside Link's Noise_XX sessions. The receipts are signed on their own
anyway, so they verify the same way whatever carried them: Link, HTTP or a file.

## HTTP API client

`depin.Api(url: ...)` talks to the HermiTech `depin-api`, or any server that implements the
same `/v1`. It uses `curl` through `proc::`, so the process policy applies.

| Method | Does |
|---|---|
| `challenge(device)` | gets a one-use nonce for the attestation |
| `admit(attestation, endorsement)` | asks the server to admit the device |
| `submit(receipt)` / `submit_batch(list)` | sends receipts; returns `{ok, leaf}` or `{ok: false, reason}` |
| `claims(wallet)` | reads a wallet's payout claims |
| `health()` / `network()` | server status |
| `next_workload(id)`, `report_status(id, status)`, `commands(id, after)` | requests signed with the device key (`x-tulpa-*` headers over the body hash) |

## What this module is not

- It doesn't move tokens or submit transactions. Settlement is a separate component that reads
  closed epochs.
- It doesn't prove that work happened physically. It proves **who** claims **what**, and it
  enforces limits on claims. How much you trust a claim depends on the evidence, on spot-check
  audits and on hardware attestation in `claims`. A secure-element quote is the planned next
  step.
- Reward figures computed here are arithmetic on claims. They aren't financial projections.

## Settlement (chain-neutral)

A closed epoch is settled in two steps.

1. **Payouts.** `depin.payouts(ledger, batch, weights, pool)` splits `pool` across devices by
   score. It then sums each owner wallet's share and builds the **payout tree**, which has one
   leaf per recipient.
2. **Submission.** An adapter submits the tree. `depin.settle(adapter, ledger, batch, weights,
   pool)` does both steps.

A payout leaf is fixed-width binary, so any chain can rebuild it without JSON:

```
SHA-256(0x00 ‖ "tulpa-depin/v1/payout" ‖ epoch u64 LE ‖ recipient (32 bytes) ‖ amount u64 LE)
```

The tree uses the same node rule as receipts. `depin::payout_leaf(epoch, recipient, amount)` and
`depin::payout_tree(epoch, {recipient: amount})` return `{epoch, root, total, count, claims}`,
and each claim carries its own `proof`.

| Adapter | What it does |
|---|---|
| `depin.NullSettlement()` | keeps submissions in memory (simulation, tests) |
| `depin.FileSettlement(dir: "...")` | writes `epoch-N.json` (`tulpa-depin-settlement/1`) for an external settler |
| your own `struct X impl Settlement` | `name()` and `submit(batch, tree)`, for another chain or a database |

The HermiTech TLP settlement service reads these batches and posts the root to the Solana
rewards program. Recipients claim with their proof there. Nothing in Tulpa depends on TLP or
Solana. A network can settle on any chain, or on none.

**External wallets.** Browser, phone and hardware wallets sign `depin.message(kind, payload)`
themselves. `depin.external_envelope(kind, payload, pubkey, sig)` wraps the result and verifies
it.

## Emission schedule

`depin.emission(epoch, allocation, era_epochs = 104)` gives the base units released in an
epoch. The allocation is released in halving eras: era *k* releases `allocation / 2^(k+1)`,
split evenly over its `era_epochs` epochs. The total can never exceed `allocation`. The Solana
rewards program uses the same formula as its on-chain cap. With TLP's proposed 500,000,000-token
contributor allocation (9 decimals) and weekly epochs, epoch 0 releases 2,403,846.15 TLP, and
the rate halves every 104 weeks.

## Command line

```
tulpa depin id [--key PATH]                    device address (creates the key on first use)
tulpa depin message KIND PAYLOAD_JSON          the exact bytes that are signed
tulpa depin sign KIND PAYLOAD_JSON [--key P]   sign with the device key
tulpa depin verify FILE|-                      check an envelope
tulpa depin attest NETWORK OWNER NONCE [--claims JSON] [--key P]
                                               attestation for onboarding (QR: | qrencode -t ansiutf8)
tulpa depin ledger FILE                        load an exported ledger (re-verified) and summarize it
tulpa depin payout EPOCH FILE                  payout tree for {recipient: amount}
tulpa depin emission EPOCH [--allocation N] [--era N]
```
