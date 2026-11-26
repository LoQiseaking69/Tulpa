# Tulpa Link：机器人中间件

Tulpa Link 把机器人系统的各个部分连接起来：同一台机器上或跨网络的机器人、传感器、控制器和工具。它为 Tulpa 而生，并不是 ROS 2 或 DDS 的翻版：

- **单位是类型的一部分。** 声明为 `[m/s]` 的主题只接受速度。若某个订阅者为同一主题声明 `[m]`，节点相互发现时就会被报告为不兼容。数值以 SI 传输，因此 `[cm]` 订阅者和 `[m]` 发布者能精确互通。
- **同一个程序可在仿真网络上运行。** 默认传输是基于虚拟时钟的进程内网络，带有可设种子的延迟、抖动、丢包和分区，因此分布式测试是可复现的。
- **无代理、无 IDL、无代码生成。** 节点相互发现；模式（schema）就是一个 Tulpa 值。
- **远程数据可与语言的安全结构配合。** 每个主题都暴露一个信号，因此 `when` 规则和 `always` 包络可以监视来自另一台机器的数据。

⟦CODE 0⟧

## 节点与传输

`link.node(name, domain: 0, transport: nil, peers: [], security: nil, trust: nil, cipher: nil, identity: nil)`

| 传输 | 用途 |
|---|---|
| `"sim"`（默认） | 程序中的所有节点共享一个确定性网络。用 `link.network(latency: 2[ms], jitter: 1[ms], loss: 0.1, seed: 7)` 塑造它，用 `link.partition(a, b)` 切断链路。 |
| `"udp"` | 真实套接字。同一主机和同一局域网上的节点会自行发现彼此。对于广播到达不了的主机，传入 `peers: ["10.0.0.7"]`。 |

设置 `TULPA_LINK=udp` 即可在不修改代码的情况下切换整个程序。节点只能看到同一 `domain` 中的节点（UDP 上为 0 到 200）。

节点在自旋（spin）时工作：`node.spin()`、`link.spin_all()` 或 `link.spin_for(duration, period)`。请在你的控制回路中调用其中之一。

## 主题

⟦CODE 1⟧

**模式**

| 模式 | 接受 |
|---|---|
| `"any"` | 任何可以发送的东西；与所有模式兼容 |
| `"int"`、`"float"`、`"bool"`、`"str"` | 对应类型 |
| `"[m/s]"` | 具有该量纲的物理量；接收到的值以声明的单位显示 |
| `["[m]"]` | 该模式的列表 |
| `{x: "[m]", ok: "bool"}` | 恰好包含这些字段的记录 |

不符合的值会在 `publish` 时报错，例如 `/rover/speed: expected a quantity in [m/s], got a quantity in [m]`。

**服务质量**

| 选项 | 效果 |
|---|---|
| 尽力而为（默认） | 迟到和重复的消息会被丢弃；不重发。用于传感器数据流。 |
| `reliable: true`（两端都设） | 每条消息都会按序到达。发布者保留 `keep` 条消息用于重发。 |
| `latched: true` | 迟加入的订阅者会收到最后一个值。用于地图和配置。 |
| `deadline: 100[ms]` | 若这么长时间没有消息到达，会触发 `deadline` 事件。 |

## 服务与参数

⟦CODE 2⟧

请求会一直重发直到得到应答，服务器对每个请求只运行一次。处理程序抛出的错误会在调用方抛出。如果没有人提供该名称的服务，或超时已过，`call` 会抛出错误。

`serve_with_caller(name, f)` 还会传入调用方：`f(request, {peer, node, key})`。在安全节点上，`key` 是经 Noise 握手认证的调用方公钥（十六进制），因此服务可以按密钥授权。在不安全的节点上它为 `nil`。远程进程执行（`std/proc` 的 `serve_exec`）就构建在这之上。

⟦CODE 3⟧

⟦CODE 4⟧

## 事件与拓扑图

`node.on_event(f)` 接收 `{kind, ...}` 字典：`peer_joined`、`peer_lost`（静默 1.5 秒后，或对等方关闭时立即触发）、`deadline`，以及 `incompatible`（附带原因）。`node.peers()` 列出当前可见的节点。`node.graph()` 返回每个节点，以及它发布和订阅的主题、它提供的服务。

在 UDP 网络上，从终端运行：

⟦CODE 5⟧

.RAV IDE 在其 Network 面板中显示同样的拓扑图。

## 线格式

每个数据包一个 UDP 数据报，小端序：

⟦CODE 6⟧

| 类型 | 主体 |
|---|---|
| 1 announce | 名称，然后每个端点：角色（0 发布，1 订阅，2 服务）、主题、模式哈希 u32、标志（1 可靠，2 锁存）、最后序号 u64 |
| 2 data | 主题、序号 u64、时间戳 f64、值 |
| 3 nack | 主题、数量 u16、序号列表 |
| 4 request | 服务、请求 id u64、值 |
| 5 reply | 请求 id u64、ok u8、值 |
| 6 bye | 无 |

字符串是 u16 长度加 UTF-8。值带有标签：0 nil、1 false、2 true、3 int（i64）、4 float（f64）、5 字符串（u32 长度）、6 列表（u32 数量）、7 字典（u32 数量，键/值对）、8 物理量（SI 中的 f64，然后是八个 i8 量纲指数：m、kg、s、A、K、mol、cd、rad）。

节点每 250 ms 公告一次。在 UDP 上，节点绑定 `7400 + 16 × domain ... + 15` 中第一个空闲端口，并向 localhost 上的这些端口、广播地址以及每个 `peers` 地址公告。数据直接发送给匹配的订阅者。

## 安全

在 UDP 上，节点**默认加密并相互认证**（线格式版本 2）。在进程内的 `sim` 网络上，除非你要求（`security: "required"`），否则安全功能关闭，这让你能以确定性的方式测试安全代码。

⟦CODE 7⟧

| 选项 | 取值 |
|---|---|
| `security` | `"required"`（UDP 上默认）或 `"off"`。永远不会自动选择 off。 |
| `trust` | `"keyring"`（默认：你自己的密钥加上 `trusted` 文件）、公钥列表（仅限这些），或 `"any"`（加密，但接受任何密钥，因此无法防御中间人） |
| `cipher` | `"chacha20-poly1305"`（默认）或 `"aes-256-gcm"`。双方必须使用同一种。 |
| `identity` | 密钥文件路径（默认 `~/.tulpa/link/identity.key`，或 `$TULPA_LINK_HOME`） |

### 密钥

⟦CODE 8⟧

在程序中，相同的操作是 `tlink::identity() trust(key, label) untrust(key) revoke(key, reason) trusted() revoked()`。`tlink::recheck(node)` 会丢弃自开始以来密钥已被吊销的活动会话。

- **密钥存储。** 身份文件保存一对 X25519 密钥。它以 0600 权限创建在 0700 目录中，如果其他用户可读，Tulpa 拒绝加载它。它以原子方式创建，因此同时启动的两个节点总是共享同一个身份。
- **宿主应用。** Tulpa Field 和其他嵌入方可以用 `tulpa::link_sec::set_host_identity(private_key)` 把保存在平台存储（Android Keystore、iOS Keychain）中的密钥交给 Tulpa，而不使用文件。
- **永不暴露的内容。** 私钥永远不会出现在输出、事件、`info()` 或 `Debug` 输出中。
- **相同身份，相同主体。** 由同一身份启动的节点无需任何设置即可相互信任。这适用于一台机器，或同一用户的各个进程。
- **丢失密钥后的恢复。** 在每个对等方上吊销丢失的密钥，在设备上运行 `rotate`，然后信任新密钥。

### 协议

1. **发现。** 每个节点广播一个包含其节点 id 和名称的小型明文信标。主题和服务公告从不广播；它们以密封形式只发给已认证的对等方。
2. **握手。** 节点 id 较小的一方与另一节点发起 `Noise_XX_25519_<cipher>_BLAKE2s`（Noise 是 WireGuard 所基于的框架）。握手提供静态密钥的双向认证、来自临时 Diffie-Hellman 的前向保密，以及加密传输的节点名称。序言（prologue）绑定 `tulpa-link/2`、域和密码套件，因此不匹配的对等方会握手失败，而不是协商降级。
3. **信任检查。** 对等方的静态密钥必须受信任且未被吊销。否则握手会被放弃，`peer_rejected` 事件会报告该密钥和原因。
4. **传输。** 每个 Link 数据包都在会话密钥下用 AEAD 密封，并带有显式的 64 位计数器。外层头部会在密文内重复一份，并在解密后比对。1024 个数据包的滑动窗口拒绝重放。会话建立前发送的数据包会排队（最多 64 个），并在会话建立后投递。地址发生变化的对等方，一旦其数据包通过认证就会被跟随。
5. **重新协商密钥。** 发起方每 120 秒重新协商一次。会话在 180 秒后无法再发送。

该协议使用 [snow](https://github.com/mcginty/snow)（Noise）实现，其原语为 X25519、ChaCha20-Poly1305 或 AES-256-GCM，以及 BLAKE2s。Tulpa 没有实现任何自己的密码算法。

### 威胁模型

| 攻击者 | 结果 |
|---|---|
| 网络上的窃听者 | 只能看到信标：节点 id、节点名称和流量大小。主题、值、服务和参数都是加密的。 |
| 主动攻击者（注入、修改、重放、重排） | 伪造或修改的数据包无法通过认证。重放会被窗口拒绝。头部改动会被检测到。 |
| 出示自己密钥的中间人 | 除非该密钥受信任，否则会被拒绝。使用 `trust: "any"` 时这种攻击会成功；这正是 "any" 的含义。 |
| 转发数据报的中继或桥接 | 可以丢弃、延迟或重排，但无法读取或伪造。会话是节点身份之间的端到端会话。 |
| 设备密钥被盗 | 在所有地方吊销它。被盗前录下的会话仍保持私密（前向保密）。 |
| 降级为明文或更弱的密码套件 | 明文 v1 数据包会被丢弃并报告为 `insecure_peer`。密码套件被绑定在握手中。 |
| 拒绝服务 | 除基础防护外不在范围内：按地址限制握手发起速率，队列有界。 |

不受保护的：谁在何时与谁通信（流量分析）；信标中的节点名称；以及在已被攻破的节点上发生的任何事情。

### 固件

固件 VM 的节点与主机使用相同的线格式 v2：Noise_XX_25519_ChaChaPoly_BLAKE2s 握手、密封数据包、重放窗口和密钥重新协商，因此开发板和主机节点可以端到端加密，直接通过 UDP，或通过 UART 上的 `tulpa link bridge`。它已与主机实现做过对照测试。

- **默认设置。** UDP 和 UART 节点默认是安全的，与主机相同。仿真网络保持明文。`security: "off"`（两端都设）保持明文 Link v1。
- **原语。** 原样内置未修改：用于 X25519 和 RFC 8439 ChaCha20-Poly1305 的 [Monocypher](https://monocypher.org) 4.0.2，以及用于 BLAKE2s 的 BLAKE2 参考实现（`runtime/dyn/crypto.c`，由 `vendor-crypto.sh` 从固定的提交重新生成）。固件节点只使用 ChaCha20-Poly1305；AES-GCM 仅限主机。
- **随机性。** 临时密钥来自 `tulpa_hal_random()`：Linux 上来自操作系统，ESP32 上来自硬件 RNG（`esp_fill_random`），RP2040/RP2350 上来自 `pico_rand`。没有它的自定义 HAL 移植层无法启动安全节点。
- **身份。** 开发板没有密钥文件，因此其身份被写入镜像：

  ```sh
  TULPA_LINK_HOME=keys/rover tulpa link id                # create the board's key once
  tulpa build rover.rav --target rp2040 --dynamic --link-identity keys/rover/identity.key
  tulpa link trust <the key it printed> rover             # on the computers it talks to
  ```

  `TULPA_LINK_IDENTITY=<file>` 对由 CMake 驱动的构建（ESP-IDF 项目模板）做同样的事。密钥只进入目标文件，不会进入留在旁边的 `.ll`。在没有写入密钥的 Linux 构建上，节点像在主机上一样使用密钥文件。
- **信任。** `trust: [keys]` 和 `trust: "any"` 的行为与主机相同。在 Linux 上，密钥环文件（`trusted`、`revoked`）同样适用。在微控制器上，请列出它应接受的密钥。

在 Link 安全功能出现之前编写的 UDP 程序默认会加密。共享同一身份的节点（同一台机器上的同一用户）无需改动即可继续工作。其他机器上的节点需要执行一次 `tulpa link trust`，或使用 `security: "off"`。

### TCP 通道的 TLS 1.3

联合仿真通过 TCP 运行，远程连接使用 TLS 1.3：

⟦CODE 9⟧

- **仅 TLS 1.3。** 实现为使用 ring 提供程序的 rustls。只提供 TLS 1.2 的服务器会握手失败。
- **服务器身份。** 服务器证书会对照你的 `ca` 证书包检查；未提供 `ca` 时对照 Mozilla 根证书检查。
- **双向 TLS。** `cert` 和 `key` 用于出示客户端证书。
- **默认值**来自 `TULPA_TLS_CA`、`TULPA_TLS_CERT` 和 `TULPA_TLS_KEY`。
- **明文。** 除非设置了 `TULPA_COSIM_INSECURE=1`，否则 `cosim::connect` 拒绝对回环地址以外的任何地址使用明文。
- **.RAV IDE 的服务器。** `python -m tulpa_bridge serve --model m.xml --host 0.0.0.0 --tls-cert srv.pem --tls-key srv.key [--client-ca clients.pem]` 为远程程序托管一个联合仿真器（在 Python 中：`CoSimServer(..., tls=tls_context(cert, key, client_ca))`）。它只提供 TLS 1.3，没有 TLS 时拒绝监听回环地址以外的地址。

## 在微控制器上

`import "std/link"` 在固件中可用。使用它的程序运行在[固件版 Tulpa VM](embedded.md#the-whole-language-on-a-microcontroller) 上，该 VM 包含节点的 C 实现：相同的线格式、加密（参见[固件](#firmware)）、发现、模式、可靠和锁存投递、服务和参数。它已在两个方向上与主机实现做过对照测试（固件节点与主机节点在加密和明文两种模式下交换可靠主题和服务调用）。

| 开发板 | 传输 | 如何接入机群 |
|---|---|---|
| ESP32 系列 | `"udp"`（默认） | Wi-Fi。在 `idf.py menuconfig` → Tulpa 中设置网络（`TULPA_WIFI_SSID`、`TULPA_WIFI_PASSWORD`）；项目模板会在程序启动前加入该网络 |
| 树莓派及其他 Linux 开发板 | `"udp"`（默认） | 开发板自己的网络 |
| RP2040 及其他没有网络协议栈的开发板 | `"uart"` | 一根串口线，连接到运行 `tulpa link bridge` 的电脑 |
| 仿真开发板（`--target sim`） | `"sim"`（默认） | 进程内网络，配合 `link.network(latency:, loss:, seed:)` |

⟦CODE 10⟧

⟦CODE 11⟧

桥接程序只转发数据报，因此会话运行在开发板和电脑上的节点之间：桥接程序无法读取或伪造流量。

桥接程序是一个 Linux 工具。它把来自开发板的每个数据包转发到 UDP 域，并把在该域上收到的每个数据包转发给开发板，因此开发板的节点会像其他节点一样出现在 `tulpa link graph` 中，主题、服务和参数在两个方向上都能工作。一个串口帧是 `COBS(目标节点 id: u64，0 表示所有人 | 数据包 | CRC-16/CCITT)`，后跟一个零字节。

`examples/firmware_vm` 是一个完整程序：一棵行为树、一个状态机和一个节点，无需修改即可在仿真器和 Pico 上运行。

## 限制

- 静态编译的固件没有节点；导入 `std/link` 的固件程序运行在 Tulpa VM 上（见下文）。
- 固件节点只使用 ChaCha20-Poly1305 加密（AES-GCM 仅限主机），并且开发板需要在构建时写入其身份（参见[固件](#firmware)）。
- 一个数据报承载一条消息，因此一条消息必须能放进 64 KiB。
