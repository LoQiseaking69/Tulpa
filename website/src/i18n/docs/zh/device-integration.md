# Tulpa 的设备集成

每个设备都是内置对象。同一个脚本可以对两种后端之一运行：

| 后端 | 选择方式 | 通信对象 |
|---------|-------------|------------------|
| **sim**（默认） | `--sim` 或不加 | 内存中的总线：确定性、可脚本化，记录每笔事务 |
| **linux** | `--hw` 或 `TULPA_BACKEND=linux` | sysfs GPIO、`/dev/i2c-N`、`/dev/spidevB.C`、串口 TTY |

`sim::backend()` 返回 `"sim"` 或 `"linux"`，因此脚本可以只在仿真时预加载虚假的传感器数据。加上 `--trace` 可把每次设备调用及其结果打印到 stderr。

同样的设备代码也能编译为原生代码（`tulpa build`）。它可以运行在仿真总线上（`--target sim --exe`）、Linux 硬件上（`--target linux --exe`），或者通过每块开发板一个的小型 C HAL 作为微控制器固件运行（`--target rp2040`、`esp32`、`esp32c3` 等）。参见[原生与嵌入式目标](embedded.md)，以及用于编写可复用驱动的[驱动 SDK](drivers.md)。

## GPIO

⟦CODE 0⟧

向配置为输入的引脚写入是一个错误，而不是悄无声息的空操作。

**硬件说明：**
- **字符设备（默认）。** 当 `/dev/gpiochip0` 存在时，通过内核的 GPIO v2 uAPI 申请线路。这是现代接口：无需导出，也没有编号偏移。
  - 引脚编号是芯片上的线路偏移。在树莓派上就是 BCM 编号。
  - 用 `TULPA_GPIO_CHIP=gpiochip4` 选择另一个芯片。
  - 你需要对芯片设备有读写权限，通常通过 `gpio` 组获得。
- **sysfs 回退。** 当不存在芯片设备时使用，或用 `TULPA_GPIO=sysfs` 强制使用。它通过 `/sys/class/gpio` 工作。在 sysfs 编号有偏移的内核上，把 `TULPA_GPIO_BASE` 设为芯片的基址；`cat /sys/class/gpio/gpiochip*/base` 可以显示它。

## I2C

⟦CODE 1⟧

所有寄存器读取（`read_reg`、`read_regs`、`read_u16`、`read_i16`、`write_read`）都使用一次带**重复起始**的 `I2C_RDWR` 事务，这正是大多数传感器所期望的。`read_u16(reg, "little")` / `read_i16(reg, "little")` 用于小端设备。

## SPI

⟦CODE 2⟧

## UART

⟦CODE 3⟧

支持的波特率：从 1200 到 1,000,000 的标准档位。端口被设置为原始 8N1 模式。

## PID 控制器

⟦CODE 4⟧

## PWM 与舵机

⟦CODE 5⟧

在仿真器中，`sim::pwm(chip, channel)` 返回 `{period_ns, duty_ns, enabled}`。

## 查找设备

`I2C::scan(bus = 1)` 返回有响应的地址。
- 在硬件上，它像 `i2cdetect -r` 一样用 1 字节读取探测 0x03 到 0x77。
- 在仿真器中，它返回所有已打开或已预加载的地址。

## 录制与回放

⟦CODE 6⟧

磁带是纯文本。每行包含设备、操作、以十六进制表示的输入和输出，以及以毫秒计的时间戳。

**命令**必须按顺序匹配：GPIO 方向和写入、I2C 写入、SPI 传输、UART 发送、PWM 设置、CAN 发送和 BLE 请求。第一处差异就会使运行失败：`replay diverged at command #1: tape has gpio17 write [01], script did gpio17 write [00]`。如果脚本结束时还有未用到的已录制命令，运行同样会失败。

**输入**以随时间变化的信号形式回放：GPIO 读取、I2C 读取和寄存器读取，以及 UART `available`。读取返回设备在录制运行中那一时刻的值。因此规则可以以任意频率轮询，而只存储变化。UART 字节和 CAN 帧在录制时间线上到达后才会被投递。

**时序。** 带时间的磁带在虚拟时钟上回放。每条命令之后，时钟推进到该命令的录制时间。因此 `when … for` 防抖和 `after … within` 期限是对照硬件上实际发生的时序来判断的，一次 10 秒的现场运行可以在几毫秒内回放完毕。

2.0 版写出的不带时间戳的磁带仍会按顺序回放。

## CAN 总线

⟦CODE 7⟧

用 `sudo ip link set can0 up type can bitrate 500000` 启用接口，或用 `sudo ip link add vcan0 type vcan && sudo ip link set vcan0 up` 创建一个虚拟接口。

在仿真器中，同一接口上的套接字能看到彼此的帧，但看不到自己的帧。`sim::can_inject(iface, id, data)` 扮演另一个节点，`sim::can_sent(iface)` 列出已发送的内容。

## 低功耗蓝牙

⟦CODE 8⟧

Tulpa 直接在通道 4 的 L2CAP LE 套接字上使用 ATT 协议，因此不需要 BlueZ 的 D-Bus API。
- 长值通过 Read Blob 读取。
- 指示（indication）会被自动确认。
- 扫描使用原始 HCI 套接字，需要 root 权限，或 `CAP_NET_RAW` 和 `CAP_NET_ADMIN`。如果 `bluetoothd` 同时在扫描，请停止它。

仿真器是一个真正的 GATT 服务器：客户端对它运行同样的发现、读取、写入和通知协议。
- `sim::ble_device(address, name, {service: {characteristic: value}}, rssi)` 创建一个设备。
- `sim::ble_notify(address, uuid, data)` 推送一条通知。
- `sim::ble_written(address, uuid)` 返回脚本最后写入的值。

## 仿真器

每种设备类型的行为都与真实设备通常的行为一致：

- **GPIO。** 输出会记住自己的电平。输入读取 `sim::gpio_input(pin, level)` 驱动的电平。
- **I2C。** 每个地址有一个 256 字节的寄存器文件。你写入的第一个字节设置寄存器指针，之后的字节依次存入后续寄存器，读取从指针处自动递增。
- **SPI。** 默认情况下 MOSI 环回到 MISO。用 `sim::spi_respond(bus, cs, bytes)` 为下一次响应排队。
- **UART。** 默认情况下，你发送的内容会在接收端回来。若要扮演远端设备，用 `sim::uart_loopback(port, false)` 关闭环回，并用 `sim::uart_feed` 注入回复。

`sim::` 辅助函数：

| 函数 | 效果 |
|----------|--------|
| `sim::gpio_input(pin, level)` / `sim::gpio_level(pin)` | 驱动 / 查看引脚 |
| `sim::i2c_set(addr, reg, bytes[, bus])` / `sim::i2c_get(addr, reg[, n, bus])` | 预加载 / 查看寄存器 |
| `sim::spi_respond(bus, cs, bytes)` | 为下一次 SPI 响应排队 |
| `sim::uart_feed(port, data)` / `sim::uart_sent(port)` | 注入接收数据 / 取出所有已发送数据 |
| `sim::uart_loopback(port, on)` | 切换环回 |
| `sim::pwm(chip, ch)` | 查看 PWM 通道 |
| `sim::log()` / `sim::clear_log()` / `sim::reset()` | 事务日志与重置 |

这让硬件逻辑可以进行单元测试：

⟦CODE 9⟧

用 `tulpa test file.rav` 运行它。

## 从 Rust 中嵌入

⟦CODE 10⟧

求值器在原生栈上递归。请在栈空间充足的线程上运行深层脚本；`tulpa::run_captured` 会替你这样做。
