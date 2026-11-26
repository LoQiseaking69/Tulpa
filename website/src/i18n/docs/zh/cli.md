# CLI 参考

Tulpa 的一切都通过一个二进制文件 `tulpa` 完成。不带参数时它会启动 REPL。

## 命令

| 命令 | 作用 |
|---|---|
| `tulpa <file> [args...]` | 运行程序。额外参数可通过 `ARGS` 获取。`tulpa run <file>` 与之相同。 |
| `tulpa repl` | 交互式提示符（不带文件时的默认行为）。命令：`:log`、`:reset`、`:quit`。 |
| `tulpa test <file>...` | 运行 `define_test!` 块。 |
| `tulpa check <file>...` | 仅解析并报告语法错误。 |
| `tulpa ast <file>` | 输出解析得到的语法树。 |
| `tulpa verify [--trials=N] <file>...` | 用每个带契约的函数自身的 `require` / `ensure` 对其进行模糊测试。 |
| `tulpa prove [--strict] [--json] [--trials=N] <file>...` | 针对所有输入静态证明 `ensure` 子句、断言、结构体与循环不变式、调用前置条件和非零除数；对尚未确定的部分进行测试并打印反例。若有任何内容被驳斥，退出码为 1（`--strict`：或未被证明时）。参见[证明安全性](safety.html)。 |
| `tulpa graph <file>...` | 为每个 `machine` 打印 Mermaid `stateDiagram-v2` 源码。 |
| `tulpa bytecode <file>` | 显示为每个符合条件的函数生成的 VM 字节码。 |
| `tulpa emit-llvm <file> [--target T] [-o out.ll]` | 打印程序的 LLVM IR。 |
| `tulpa build <file> [--target T] [-o out] [--exe] [--shared] [--sim] [--dynamic] [--link-identity KEY] [-O0..3]` | 原生编译。输出目标文件加 C 头文件、独立可执行文件（`--exe`，用于 `sim` 和 `linux` 目标；若程序不能完全原生编译则回退为包），或共享库。对于微控制器目标，静态子集之外的程序会构建到固件版 Tulpa VM 上；`--dynamic` 在任何目标上都强制使用 VM。`--link-identity` 为加密的 Link 节点把 Tulpa Link 身份写入镜像。需要 clang 14+。参见[原生与嵌入式目标](embedded.html)。 |
| `tulpa targets` | 列出原生目标：`sim`、`linux`、`rp2040`、`esp32`、`esp32s2`、`esp32s3`、`esp32c3`、`esp32c6`、`cortex-m0`、`cortex-m4f`、`riscv32`。 |
| `tulpa new <dir> --board B` | 为某块开发板搭建固件项目（Pico SDK、ESP-IDF 或 Linux Makefile）。 |
| `tulpa runtime <dir> [--target T]` | 写出 C 运行时和 HAL 移植层，用于你自己的构建系统。 |
| `tulpa bundle <file> [-o out] [--hw] [--runtime BIN]` | 生成携带运行时、程序及其导入内容的独立可执行文件：完整语言，无需安装。`--runtime` 接受为另一台机器构建的 Tulpa 二进制文件。 |
| `tulpa deploy [dir] [--port P] [--host user@host] [--dry-run] [--no-flash] [--force]` | 针对 `tulpa new` 项目：证明、在仿真器上检查、用开发板 SDK 构建、烧录。参见[仿真与验证](simulation.html)。 |
| `tulpa link graph [--domain N]` / `tulpa link echo <topic>` | 列出运行中 Tulpa Link 网络的节点、主题和服务，或打印某个主题的消息。参见 [Tulpa Link](link.html)。 |
| `tulpa link bridge <serial-port> [--baud N] [--domain N]` | 把节点使用 `"uart"` 传输的微控制器接入 UDP 域（Linux）。 |
| `tulpa link id \| trust <key> \| revoke <key> \| rotate` | 管理本机的 Tulpa Link 身份及其信任的密钥。参见 [Tulpa Link](link.html)。 |
| `tulpa pkg init \| add \| remove \| install \| update \| publish \| search \| info \| verify \| audit ...` | 包管理：语义化版本解析、`tulpa.lock`、签名发布、按平台的原生构建（`install --platform os-arch`）。参见[包](packages.html)。 |
| `tulpa registry serve [--root DIR] [--port N] [--tls-cert C --tls-key K]` | 运行包注册表（HTTP 或 TLS 1.3）。 |
| `tulpa lsp` | 通过 stdio 提供给编辑器的语言服务器。 |

## 标志

| 标志 | 效果 |
|---|---|
| `--sim` | 使用内存中的设备仿真器（默认）。 |
| `--hw` | 使用真实的 Linux 硬件：gpiochip / sysfs GPIO、`/dev/i2c-*`、`/dev/spidev*`、TTY、SocketCAN、`hci0`。等同于 `TULPA_BACKEND=linux`。 |
| `--trace` | 将每次设备调用及其结果记录到 stderr。 |
| `--record F` | 把所有设备通信连同时间戳录制到磁带文件 `F`。 |
| `--replay F` | 用磁带 `F` 应答设备调用，在第一次出现偏差时失败。 |
| `--virtual-time` | 仿真时钟：`sleep` 和 `every!` 节拍立即推进。用于测试时序规则。 |
| `--no-vm` | 全部在树遍历解释器上运行（不使用字节码层）。等同于 `TULPA_NO_VM=1`。 |
| `-V`, `--version` | 打印版本。 |
| `-h`, `--help` | 显示用法。 |

## 退出码

| 代码 | 含义 |
|---|---|
| `0` | 正常 |
| `1` | 测试失败 |
| `2` | 用法错误 |
| `65` | 语法错误 |
| `70` | 运行时错误 |

## 环境变量

| 变量 | 使用者 | 用途 |
|---|---|---|
| `TULPA_BACKEND` | `tulpa` | `linux` 选择硬件后端，类似 `--hw`。 |
| `TULPA_NO_VM` | `tulpa` | `1` 禁用字节码 VM。 |
| `TULPA_PATH` | `tulpa`、.RAV IDE | `import` 的额外库搜索路径。 |
| `TULPA_TELEMETRY` | `tlm::` | `1` 使 `tlm::*` 调用输出 `@@tlm {json}` 行。由 .RAV IDE 设置。 |
| `TULPA_COSIM` | `cosim::connect()` | 联合仿真服务器的地址。由 .RAV IDE 设置。 |
| `TULPA_BIN` | .RAV IDE | 要使用的 `tulpa` 二进制文件路径。 |
| `TULPA_LINK_IDENTITY` | `tulpa build` | 要写入固件的 Tulpa Link 密钥文件，类似 `--link-identity`（用于 CMake 驱动的构建）。 |
| `TULPA_PKG_PLATFORM` | `tulpa pkg install` | 安装原生包构建所针对的 `<os>-<arch>`，类似 `--platform`。 |
| `TULPA_CLANG` | `tulpa build` | 要使用的 clang 二进制文件。ESP32、S2 和 S3 构建需要 Espressif 的 clang，它会在 `~/.espressif` 中被自动找到。 |
| `TULPA_LINK` | `std/link` | 节点的默认传输：`sim` 或 `udp`。 |
| `TULPA_GPIOCHIP` | 原生 `linux` 目标 | 要使用的 gpiochip 设备（默认 `/dev/gpiochip0`）。 |

## 常用做法

⟦CODE 0⟧
