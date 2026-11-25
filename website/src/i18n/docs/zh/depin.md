# DePIN：设备身份与可验证贡献

`depin::` 和 `std/depin` 为 Tulpa 设备提供密码学身份，并让它证明自己为去中心化物理基础设施网络（DePIN）贡献的工作：算力、存储、带宽、传感、机器人任务。验证者负责接纳设备、检查其签名凭证，并将每个周期（epoch）结算为一个 Merkle 根和各设备的总量。无论由哪条链支付，结算程序所需的就是这个根和这些总量。

该模块与链无关，也不依赖网络。它不引入新的 crate：使用的是 Tulpa 已为 Link 安全而提供的 `ring` crate。

⟦CODE 0⟧

完整的可运行程序是 [`examples/depin`](../examples/depin/main.rav)：在仿真的 Tulpa Link 网络上有三台设备和一个验证节点，演示被拒绝的重放、上限、重复工作和一次女巫攻击尝试，然后进行结算并给出 Merkle 证明。

## 身份

| 调用 | 结果 |
|---|---|
| `depin::identity(path=nil, create=false)` | 磁盘上的设备密钥。默认 `$TULPA_DEPIN_HOME/device.key`，否则为 `~/.tulpa/depin/device.key`。以 0600 权限创建；若组或其他用户可读则拒绝使用。 |
| `depin::ephemeral(seed_hex=nil)` | 内存中的密钥。提供 64 位十六进制种子时是确定性的（用于仿真和测试）。 |

`DeviceIdentity` 提供 `pubkey()`（别名 `address()`）、`public_hex()`、`fingerprint()`、`source()` 和 `sign(kind, payload)`。

密钥是 **Ed25519**，因此 `pubkey()` 是 base58 编码，同时也是有效的 Solana 地址。设备密钥与 Tulpa Link 密钥（X25519，用于 Noise 会话）是分开的。`Device.bind_link(hex)` 会签署一份 `link-binding` 声明，将两者绑定在一起。

## 信封

`id.sign(kind, payload)` 返回：

⟦CODE 1⟧

签名恰好覆盖以下字节：

⟦CODE 2⟧

规范 JSON 的对象键已排序、不含空白，整数按整数书写。由于 kind 位于签名字节之内，证明（attestation）无法被当作凭证（receipt）重放。`depin::message(kind, payload)` 返回这个确切的字符串，以便其他签名者复现：

- **钱包**（Phantom、Solflare、Ledger）用 `signMessage` 签署它。桌面或移动端上所有者的背书就是这样产生的。
- **Solana Ed25519 程序**验证它，因此链上程序可以通过指令内省检查设备签名。

| 调用 | 结果 |
|---|---|
| `depin::verify(env, signer=nil, kind=nil)` | 若签名有效，且给定的 signer 和 kind 匹配，则为 `true` |
| `depin::open(env)` | `{kind, payload, signer}`。信封无效时抛出异常。 |
| `depin::canonical(value)` | 规范 JSON |
| `depin::sha256(data)` / `depin::leaf(data)` | 十六进制摘要 / Merkle 叶哈希 |
| `depin::base58_encode(hex_or_bytes)` / `depin::base58_decode(s)` | base58 ⇄ 十六进制 |

**凡是需要求和或支付的量都用整数。** 浮点数在 Tulpa 中的序列化是确定的，但其他语言可能以不同方式打印它们，从而破坏签名。请用基础单位表示数量：`gpu_ms`、`byte_hours`、`tasks`。

## 接纳（防女巫）

让设备被接纳需要三步，每一步都堵住一个漏洞：

1. `led.challenge(device)` 签发一个新的 16 字节 nonce，只能使用一次。
2. **设备**签署一份 `attestation`：`{network, device, owner, nonce, claims}`。`claims` 包含硬件和固件信息（型号、固件哈希，以后还会有 TPM 或安全元件报价）。
3. **所有者钱包**签署一份 `endorsement`：`{network, device, owner, nonce}`。

出现以下情况时，`led.admit(attestation, endorsement)` 会拒绝设备：

- 任一签名无效
- 信封属于另一个网络
- 所有者和设备是同一把密钥
- nonce 已过期或并非由验证者签发
- 设备已注册
- 所有者已拥有 `max_devices_per_owner` 台活跃设备

没有所有者签名，任何人都可以用密钥淹没网络。有了它，抵御女巫攻击的能力就取决于钱包的获取成本，再加上每个所有者的上限。按质押加权的上限将随链上程序一起推出（参见[生态计划](ecosystem_plan.md)）。

## 凭证

`dev.receipt(epoch, resource, amount, work_id, evidence=nil)` 签署：

⟦CODE 3⟧

`led.accept(env)` 返回 `{ok: true, leaf}` 或 `{ok: false, reason}`。reason 以一个类别开头：`signature`、`kind`、`network`、`signer`、`malformed`、`unregistered`、`revoked`、`replay`、`epoch`、`resource`、`cap` 或 `duplicate`。`led.summary().rejected` 按类别统计拒绝次数。

| 规则 | 原因 |
|---|---|
| `seq` 严格大于该设备上次被接受的 `seq` | 阻止重放。`Device` 默认使用以毫秒计的墙钟时间（`clock: true`），因此序列在重启后依然有效。时钟回拨时安全失败：凭证被拒绝，绝不会重复计数。 |
| `epoch` ≤ 当前周期且 ≥ 当前周期 − `grace_epochs`，未关闭，且不早于接纳时间 | 迟到或倒填日期的声明会被拒绝。 |
| `amount` ≤ 该资源每设备每周期的上限 | 限制单把密钥能声明的量。超额声明被拒绝并记录在 `led.flags()` 中。 |
| `work_id` 在每个周期内唯一 | 同一项工作不能被支付两次。另一台设备声明他人的工作会被标记为 `duplicate_work`。 |
| 设备未被吊销 | `led.revoke(device, reason)` 立即生效。 |

`evidence` 是工作输出的可选哈希，可供审计者或挑战协议重新执行并比对。凭证是对工作的摘要。遥测流和控制流量仍走普通的 Link 主题，从不经过账本。

## 周期与结算

| 调用 | 结果 |
|---|---|
| `led.advance(epoch)` | 开始一个更晚的周期。`grace_epochs` 范围内的凭证仍会被接受。 |
| `led.close(epoch)` | `{epoch, root, count, totals}`。冻结该周期并越过它。 |
| `led.closed(epoch)` | 再次返回上述结果，或 `nil` |
| `led.proof(epoch, i)` | 凭证 `i` 的 `{leaf, root, proof: [{hash, left}]}` |
| `depin.merkle_verify(leaf, proof, root)` | 检查证明 |
| `depin::merkle_root(leaves)` / `depin::merkle_proof(leaves, i)` | 基于你自己的叶子构建的树 |

该树将叶子哈希为 `SHA-256(0x00 ‖ signed message)`，将节点哈希为 `SHA-256(0x01 ‖ left ‖ right)`。奇数节点原样上提，绝不复制，因此两份不同的凭证列表不可能共享同一个根。空周期的根全为零。

## 奖励

`depin.score(totals, weights)` 将 `{device: {resource: amount}}` 转换为每台设备的一个整数权重：`amount × weight[resource]` 之和。

`depin::rewards(weights, pool)` 按这些权重的比例拆分以基础单位计的整数 `pool`（例如按铸币精度计的代币基础单位）。它使用最大余数法取整，平局按键顺序打破，运算为 128 位。各部分之和恰好等于 `pool`，相同输入总是得到相同的拆分。这样后端、审计者和链上程序可以精确到最后一个单位达成一致。

释放计划（每个周期的 `pool` 有多大）属于代币经济学决策，未在此处编码。

## 持久化

`led.export()` 以规范 JSON 返回完整状态：设备、序列号、待处理凭证、已关闭周期及其叶子、标记和拒绝计数。

`depin.load(state)` 从该导出重建账本，并重新验证所有内容：

- 每个待处理凭证都会再次经过正常的接受流程，包括签名验证
- 每个已关闭周期的根都会从其叶子重新计算

被篡改的导出会被拒绝。

## 通过 Tulpa Link

`depin.serve_verifier(node, ledger)` 在 Link 节点上提供以下服务：

- `/depin/<network>/challenge`
- `/depin/<network>/admit`
- `/depin/<network>/receipt`
- `/depin/<network>/summary`

在设备端，`dev.join(node, endorse_fn)` 和 `dev.submit(node, receipt)` 调用它们。在 UDP 上，这些调用在 Link 的 Noise_XX 会话中传输。凭证本身已经签名，所以无论通过何种方式传输（Link、HTTP 还是文件），验证方式都相同。

## HTTP API 客户端

`depin.Api(url: ...)` 与 HermiTech 的 `depin-api` 或任何实现相同 `/v1` 的服务器通信。它通过 `proc::` 使用 `curl`，因此进程策略同样适用。

| 方法 | 作用 |
|---|---|
| `challenge(device)` | 获取用于证明的一次性 nonce |
| `admit(attestation, endorsement)` | 请求服务器接纳设备 |
| `submit(receipt)` / `submit_batch(list)` | 发送凭证；返回 `{ok, leaf}` 或 `{ok: false, reason}` |
| `claims(wallet)` | 读取某个钱包的支付领取项 |
| `health()` / `network()` | 服务器状态 |
| `next_workload(id)`、`report_status(id, status)`、`commands(id, after)` | 用设备密钥签名的请求（基于请求体哈希的 `x-tulpa-*` 头） |

## 本模块不做什么

- 它不转移代币，也不提交交易。结算是读取已关闭周期的独立组件。
- 它不证明工作在物理上确实发生。它证明的是**谁**声明了**什么**，并对声明施加限制。对一项声明的信任程度取决于证据、抽查审计以及 `claims` 中的硬件证明。安全元件报价是计划中的下一步。
- 此处计算的奖励数字只是对声明的算术运算，不是财务预测。

## 结算（与链无关）

已关闭的周期分两步结算。

1. **支付。** `depin.payouts(ledger, batch, weights, pool)` 按得分在设备间拆分 `pool`，然后汇总每个所有者钱包的份额，并构建**支付树**，每个接收者对应一个叶子。
2. **提交。** 由适配器提交该树。`depin.settle(adapter, ledger, batch, weights, pool)` 一次完成两步。

支付叶子是定宽二进制，因此任何链都能在不使用 JSON 的情况下重建它：

⟦CODE 4⟧

该树使用与凭证相同的节点规则。`depin::payout_leaf(epoch, recipient, amount)` 和 `depin::payout_tree(epoch, {recipient: amount})` 返回 `{epoch, root, total, count, claims}`，每个领取项都带有自己的 `proof`。

| 适配器 | 作用 |
|---|---|
| `depin.NullSettlement()` | 将提交保存在内存中（仿真、测试） |
| `depin.FileSettlement(dir: "...")` | 为外部结算者写出 `epoch-N.json`（`tulpa-depin-settlement/1`） |
| 你自己的 `struct X impl Settlement` | 实现 `name()` 和 `submit(batch, tree)`，用于其他链或数据库 |

HermiTech 的 TLP 结算服务读取这些批次，并将根发布到 Solana 奖励程序。接收者在那里凭证明领取。Tulpa 中没有任何部分依赖 TLP 或 Solana。网络可以在任何链上结算，也可以完全不上链。

**外部钱包。** 浏览器、手机和硬件钱包自行签署 `depin.message(kind, payload)`。`depin.external_envelope(kind, payload, pubkey, sig)` 封装结果并进行验证。

## 释放计划

`depin.emission(epoch, allocation, era_epochs = 104)` 给出某个周期释放的基础单位数量。配额按减半纪元释放：第 *k* 纪元释放 `allocation / 2^(k+1)`，在其 `era_epochs` 个周期内平均分配。总量永远不会超过 `allocation`。Solana 奖励程序使用相同的公式作为链上上限。按照 TLP 提议的 500,000,000 枚贡献者配额（9 位小数）和每周一个周期，第 0 周期释放 2,403,846.15 TLP，此后释放速率每 104 周减半。

## 命令行

⟦CODE 5⟧
