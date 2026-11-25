# 把手机当作设备：`phone::`

`phone` 模块把手机变成一台传感器丰富的嵌入式设备。读数以**带单位的物理量**返回，因此你在机器人上依赖的量纲分析在手机上同样有效。

## 传感器

| 调用 | 返回 |
|------|---------|
| `phone::accel()` | `[x, y, z]`，单位 m/s²（包含重力） |
| `phone::gravity()` | 重力向量，m/s² |
| `phone::linear()` | 去除重力的加速度，m/s² |
| `phone::gyro()` | 角速度 `[x, y, z]`，rad/s |
| `phone::mag()` | 磁场，µT |
| `phone::orientation()` | `{yaw, pitch, roll}`，单位 deg |
| `phone::heading()` | 罗盘航向，0–360 deg |
| `phone::tilt()` | 偏离水平的角度，deg |
| `phone::shake()` | 线性加速度的大小，m/s² |
| `phone::light()` | 照度，lux |
| `phone::pressure()` | 气压，hPa |
| `phone::altitude()` | 气压高度，m |
| `phone::proximity()` | 距离，cm |
| `phone::battery()` · `phone::charging()` | 0–1 · 布尔值 |
| `phone::steps()` | 自开机以来的步数（需要活动识别权限） |
| `phone::location()` | `{lat, lon, alt, accuracy, speed, bearing}`（需先启用定位） |
| `phone::sample()` | 一次性返回所有读数，形式为字典 |
| `phone::has("baro")` | 某个传感器是否存在 |

为了省电，只有在程序、REPL 或 Sensors 界面运行时，传感器才会输出数据流。**Sensors** 界面（⋮ 菜单）显示你的手机有哪些传感器，以及每个传感器对应的调用。

⟦CODE 0⟧

## 执行器

| 调用 | 效果 |
|------|--------|
| `phone::vibrate(200[ms])` | 振动；像 `[100[ms], 50[ms], 100[ms]]` 这样的列表表示一个振动模式 |
| `phone::torch(true)` | 开关手电筒 |
| `phone::say("hello")` | 文字转语音 |
| `phone::beep(880[Hz], 150[ms])` | 一个音调 |
| `phone::toast("text")` | 一个简短的弹出提示 |
| `phone::notify("title", "text")` | 一条系统通知 |
| `phone::keep_awake(true)` | 程序运行时保持屏幕常亮 |
| `phone::gauge(name, value, min, max)` | Run 界面上的实时仪表 |

程序结束或被停止时，手电筒会被关闭，屏幕也可以重新休眠。

## 好用的模式

**用 `every!` 采样**，发布到一个**信号**，再让**规则**作出反应：

⟦CODE 1⟧

用 **`always`** 守护物理极限，用 **`machine`** 驱动模式——参见示例库中的 *Tilt guard* 和 *Shake alarm machine* 示例。

在桌面上，`phone::` 调用会报告 "not available outside the Tulpa Field app"，所以如果你与 .RAV IDE 共享代码，请把手机访问放在一个小模块中。
