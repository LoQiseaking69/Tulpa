# 驱动 SDK

Tulpa 3.3 让你完全用 Tulpa 编写硬件驱动。同一个驱动可以用在三个地方：

- 仿真器，用于测试和 CI；
- Linux 开发板（`--hw`）；
- 微控制器的原生固件（`tulpa build --target rp2040`）。

SDK 由三部分组成：

1. **接口。** 这是具名的方法签名集合。结构体声明 `impl Imu`，Tulpa 会在定义结构体时检查它。
2. **`std/driver`。** 该模块包含标准驱动接口，以及可原生编译的位和字节辅助函数。
3. **`std/drivers/*`。** 这些是 MPU-6050、PCA9685 和 MCP3008 的参考驱动。开始编写新驱动时可以复制一个。

## 接口

⟦CODE 0⟧

- 接口方法有签名但没有方法体。参数和返回类型是可选的。像 `-> [m]` 这样的单位返回类型是契约的一部分。
- `struct S impl A, B` 会在定义 `S` 时检查。缺少方法、参数数量不同，或返回单位不匹配都会被报告。例如：`struct Bad implements Thermometer but has no method temperature(self)`。
- 接口名可以用作参数类型。`fn log(s: Rangefinder)` 接受任何实现了它的结构体，包括通过扩展它的接口实现的。
- `implements(x, "Rangefinder")` 在运行时测试是否符合接口。在原生代码中它会在编译时折叠。
- 接口像其他名称一样由模块导出：`from "std/driver" import Imu`。

## `std/driver`

| 接口 | 方法 |
|---|---|
| `Driver` | `probe(self) -> bool`、`init(self)` |
| `Imu: Driver` | `update`、`accel_x/y/z -> [m/s^2]`、`gyro_x/y/z -> [rad/s]` |
| `Thermometer: Driver` | `temperature -> [K]` |
| `Rangefinder: Driver` | `distance -> [m]` |
| `Adc: Driver` | `read_raw(channel) -> int`、`read_volts(channel) -> [V]` |
| `PwmController: Driver` | `set_frequency(f: [Hz])`、`set_pulse(channel, width: [s])` |

这些辅助函数作用于普通整数并带有契约，因此可以原生编译：

| 辅助函数 | 含义 |
|---|---|
| `bits(v, shift, width)` | 提取位字段 |
| `with_bits(v, shift, width, x)` | 替换位字段 |
| `bit(v, n)` | 测试某一位 |
| `twos(v, nbits)` | 对二进制补码值做符号扩展 |
| `u16_be/u16_le(a, b)`、`i16_be/i16_le(a, b)` | 合并两个字节 |
| `lo8(v)`、`hi8(v)` | 拆分一个 16 位值 |

`Regmap(bus)` 把 I2C 或 SPI 设备包装为寄存器文件，提供 `read`、`write`、`field`、`set_field` 和 `update`。它只能在解释器上运行，因为它的 `dev` 字段可以容纳任一种总线类型。原生驱动把总线字段的类型写为 `bus: I2C`，并直接调用总线。

## 编写可原生编译的驱动

内置驱动遵循以下规则，因此能为每个目标构建：

- **为每个字段标注类型。** 写 `bus: I2C` 和 `ax: [m/s^2] = 0[m/s^2]`，而不是 `ax = 0`。原生结构体有固定布局，编译器会尽量推断，但显式类型还能带来更好的错误信息。
- **使用设备方法。** `read_reg`、`write_reg`、`read_regs`、`write`、`read`、`transfer` 在每个后端上的行为都相同。
- **使用定长数组。** 使用像 `[0, 0, 0]` 和 `[0] * 6` 这样的字面量，并对 `read_regs` 的结果做下标访问。字典、闭包和 `try/catch` 不能原生编译。
- **为公开 API 加上契约。** `require angle >= 0[deg] and angle <= self.range` 会在每个目标上成为一项检查。在微控制器上，违反时会调用 `tulpa_hal_panic`。

⟦CODE 1⟧

## 在仿真器上测试驱动

用 `sim::` 钩子加载设备的寄存器，运行驱动，并检查结果。然后原生构建同一个文件，比较两次输出：

⟦CODE 2⟧

⟦CODE 3⟧

`examples/drivers` 正是这样做的，`cargo test` 在每次构建时都会检查它。`sim::` 钩子只在 `--target sim` 下，或在 QEMU 中运行的固件目标加上 `--sim` 时才能编译。在真实硬件上它们会被拒绝。

## 参考驱动

| 模块 | 器件 | 实现 |
|---|---|---|
| `std/drivers/mpu6050` | InvenSense MPU-6050/6500 IMU（I2C） | `Imu`、`Thermometer` |
| `std/drivers/pca9685` | NXP PCA9685 16 通道 PWM/舵机（I2C） | `PwmController` |
| `std/drivers/mcp3008` | Microchip MCP3008 8 通道 10 位 ADC（SPI） | `Adc` |
