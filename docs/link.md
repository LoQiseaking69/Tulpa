# Tulpa Link: robotics middleware

Tulpa Link connects the parts of a robot system: robots, sensors, controllers and tools on
one machine or across a network. It is built for Tulpa and it is not a copy of ROS 2 or DDS:

- **Units are part of the type.** A topic declared as `[m/s]` only accepts speeds. A subscriber
  that declares `[m]` for the same topic is reported as incompatible when the nodes discover
  each other. Values travel in SI, so a `[cm]` subscriber and a `[m]` publisher interoperate
  exactly.
- **The same program runs on a simulated network.** The default transport is an in-process
  network on the virtual clock with seeded latency, jitter, loss and partitions, so a
  distributed test is reproducible.
- **No broker, no IDL, no code generation.** Nodes discover each other; a schema is a Tulpa
  value.
- **Remote data works with the language's safety constructs.** Every topic exposes a signal, so
  `when` rules and `always` envelopes can watch data from another machine.

```tulpa
import "std/link"

let rover = link.node("rover")
let speed = rover.advertise("/rover/speed", "[m/s]")

let base = link.node("base")
let seen = base.subscribe("/rover/speed", "[km/h]", deadline: 100[ms])
always seen.signal.get() == nil or seen.signal.get() <= 5[km/h] else { base.call("/rover/stop") }

link.spin_for(300[ms])        # let the nodes discover each other
speed.publish(0.4[m/s])
link.spin_for(10[ms])
print(seen.latest)            # 1.44 km/h
```

## Nodes and transports

`link.node(name, domain: 0, transport: nil, peers: [], security: nil, trust: nil, cipher: nil, identity: nil)`

| Transport | Use |
|---|---|
| `"sim"` (default) | Every node in the program shares a deterministic network. Shape it with `link.network(latency: 2[ms], jitter: 1[ms], loss: 0.1, seed: 7)` and cut links with `link.partition(a, b)`. |
| `"udp"` | Real sockets. Nodes on one host and on the same LAN find each other by themselves. Pass `peers: ["10.0.0.7"]` for hosts that broadcast does not reach. |

Set `TULPA_LINK=udp` to switch a whole program without editing it. Nodes only see nodes in the
same `domain` (0 to 200 on UDP).

A node does its work when it spins: `node.spin()`, `link.spin_all()`, or
`link.spin_for(duration, period)`. Call one of them from your control loop.

## Topics

```tulpa
let t = node.advertise(name, schema, reliable: false, latched: false, keep: 32)
t.publish(value)

let s = node.subscribe(name, schema, handler, reliable: false, deadline: nil)
s.latest; s.count; s.from; s.stamp; s.signal      # handler(value, meta) is optional
```

**Schemas**

| Schema | Accepts |
|---|---|
| `"any"` | anything that can be sent; compatible with every schema |
| `"int"`, `"float"`, `"bool"`, `"str"` | that type |
| `"[m/s]"` | a quantity with that dimension; received values display in the declared unit |
| `["[m]"]` | a list of that schema |
| `{x: "[m]", ok: "bool"}` | a record with exactly those fields |

A value that does not fit is an error at `publish`, for example
`/rover/speed: expected a quantity in [m/s], got a quantity in [m]`.

**Quality of service**

| Option | Effect |
|---|---|
| best effort (default) | Late and duplicate messages are dropped; nothing is resent. For sensor streams. |
| `reliable: true` (both ends) | Every message arrives, in order. The publisher keeps `keep` messages for resending. |
| `latched: true` | A subscriber that joins late receives the last value. For maps and configuration. |
| `deadline: 100[ms]` | A `deadline` event fires if no message arrives for that long. |

## Services and parameters

```tulpa
arm.serve("/arm/home", |req| { home(); "ok" })
let reply = base.call("/arm/home", nil, timeout: 2[s])
```

Requests are resent until answered, and a server runs each request once. An error raised by
the handler is raised at the caller. `call` raises if nobody serves the name or the timeout
passes.

`serve_with_caller(name, f)` also passes the caller: `f(request, {peer, node, key})`. On a secure
node, `key` is the caller's public key (hex) as authenticated by the Noise handshake, so a
service can authorise by key. On an insecure node it's `nil`. Remote process execution
(`std/proc`'s `serve_exec`) is built on this.

```tulpa
arm.serve_with_caller("/arm/stop", |req, c| {
    if not (c.key in operators) { error("not an operator") }
    stop(); "stopped"
})
```

```tulpa
rover.param("speed_limit", 1.5[m/s])
base.get_param("rover", "speed_limit")
base.set_param("rover", "speed_limit", 1[m/s])      # 1[m] would be rejected: wrong dimension
```

## Events and the graph

`node.on_event(f)` receives `{kind, ...}` dicts: `peer_joined`, `peer_lost` (after 1.5 s of
silence, or at once when the peer closes), `deadline`, and `incompatible` (with the reason).
`node.peers()` lists the nodes currently seen. `node.graph()` returns every node with the
topics it publishes and subscribes to and the services it offers.

From a terminal, on a UDP network:

```
tulpa link graph [--domain N]             # nodes, topics, services
tulpa link echo /rover/speed [--domain N] # print messages as they arrive
```

.RAV IDE shows the same graph in its Network dock.

## Wire format

One UDP datagram per packet, little-endian:

```
"TL" | version u8 = 1 | kind u8 | domain u16 | node id u64 | body
```

| Kind | Body |
|---|---|
| 1 announce | name, then per endpoint: role (0 pub, 1 sub, 2 service), topic, schema hash u32, flags (1 reliable, 2 latched), last sequence u64 |
| 2 data | topic, sequence u64, stamp f64, value |
| 3 nack | topic, count u16, sequences |
| 4 request | service, request id u64, value |
| 5 reply | request id u64, ok u8, value |
| 6 bye | nothing |

Strings are a u16 length plus UTF-8. Values are tagged: 0 nil, 1 false, 2 true, 3 int (i64),
4 float (f64), 5 string (u32 length), 6 list (u32 count), 7 dict (u32 count, key/value pairs),
8 quantity (f64 in SI, then eight i8 dimension exponents: m, kg, s, A, K, mol, cd, rad).

Nodes announce every 250 ms. On UDP, a node binds the first free port of
`7400 + 16 × domain ... + 15` and announces to those ports on localhost, on the broadcast
address and on each `peers` address. Data is sent directly to matching subscribers.

## Security

On UDP, nodes are **encrypted and mutually authenticated by default** (wire version 2). On the
in-process `sim` network, security is off unless you ask for it (`security: "required"`), which
gives you a deterministic way to test secure code.

```tulpa
let arm = link.node("arm", transport: "udp")                     # security: "required"
let lab = link.node("lab", transport: "udp", trust: ["3b1f…c9e2"])  # pin exactly one peer key
print(arm.security())     # {mode, protocol, cipher, key, peers: [...], rekeys, rejected, dropped}
```

| Option | Values |
|---|---|
| `security` | `"required"` (default on UDP) or `"off"`. Off is never chosen automatically. |
| `trust` | `"keyring"` (default: your own key plus the `trusted` file), a list of public keys (only those), or `"any"` (encrypted, but any key is accepted, so there is no protection against a man in the middle) |
| `cipher` | `"chacha20-poly1305"` (default) or `"aes-256-gcm"`. Both peers must use the same one. |
| `identity` | path to a key file (default `~/.tulpa/link/identity.key`, or `$TULPA_LINK_HOME`) |

### Keys

```
tulpa link id                      # your public key (creates the identity on first use)
tulpa link trust <key> [label]     # admit a peer
tulpa link untrust <key>
tulpa link revoke <key> [reason]   # refuse a key from now on, even with trust: "any"
tulpa link rotate                  # new identity; the old one is kept as identity.key.old
tulpa link trusted | revoked
```

From programs, the same operations are `tlink::identity() trust(key, label) untrust(key)
revoke(key, reason) trusted() revoked()`. `tlink::recheck(node)` drops live sessions whose key
has been revoked since they started.

- **Key storage.** The identity file holds an X25519 key pair. It is created with mode 0600 in a
  0700 directory, and Tulpa refuses to load it if other users can read it. It is created
  atomically, so two nodes starting together always share one identity.
- **Host apps.** Tulpa Field and other embedders can hand Tulpa a key kept in platform storage
  (Android Keystore, iOS Keychain) with `tulpa::link_sec::set_host_identity(private_key)` instead of
  using a file.
- **What is never exposed.** Private keys never appear in output, events, `info()` or `Debug`
  output.
- **Same identity, same principal.** Nodes started from the same identity trust each other with
  no setup. That covers one machine, or one user's processes.
- **Recovery after a lost key.** Revoke the lost key on every peer, run `rotate` on the device,
  then trust the new key.

### Protocol

1. **Discovery.** Each node broadcasts a small plaintext beacon containing its node id and name.
   Topic and service announcements are never broadcast; they travel sealed, to authenticated
   peers only.
2. **Handshake.** The lower node id starts `Noise_XX_25519_<cipher>_BLAKE2s` with the other node
   (Noise is the framework WireGuard is built on). The handshake gives mutual authentication of
   static keys, forward secrecy from ephemeral Diffie-Hellman, and node names carried encrypted.
   The prologue binds `tulpa-link/2`, the domain and the cipher, so a mismatched peer fails the
   handshake instead of negotiating down.
3. **Trust check.** The peer's static key must be trusted and not revoked. If it isn't, the
   handshake is abandoned and a `peer_rejected` event reports the key and the reason.
4. **Transport.** Every Link packet is sealed with AEAD under the session keys, with an explicit
   64-bit counter. The outer header is repeated inside the ciphertext and compared after
   decryption. A 1024-packet sliding window rejects replays. Packets sent before a session
   exists are queued (up to 64) and delivered when it does. A peer that changes address is
   followed once its packets authenticate.
5. **Rekeying.** The initiator renegotiates every 120 s. A session can't send after 180 s.

The protocol is implemented with [snow](https://github.com/mcginty/snow) (Noise), whose
primitives are X25519, ChaCha20-Poly1305 or AES-256-GCM, and BLAKE2s. Tulpa implements no
cryptographic algorithm of its own.

### Threat model

| Attacker | Outcome |
|---|---|
| Eavesdropper on the network | Sees beacons only: node ids, node names and traffic volume. Topics, values, services and parameters are encrypted. |
| Active attacker (inject, modify, replay, reorder) | Forged or modified packets fail authentication. Replays are refused by the window. Header changes are detected. |
| Man in the middle presenting its own key | Refused unless that key is trusted. With `trust: "any"`, this attack succeeds; that is what "any" means. |
| Relay or bridge forwarding datagrams | Can drop, delay or reorder, but can't read or forge. Sessions are end to end between node identities. |
| Stolen device key | Revoke it everywhere. Sessions recorded before the theft stay private (forward secrecy). |
| Downgrade to plaintext or a weaker cipher | Plaintext v1 packets are dropped and reported as `insecure_peer`. The cipher is bound into the handshake. |
| Denial of service | Out of scope beyond basics: handshake initiations are rate-limited per address and queues are bounded. |

Not protected: who talks to whom, and when (traffic analysis); node names in beacons; and
anything that happens on a compromised node.

### Firmware

The firmware VM's node speaks the same wire v2 as the host: Noise_XX_25519_ChaChaPoly_BLAKE2s
handshakes, sealed packets, the replay window and rekeying, so a board and a host node encrypt
end to end, directly over UDP or through `tulpa link bridge` on a UART. It is tested against
the host implementation.

- **Defaults.** UDP and UART nodes are secure by default, as on the host. The sim network stays
  plaintext. `security: "off"` (on both sides) keeps plaintext Link v1.
- **Primitives.** Vendored, unmodified: [Monocypher](https://monocypher.org) 4.0.2 for X25519
  and RFC 8439 ChaCha20-Poly1305, and the BLAKE2 reference implementation for BLAKE2s
  (`runtime/dyn/crypto.c`, regenerated from pinned commits by `vendor-crypto.sh`). Firmware
  nodes use ChaCha20-Poly1305 only; AES-GCM is host-only.
- **Randomness.** Ephemeral keys come from `tulpa_hal_random()`: the OS on Linux, the hardware
  RNG on ESP32 (`esp_fill_random`), `pico_rand` on RP2040/RP2350. A custom HAL port without it
  can't start a secure node.
- **Identity.** A board has no key file, so its identity is provisioned into the image:

  ```sh
  TULPA_LINK_HOME=keys/rover tulpa link id                # create the board's key once
  tulpa build rover.rav --target rp2040 --dynamic --link-identity keys/rover/identity.key
  tulpa link trust <the key it printed> rover             # on the computers it talks to
  ```

  `TULPA_LINK_IDENTITY=<file>` does the same for builds driven by CMake (the ESP-IDF project
  template). The key goes into the object file only, not into the `.ll` left next to it. On
  Linux builds without a provisioned key, the node uses the key file as on the host.
- **Trust.** `trust: [keys]` and `trust: "any"` work as on the host. On Linux the keyring files
  (`trusted`, `revoked`) apply too. On a microcontroller, list the keys it should accept.

UDP programs written before Link security encrypt by default. Nodes sharing an identity (the
same user on one machine) keep working unchanged. Nodes on other machines need `tulpa link trust`
once, or `security: "off"`.

### TLS 1.3 for TCP channels

Co-simulation runs over TCP, and remote connections use TLS 1.3:

```tulpa
let sim = cosim::connect("tls://sim.lab:7000", {"ca": "lab-ca.pem", "cert": "me.pem", "key": "me.key"})
print(sim.security())     # {transport: "tls", version: "TLSv1_3", cipher: "TLS13_AES_256_GCM_SHA384", ...}
```

- **TLS 1.3 only.** The implementation is rustls with the ring provider. A server that offers
  TLS 1.2 fails the handshake.
- **Server identity.** The server's certificate is checked against your `ca` bundle, or against
  the Mozilla roots when no `ca` is given.
- **Mutual TLS.** `cert` and `key` present a client certificate.
- **Defaults** come from `TULPA_TLS_CA`, `TULPA_TLS_CERT` and `TULPA_TLS_KEY`.
- **Plaintext.** `cosim::connect` refuses plaintext to anything but loopback unless
  `TULPA_COSIM_INSECURE=1` is set.
- **.RAV IDE's server.** `python -m tulpa_bridge serve --model m.xml --host 0.0.0.0 --tls-cert
  srv.pem --tls-key srv.key [--client-ca clients.pem]` hosts a co-simulator for remote programs
  (from Python: `CoSimServer(..., tls=tls_context(cert, key, client_ca))`). It serves TLS 1.3
  only and refuses to listen beyond loopback without TLS.

## On a microcontroller

`import "std/link"` works in firmware. A program that uses it runs on the
[Tulpa VM for firmware](embedded.md#the-whole-language-on-a-microcontroller), which contains a
C implementation of the node: the same wire format, encryption (see [Firmware](#firmware)),
discovery, schemas, reliable and latched delivery, services and parameters. It is tested against
the host implementation in both directions (a firmware node and a host node exchanging a
reliable topic and a service call, encrypted and in plaintext).

| Board | Transport | How it reaches the fleet |
|---|---|---|
| ESP32 family | `"udp"` (the default) | Wi-Fi. Set the network in `idf.py menuconfig` → Tulpa (`TULPA_WIFI_SSID`, `TULPA_WIFI_PASSWORD`); the project template joins it before the program starts |
| Raspberry Pi and other Linux boards | `"udp"` (the default) | the board's network |
| RP2040 and other boards without a network stack | `"uart"` | a serial cable to a computer running `tulpa link bridge` |
| the simulated board (`--target sim`) | `"sim"` (the default) | the in-process network, with `link.network(latency:, loss:, seed:)` |

```
# firmware (Pico): a node on UART0, encrypted
let node = link.node("rover", transport: "uart", port: "uart0", baud: 115200)
let speed = node.advertise("/rover/speed", "[m/s]", reliable: true)
```

```
# build it with an identity (here: your own, so the board and your computer trust each other
# with no further setup; give each board its own key for a fleet, see Firmware above)
tulpa build rover.rav --target rp2040 --dynamic --link-identity ~/.tulpa/link/identity.key

# the computer at the other end of the cable
tulpa link bridge /dev/ttyUSB0 --baud 115200 --domain 0
tulpa link echo /rover/speed
```

The bridge only forwards datagrams, so the session runs between the board and the computer's
node: the bridge can't read or forge the traffic.

The bridge is a Linux tool. It forwards every packet from the board to the UDP domain and every
packet it receives on the domain to the board, so the board's node appears in `tulpa link
graph` like any other, and topics, services and parameters work in both directions. A serial
frame is `COBS(destination node id: u64, 0 for everyone | packet | CRC-16/CCITT)` followed by
a zero byte.

`examples/firmware_vm` is a complete program: a behaviour tree, a state machine and a node,
which runs on the simulator and on a Pico unchanged.

## Limits

- Statically compiled firmware has no node; a firmware program that imports `std/link` runs on
  the Tulpa VM (see below).
- Firmware nodes encrypt with ChaCha20-Poly1305 only (AES-GCM is host-only), and a board needs
  its identity provisioned at build time (see [Firmware](#firmware)).
- A datagram carries one message, so a message has to fit in 64 KiB.
