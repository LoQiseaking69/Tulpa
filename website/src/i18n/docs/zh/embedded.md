# 原生与嵌入式目标

`tulpa build` 通过 LLVM 把整个 Tulpa 程序编译为原生代码。自 3.3 起，它覆盖了语言的很大一部分：

- 结构体（带不变式）；
- 设备；
- 状态机；
- `always` 监视器；
- `every!` 循环；
- 顶层代码。

输出可以是用于 Linux 或仿真器的独立可执行文件，也可以是用于微控制器固件的目标文件。

⟦CODE 0⟧

## 目标

| 目标 | 芯片 / 平台 | 最终链接所用的工具链 |
|---|---|---|
| `sim` | 主机、仿真设备、虚拟时钟 | clang（内置） |
| `linux` | 主机、gpiochip v2、i2c-dev、spidev、termios、sysfs PWM | clang（内置） |
| `rp2040` | 树莓派 Pico（Cortex-M0+） | Pico SDK 2.x |
| `esp32c3`、`esp32c6` | ESP32-C3/C6（RISC-V） | ESP-IDF 5.x |
| `esp32`、`esp32s2`、`esp32s3` | ESP32 / S2 / S3（Xtensa） | ESP-IDF 5.x，外加 Espressif 的 clang |
| `cortex-m0`、`cortex-m4f`、`riscv32` | 通用 | 你自己的启动代码和 HAL |

对于 ESP32、S2 和 S3，Tulpa 需要 Espressif 的 clang，因为上游 LLVM 没有 `-mcpu=esp32`。用 `python $IDF_PATH/tools/idf_tools.py install esp-clang` 安装它。`tulpa` 会在 `~/.espressif/tools/esp-clang` 和 `$IDF_TOOLS_PATH` 中查找它，你也可以设置 `TULPA_CLANG`。

嵌入式构建默认使用 `-Os -ffunction-sections`。传入 `-O0` 到 `-O3` 可以覆盖这一设置。

## 哪些内容能原生编译

**值**
- `int`、`float`、`bool`，以及带单位的物理量（以 SI 双精度存储；量纲在构建时检查）
- `str` 字面量和参数
- 定长数组（带边界检查，负下标从末尾计数）

**结构体**
- 字段
- 可以引用前面字段的默认值
- 方法和静态方法
- 不变式，在构造、方法调用和字段写入后检查
- `struct S impl Interface`
- 以接口为类型的参数

**设备**
- `GPIO`、`I2C`、`SPI`、`UART`、`PWM`、`Servo`，方法和错误信息与解释器相同

**状态机**
- 状态、带参数的事件、守卫、全局转换
- `m.state`、`m.send("event")`、`reset()`

**控制**
- `if` / `while` / `for` / `loop`
- 对数字、范围、多选（`1 | 2`）、绑定和守卫的 `match`
- `error("...")`
- `every!(period[, count], { ... })`（支持 `break`）、`repeat!`
- `require` / `ensure`
- `always cond [else { ... }]`，在每次设备调用、字段写入、全局写入和状态转换后重新检查

**调用**
- 默认参数、关键字参数、函数与方法之间的调用
- `time::sleep/millis/micros`、数学内置函数、`implements()`

**输出**
- `print`、f-string、`format(x, ".3f")`
- 打印时的 `q.to("unit")`

**模块**
- `from "std/drivers/mpu6050" import Mpu6050` 和模块别名会被展平为一个编译单元

**静态子集之外**
- 字典
- 闭包和 lambda
- `try` / `catch`
- 任务和信号
- `when` 规则
- 带列表模式的 `match`
- 打印之外的字符串构建

每个被跳过的函数都会连同原因一起列出。顶层使用了这些特性的程序依然可以部署到任何地方：

- 在微控制器目标上，`tulpa build` 会把整个程序放到[固件版 Tulpa VM](#the-whole-language-on-a-microcontroller) 上；
- 在宿主目标上（`sim`、`linux` 或不加 `--target`），`--exe` 会回退为[包](#the-whole-language-in-one-executable)。

## 在微控制器上运行整个语言

⟦CODE 1⟧

当固件构建的顶层程序无法被静态编译器处理时，Tulpa 会把它编译为 T-code（程序的一种紧凑树形表示），目标文件携带的是它而不是机器码。固件版 Tulpa VM `tulpa_dyn.c` 负责运行它。该 VM 是可移植的 C11 代码，除 C 库外没有依赖；`tulpa new` 和 `tulpa runtime` 会把它写在 `tulpa_rt.c` 旁边，项目模板已经会编译它，而链接器会把它从不需要它的固件中去掉（Pico 上一个静态的闪灯程序仍只有 48 KB）。

语言中的一切都能在那里运行：字典、列表和字符串（UTF-8）、闭包、`try` / `catch`、支持所有模式的 `match`、带不变式和运算符重载的结构体、接口、状态机、信号、`when` / `always` / `after … within` 规则、任务、宏、契约、计量单位（包括运行时由字符串构造的单位）、模块、设备、`pack::` 和 `json::`，以及用 Tulpa 源码编写的标准库：`std/plan`、`std/link`、`std/frame`、`std/driver` 及其驱动、`std/world`、`std/verify`、`std/lipm`、`std/topics`、`std/rtl`，以及（在仿真开发板构建中的）`std/emu`。

**行为相同，并经过检查。** VM 与解释器对照测试：`tests/dyn/` 中的程序和示例必须在两者上打印相同的输出，既在主机上，也在 QEMU 下作为带 RP2040 的 256 KB RAM 的 Cortex-M0 代码，以及作为 RV32IMC（ESP32-C3 的指令集）代码。`tulpa build --target sim --exe --dynamic app.rav -o app` 在你的电脑上把任意程序构建到 VM 上，让你能运行与开发板完全相同的东西。

**开销。**

| | Cortex-M0，`-Os` |
|---|---|
| VM 代码（`tulpa_dyn.c`） | 107 KB 闪存 |
| 含 C 库浮点格式化和数学函数的完整固件 | 约 200 KB 闪存，外加程序 |
| 程序 | 每个语法节点约 23 字节闪存（`std/plan` 为 64 KB，`std/link` 为 28 KB）；就地读取，从不复制到 RAM |
| 固定 RAM | 38 KB（2048 个槽位的值栈；用 `-DTULPA_DYN_STACK=N` 修改） |
| 堆 | 程序存活对象所需的空间；垃圾在调用和循环迭代时回收 |

Pico（2 MB 闪存，264 KB RAM）运行一个导入 `std/plan` 和 `std/link` 的程序还绰绰有余。相对同一颗 CPU 而言，它的执行速度大致与桌面字节码 VM 相当，远慢于静态原生代码：需要以千赫级频率运行的控制回路，请放在符合静态子集的程序中。

**调优**（`tulpa_dyn.c` 的编译定义）：

| 定义 | 微控制器上的默认值 | 含义 |
|---|---|---|
| `TULPA_DYN_STACK` | 2048 | 值栈槽位数，每个 16 字节 |
| `TULPA_DYN_C_STACK` | 24576（Pico 和 ESP-IDF 模板中为 44000） | VM 可使用的 C 栈字节数；超过后调用会失败并抛出可捕获的 `stack overflow` 错误，而不是破坏内存。一次嵌套的 Tulpa 调用约占 600 字节，因此 24 KB 约可容纳 40 层。请给线程比这略多一些的空间（模板把 `PICO_STACK_SIZE` 和 `CONFIG_ESP_MAIN_TASK_STACK_SIZE` 设为 48 KB） |
| `TULPA_DYN_GC_BYTES` | 12288 | 两次垃圾回收之间的分配量，至少为此值 |
| `TULPA_DYN_DEPTH` | 2500 | 嵌套 Tulpa 调用的层数（在微控制器上 C 栈会先耗尽） |

**留在主机上的部分。** 程序使用以下内容时，构建会停止并报错指出所在行：

- `nn::`、`cosim::`、`phone::`、现场总线模块（`BLE::`、`CAN::`、Modbus）及其 `sim::` 对应物、`json::load` / `json::save`；
- 面向真实硬件的构建中的 `sim::` 钩子。`sim::gpio_input`、`gpio_level`、`i2c_set`、`i2c_get`、`spi_respond`、`uart_feed`、`advance` 和 `backend` 存在于仿真开发板上。

以下内容在运行时以可捕获的错误失败：`input()`、`read_file()` / `write_file()` / `append_file()` 和 `check()`（契约模糊测试属于 `tulpa test` 和 `tulpa deploy`，它们在构建固件之前运行）。`define_test!` 块会被跳过，`dbg!` 不输出，`tlm::` 调用不做任何事。

与解释器的其他区别：

- 程序要么整体静态编译，要么整体在 VM 上运行。不支持在一个固件镜像中混合两者。
- 时钟以整微秒计数，而解释器的虚拟时钟是浮点数，因此在数百次 1 ms 休眠后打印的时间戳可能相差一毫秒。
- 未捕获的错误会打印 `tulpa: runtime error at line N: …` 并调用 `tulpa_hal_panic`。
- 失控的递归会以 `stack overflow` 或 `value stack overflow` 结束，其深度由开发板内存决定，而不是解释器的 2500 次调用。
- 在仿真开发板上，`I2C::scan()` 返回空列表。

**Tulpa Link。** VM 包含完整的 Tulpa Link 节点（发现、类型化主题、可靠和锁存投递、服务、参数），因此 `import "std/link"` 在固件中可用。UDP 和 UART 上的节点与主机节点一样进行端到端加密：开发板的身份通过 `tulpa build --link-identity <key file>` 写入，HAL 移植层中的 `tulpa_hal_random()` 提供临时密钥。参见[微控制器上的 Tulpa Link](link.md#on-a-microcontroller) 和[固件](link.md#firmware)。

## 把整个语言放进一个可执行文件

⟦CODE 2⟧

包（bundle）就是把 Tulpa 运行时、你的程序以及它导入的每个模块（包括 `std/`）打包进一个文件。它无需安装任何东西，并能运行所有语言特性：字典、闭包、任务、`std/plan`、`std/link`、`nn::`。可执行文件名之后的参数会以 `ARGS` 传给程序。

该走哪条路：

| 目标 | 程序符合原生子集 | 程序使用动态特性 |
|---|---|---|
| 桌面、树莓派、其他 Linux | `tulpa build --exe`（静态原生代码） | `tulpa bundle`，或会回退为包的 `tulpa build --exe` |
| RP2040、ESP32、Cortex-M、RISC-V | `tulpa build --target <board>`（静态原生代码） | 同一条命令：程序运行在[固件版 Tulpa VM](#the-whole-language-on-a-microcontroller) 上 |

`tulpa deploy` 为 `tulpa new` 项目跑完整条路径：证明、在仿真器上检查、用开发板 SDK 构建、烧录。参见[仿真与验证](simulation.md)。

**显示单位。** 解释器会记住每个物理量的显示单位，因此 `1[deg]` 打印为 `1 deg`。原生代码存储 SI 值，因此除非你写 `.to("deg")`，否则会打印 `0.0174533 rad`。无论哪种方式，数值、比较和契约检查都完全相同。

## 固件项目

`tulpa new <dir> --board <board>` 会写出三样东西：

- `app.rav`：一个闪灯状态机，带一个 `always` 包络和一个 `every!` 循环。先用 `tulpa --virtual-time app.rav` 试运行。
- 开发板的构建文件。其构建步骤会调用 `tulpa build --target <board>`。
- 一份运行时副本。

**RP2040**

⟦CODE 3⟧

**ESP32-C3 及其他 ESP 芯片**

⟦CODE 4⟧

**Linux（树莓派及其他开发板）**

⟦CODE 5⟧

程序的 `print` 输出会送到开发板的控制台：Pico 上是 USB/UART stdio，ESP32 上是 IDF 控制台，Linux 上是 stdout。当契约、不变式或 `always` 监视器被违反时，程序会调用 `tulpa_hal_panic(msg)`。该函数会打印消息，然后停住或重置开发板。你可以定义自己的 `tulpa_violation(const char *msg)`，改为执行紧急停止。

## 从 C 调用 Tulpa

每个编译后的函数都以 `tulpa_<name>` 导出，每个方法以 `tulpa_<Struct>_<method>` 导出。`app.h` 声明了它们，以及每个结构体的 C 布局（`tulpa_<Struct>`）。物理量参数以声明的单位传递：一个接收 `v: [km/h]` 的函数，从 C 调用时接收 km/h。

如果程序有顶层代码，它会成为 `void tulpa_entry(void)`，由开发板的 `main.c` 调用。

## 运行时分层

⟦CODE 6⟧

| 移植层 | 文件 | 底层实现 |
|---|---|---|
| sim | `hal/sim.c` | 虚拟时钟、I2C 寄存器文件、SPI 响应队列 |
| linux | `hal/linux.c` | `/dev/gpiochipN`（v2 uAPI，`TULPA_GPIOCHIP`）、`/dev/i2c-N`、`/dev/spidevB.C`、termios、sysfs PWM |
| pico | `hal/pico.c` | Pico SDK `hardware_*` |
| esp_idf | `hal/esp_idf.c` | IDF 5.x `i2c_master`、`spi_master`、LEDC、UART、`esp_timer` |

## 移植到新开发板

`tulpa runtime <dir> --target cortex-m4f` 会写出 `tulpa_hal.h`、`tulpa_rt.c` 和 `hal_template.c`。模板起初是仿真器移植层的副本，实现了每个函数。把每个函数体替换为你开发板的代码即可。大约有 20 个函数：

⟦CODE 7⟧

每个设备结构体都有一个 `void *hw` 槽位，用于存放移植层自己的句柄。函数成功时返回 0。当某个函数返回错误时，运行时会抛出与解释器相同的错误信息。`TULPA_MAX_XFER` 设置最大总线传输量（默认 256 字节）。

## 如何验证

- **仿真器。** `cargo test` 用 `--target sim --exe` 构建 `examples/native`、`examples/drivers` 和 v3.3 测试程序，并把它们的输出与解释器的输出逐字节比较。
- **Cortex-M0。** `tests/firmware/run_qemu_m0.sh prog.rav` 为 Cortex-M0 交叉编译程序，在仿真的 BBC micro:bit（`qemu-system-arm -M microbit`，newlib semihosting）上运行，然后与解释器的输出做差异比较。
- **RISC-V。** `tests/firmware/run_qemu_riscv32.sh` 在 `qemu-system-riscv32 -M virt` 上对 esp32c3 代码做同样的事。
- **开发板构建。** CI 用 Pico SDK 构建 `rp2040` 脚手架，并检查每个固件目标都能生成目标文件。
