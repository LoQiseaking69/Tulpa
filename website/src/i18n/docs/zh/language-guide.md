# Tulpa 语言指南

Tulpa 是一门动态类型、面向表达式的语言。它使用类似 Python 的词汇和花括号分隔的代码块。语句以换行或 `;` 结束。

## 词法基础

| 内容 | 语法 |
|--------------|--------|
| 注释 | `# line`、`// line`、`/* block */` |
| 整数 | `42`、`1_000_000`、`0xFF`、`0b1010` |
| 浮点数 | `3.14`、`1e-3` |
| 字符串 | `"text"` 或 `'text'`，转义 `\n \t \\ \"` |
| f-字符串 | `f"x = {x}, hex = {n:#04x}, two dp = {v:.2f}"` |
| 布尔值/nil | `true`、`false`、`nil` |
| 撇号 | `result'`、`x'`：只在 `ensure` 子句中有意义 |

位于**新一行**开头的 `(` 或 `[` 会开始一条新语句。它永远不会延续上一行的调用或索引。

## 变量

⟦CODE 0⟧

给从未声明过的名称赋值是一个错误。这能捕捉拼写错误。

## 类型

`int`、`float`、`str`、`bool`、`nil`、`list`、`dict`、`range`、`fn`、`task`、`quantity`、`signal`、结构体对象、状态机实例，以及原生对象（`GPIO`、`I2C`、`SPI`、`UART`、`PWM`、`Servo`、`PID`）。用 `type(v)` 获取类型名。

- `int / int` 是欧几里得整数除法（`7 / 2 == 3`、`-7 / 2 == -4`、`-7 / -3 == 3`）。它与 `%` 配套，因此 `a == b * (a / b) + a % b` 始终成立。使用浮点操作数可得到浮点结果（`7.0 / 2 == 3.5`）。
- `%` 是欧几里得余数，因此永远不为负。`**` 是乘方，右结合。
- 整数溢出是一个错误。它永远不会静默回绕。
- `str + anything` 进行拼接。
- 真值：`nil`、`false`、`0`、`0.0`、`""`、`[]` 和 `{}` 为假。其余都为真。

## 运算符（优先级从低到高）

`or ||` · `and &&` · `not` · `== != < <= > >= in not in` · `.. ..=` · `|` · `^` · `&` · `<< >>` ·
`+ -` · `* / %` · 一元 `- ! ~` · `**` · 调用 / 索引 / `.field` / `.method()`

## 集合

⟦CODE 1⟧

**列表方法：** `push append pop insert remove extend clear contains index count first last sort
sorted reverse copy join slice map filter reduce each any all sum min max enumerate hex len`

**字符串方法：** `upper lower strip lstrip rstrip split lines chars replace contains starts_with
ends_with find count join repeat format bytes is_digit is_alpha to_int to_float pad_left pad_right len`

**字典方法：** `get(k, default) set has remove keys values items copy clear update len`。
如果字典在某个键下保存了一个函数，`obj.key(args)` 就会调用它，这给了你一种轻量的对象模式。

## 控制流

⟦CODE 2⟧

`break` 和 `continue` 在所有循环中都有效，包括 `simple_loop!` 和 `every!` 宏。

## 函数

⟦CODE 3⟧

函数会被提升，因此你可以在定义之前调用它们。闭包按引用捕获其定义时的作用域。

## 模式匹配

⟦CODE 4⟧

各分支按顺序尝试。如果没有分支匹配，就是运行时错误。

## Hehner 风格的规约

灵感来自 Eric Hehner 的 *a Practical Theory of Programming*。在该理论中，规约是关于初始状态（`x`）和最终状态（`x'`）的布尔表达式。

⟦CODE 5⟧

- `require`：在参数绑定后检查。它可以引用参数以及作用域中的任何东西。
- `ensure`：在函数体运行后检查。
  - `p` 是参数的初始值，`p'` 是它的最终值。
  - `result'` 是返回值。
- `invariant`：在每次循环判断之前检查，包括最后一次。
- 违反规约是运行时错误，会引用该子句的源码，例如 `postcondition violated in bump(): ensure x' == x + 1 (result' = 41)`。

## 错误

⟦CODE 6⟧

未捕获的运行时错误会打印行号和调用轨迹，然后以退出码 70 退出。

## 宏

| 宏 | 用途 |
|-------|---------|
| `simple_loop!(n, { ... })` / `repeat!` | 将代码块重复 n 次 |
| `every!(ms, { ... })` / `every!(ms, n, { ... })` | 固定频率循环。它不会漂移；若函数体超时，它会跳过错过的节拍，而不是试图追赶。返回节拍数 |
| `time_execution!({ ... })` | 运行代码块，打印耗时，返回代码块的值 |
| `log_message!(msg)` | 打印带时间戳的消息 |
| `println!(fmt, ...)`、`print!`、`format!` | Rust 风格格式化：`{}` `{:?}` `{:.2}` `{:>8}` `{:08.3}` `{:#x}` `{0}` |
| `vec!(a, b, ...)` | 构建列表 |
| `assert!(c)`、`assert_eq!(a, b)` | 断言 |
| `dbg!(v)` | 将值打印到 stderr 并返回它 |
| `unwrap_or_default!(expr, default)` | 若 `expr` 出错或为 `nil`，则为 `default` |
| `define_test!(name, { ... })` | 为 `tulpa test` 注册一个测试 |

你可以定义自己的宏。参数是**传名调用**：函数体每次使用某个参数时，实参表达式或代码块都会在调用方的作用域中重新求值。

⟦CODE 7⟧

## 任务

⟦CODE 8⟧

任务以协作方式、按确定的顺序运行。任务在被等待时、调用 `join_all()` 时或程序结束时运行。周期性工作请使用 `every!`。


## 计量单位

在数字后面紧接方括号写单位，不留空格：`5[m]`、`0.5[m/s]`、`9.81[m/s^2]`、`90[deg]`、`2200[mAh]`。物理量保存其 SI 值和量纲，并记住书写时的单位，用于显示。

⟦CODE 9⟧

**规则：**
- `+`、`-`、`%` 和比较需要量纲匹配。`*` 和 `/` 组合量纲；`**` 接受整数指数。
- 与裸 `0` 比较总是允许的（`speed > 0`）。
- `float(q)` 是一个错误。请用 `.in("unit")` 或 `.si` 表明你的意图。

**内置单位**（可用 `*`、`.`、`/` 和 `^n` 组合）：

| 类别 | 单位 |
|---|---|
| 长度 | `m km cm mm um nm in ft yd mi` |
| 质量 | `kg g mg t lb oz` |
| 时间 | `s ms us ns min h` |
| 电流、电压、电阻、电荷 | `A mA uA V mV kV ohm kohm Mohm C mAh Ah` |
| 基本单位 | `K mol cd` |
| 角度 | `rad deg rev` |
| 频率 | `Hz kHz MHz rpm` |
| 力、能量、功率 | `N kN J kJ Wh W mW kW` |
| 压强 | `Pa kPa bar psi` |
| 速度、加速度 | `kph mph gee` |

`C` 是库仑，不是摄氏度。带偏移的温标不予建模；请使用 `K`。

## 类型注解

注解是可选的，并且**在运行时检查**：

⟦CODE 10⟧

| 注解 | 接受 |
|---|---|
| `any` | 任何东西 |
| `int`、`float`、`str`、`bool`、`list`、`dict`、`range`、`task`、`nil` | 对应类型 |
| `num` | `int` 或 `float` |
| `fn` | 函数或可调用对象 |
| `quantity` | 任何物理量 |
| `signal` | 信号 |
| `[unit]` | 该量纲的物理量 |
| 结构体或状态机名称，或 `GPIO` 之类的设备类型 | 它的实例 |
| 以上任意一项后加 `?` | 该类型或 `nil` |

结构体字段接受相同的注解。

## 关键字参数与管道

⟦CODE 11⟧

## 结构体

⟦CODE 12⟧

- **构造：** 按位置（`Motor(12)`）、按关键字（`Motor(pin: 12)`）或两者混用。
- **不变式：** 在构造之后、每次方法调用之后和每次字段写入之后检查。破坏不变式的字段写入会在抛出错误之前被**回滚**。
- **运算符重载：** `op_add op_sub op_mul op_div op_mod op_eq op_cmp`。`op_cmp` 返回负数、零或正数。`2 * v` 和 `1 + v` 先尝试 `op_rmul`/`op_radd`，再回退到 `op_mul`/`op_add`。
- **反射：** `Type.fields()` 和 `Type.name()`。

## 接口

⟦CODE 13⟧

- 接口列出不带函数体的方法签名。`-> [K]` 这样的单位返回类型是契约的一部分。
- `struct S impl A, B` 在定义 `S` 时检查。缺少方法、参数个数不对或返回单位不匹配都是错误。
- 接口名可用作参数类型。`implements(x, "Probe")` 在运行时检查是否符合。
- 接口像其他名称一样从模块中导出。标准驱动接口在 `std/driver` 中（参见[驱动 SDK](drivers.md)）。

## 状态机

⟦CODE 14⟧

转移如何选择和执行：
- 先按顺序尝试当前状态的转移，再尝试全局转移。第一个守卫通过的转移会触发。
- 状态机定义的事件总是优先于同名的便捷方法。例外是 `send`、`can`、`is`、`in_state` 和 `events`。
- 转移到未知状态是**语法错误**。

## 信号与响应式规则

⟦CODE 15⟧

`when` 是**边沿触发**的：条件从假变为真时运行函数体，可选的 `else` 在条件变回假时运行。规则会在以下时机重新求值：
- 注册时
- 每次信号变化、变量赋值、设备调用和状态机转移之后
- 每个 `every!` 节拍

如果规则相互重复触发达 100 轮，会被报告为错误。

## 安全包络

⟦CODE 16⟧

`always` 监视器与 `when` 规则在相同的时点检查。
- 没有 `else` 时，违反是一个运行时错误，并指明该子句：`safety envelope violated: always ...`。
- 有 `else` 处理程序时，每次违反运行一次处理程序。当条件再次成立时它会重新武装。

监视器在导致违反的操作*之后*运行，因此请把纠正操作（停止、急停、限幅）放在处理程序中。

## 契约驱动的验证

⟦CODE 17⟧

`check` 根据参数注解生成实参：整数、浮点数、布尔值、字符串、列表，或注解单位下的物理量。它只保留满足所有 `require` 的实参组合，然后调用函数。任何 `ensure` 违反、类型错误或崩溃都算失败，失败的输入会被**收缩**为最小反例。生成按函数设种子，因此结果可复现。

`tulpa verify file.rav [--trials=N]` 只加载文件中的定义，对每个带有 `ensure` 或返回注解的函数运行 `check`，若有失败则以退出码 1 退出。

`tulpa prove file.rav` 更进一步：它尽可能对**所有**输入证明 `ensure` 子句、断言、结构体和循环不变式、调用前置条件以及非零除数，其余部分则进行测试。参见[证明安全性](safety.md)。

## 模块

⟦CODE 18⟧

- 路径相对于导入它的文件解析。
- 每个模块只运行一次并被缓存。
- 在导入文件旁边找不到的路径，会在库路径上搜索（`$TULPA_PATH`、已安装的 `lib/tulpa`、源码树的 `stdlib/`）。因此 `import "std/rtl"` 在任何地方都能用。参见[库指南](libraries.md)。
- 以 `_` 开头的名称保持私有。
- 循环导入是一个错误。


## 定时规则

⟦CODE 19⟧

- `when cond for D`：条件连续保持时长 `D` 后，函数体触发一次。如果条件在此之前不再成立，计时器会重置。
- `after trigger within D ensure response [else { handler }]`：在 `trigger` 的每个上升沿武装。只要 `response` 成立即满足。如果先经过了 `D`，处理程序会运行；没有处理程序时，程序以 `deadline missed` 错误停止。
- 时长接受时间物理量（`250[ms]`）或普通秒数。

基于时间的规则会随时间推移重新求值。注册了此类规则时，睡眠会被切片，每 2 ms 重新检查一次规则，每个 `every!` 节拍也会检查。

**虚拟时钟。** `--virtual-time`，或在脚本中调用 `sim::virtual_time(true)`，会用模拟时钟取代挂钟：
- `sleep`、`sleep_ms`、`every!` 和 `sim::advance(dur)` 会立即推进它。
- 注册了定时规则时，它以 1 ms 的步长推进。
- `millis()` 读取它。它从 0 开始，因此运行是可复现的。

这样，定时逻辑在测试中可以确定地快速运行。`sim::gpio_input`、`sim::i2c_set` 和 `sim::uart_feed` 被视为外部事件，因此规则会立即看到它们。

## 执行层级

1. **解释器。** 运行一切。
2. **字节码 VM。** 每个函数在首次调用时被编译为栈式字节码，带有已解析的局部变量槽位，并以 int/float 快速路径执行。它比解释器快 4 到 5 倍，默认开启。
   - 使用闭包、嵌套定义、`match`、`try`、宏或解构的函数留在解释器上。
   - 两个层级共享值、契约、类型和错误轨迹。
   - `tulpa bytecode file.rav` 显示每个函数的字节码，或它留在解释器上的原因。
   - `--no-vm` 或 `TULPA_NO_VM=1` 关闭 VM。
3. **原生代码。** `tulpa build file.rav [--target T] [-o out]` 通过 LLVM 编译，并写出一个包含原型和结构体布局的 C 头文件。`tulpa emit-llvm` 则打印 IR。它需要 clang 14 或更新版本：若设置了 `$TULPA_CLANG` 则用它，否则用 `clang`，再否则用 PATH 上最新的 `clang-N`。ESP32、S2 和 S3 需要 Espressif 的 clang。

   **可原生编译的内容（3.3）：**
   - 数字、布尔值、带单位的物理量、字符串字面量、定长数组
   - 带不变式、方法和接口的结构体
   - `GPIO`/`I2C`/`SPI`/`UART`/`PWM`/`Servo`
   - 状态机、`always` 监视器
   - `every!` 和 `repeat!`
   - 契约、默认参数和关键字参数
   - 对数字、范围、多选、绑定和守卫的 `match`
   - 带 f-字符串和格式说明的 `print`
   - 顶层程序代码

   **输出：**
   - `--target sim|linux --exe` 链接出独立可执行文件。
   - 固件目标（`rp2040`、`esp32*`、`cortex-m*`、`riscv32`）为开发板的 SDK 生成目标文件。
   - `tulpa new <dir> --board B` 搭建一个完整的固件项目。

   **语义与解释器一致：**
   - 整数 `/` 和 `%` 是欧几里得的。
   - 会检查整数溢出、除以零和数组越界。
   - 设备错误使用解释器的消息。
   - `require`、`ensure`、不变式、`assert` 和 `always` 会调用 `tulpa_violation(msg)`。这是一个弱符号：在主机上它打印消息并中止；在开发板上它调用 `tulpa_hal_panic`。覆盖它即可触发急停。

   **单位：**
   - 量纲在构建时检查，因此长度与时间的 `d + t` 会被拒绝。
   - 生成的代码使用 SI 双精度数。在 C 边界上，值以声明的单位传递。
   - 原生 `print` 显示 SI 单位，除非通过 `.to("unit")` 打印该值。

   字典、闭包、`try`、任务、信号和 `when` 规则不在静态编译器的范围内。使用它们的程序仍然可以交付：在微控制器目标上，`tulpa build` 会在固件版 Tulpa VM 上运行它；在桌面和 Linux 目标上，`tulpa bundle`（或回退到它的 `tulpa build --exe`）会生成包含完整语言的独立可执行文件。被跳过的函数会连同原因一起列出。完整的目标列表、运行时分层和 HAL 移植指南见[原生与嵌入式目标](embedded.md)。

## 编辑器支持

`tulpa lsp` 通过 stdio 使用语言服务器协议，并提供：
- 诊断：语法错误、常量物理量之间的单位不匹配，以及从未定义的名称，并附带“你是不是想要”建议
- 悬停：带类型和契约的函数签名、结构体字段和不变式、状态机的状态和事件、单位量纲
- 补全：关键字、内置函数和文档符号；`[...]` 内的单位名；`.` 之后的方法
- 文档符号和跳转到定义

VS Code 和 Neovim 的设置在 `editors/` 中。

## 标准库（全局）

- **输入输出：** `print(...)`、`input(prompt)`、`read_file`、`write_file`、`append_file`
- **转换：** `str int float bool repr type list dict`
  - `int("0x1F")` 解析十六进制，`int("101", 2)` 接受基数。
- **数学：** `abs min max sum round floor ceil sqrt pow exp log log10 sin cos tan asin acos atan atan2 hypot radians degrees clamp lerp`
  - 常量：`PI TAU E HIGH LOW`。
- **序列：** `len range map filter reduce sorted reversed enumerate zip any all keys values items`
- **字节与位：** `hex bin ord chr bytes decode int_from_bytes(list, "big"|"little", signed) int_to_bytes(n, len, order)`、`n.bit(k)`
- **时间：** `sleep(s) sleep_ms(ms) millis() micros() now()`
- **随机：** `random() randint(a, b) choice(xs)`
- **其他：** `format(v, spec)`、`error(msg)`、`exit(code)`、`join_all()`、`ARGS`（脚本的参数）
- **2.0：** `quantity(v, unit)`、`signal(v, capacity)`、`derive(fn)`、`check(fn, trials)`

## 模块

一切都是内置的。`use gpio::GPIO` 是被接受的，这是为了可读性，也为了让为其他 Tulpa 草案编写的脚本仍能运行，但它不是必需的。

- `math::pi`、`math::sqrt`……（`math::` 是全局函数的别名）
- `time::millis`、`time::sleep`
- `kin::velocity(v0, a, t)`、`kin::position(x0, v0, a, t)`、`kin::acceleration(dv, t)`、`kin::time_of_flight(v, deg)`、`kin::range(v, deg)`、`kin::max_height(v, deg)`
- `kin::fk2(l1, l2, θ1, θ2)` 返回 `[x, y]`。`kin::ik2(l1, l2, x, y, elbow_up=false)` 返回 `[θ1, θ2]`。角度以度为单位。
- `GPIO::new`、`I2C::new`、`SPI::new`、`UART::new`、`PID::new`、`sim::*`：参见[设备指南](device_integration.md)

## 命令行

⟦CODE 20⟧

退出码：0 表示成功，1 表示测试失败，2 表示用法错误，65 表示语法错误，70 表示运行时错误。
