# 构建 Tulpa Field 与发布

Tulpa Field 位于 Tulpa 仓库的 [`android/`](https://github.com/LoQiseaking69/Tulpa/tree/main/android) 中。

⟦CODE 0⟧

Gradle 构建会把仓库中的 `examples/`、`docs/` 和 `stdlib/` 复制进 APK，并加上内置的 MuJoCo 模型，因此应用始终与工具链交付的内容保持一致。

## CI 做了什么

`.github/workflows/android.yml` 在每个涉及应用或语言的拉取请求和推送到 `main` 时运行：

1. 为主机以及 `arm64-v8a`、`armeabi-v7a`、`x86_64` 用 NDK 构建 MuJoCo（带缓存）；
2. 运行桥接层的主机测试：`phone::`、物理与联合仿真（倒立摆小车必须保持平衡，Morty 必须能运行），以及每个内置示例；
3. 用 `cargo ndk` 交叉编译 `libtulpa_android.so`，并把 `libmujoco.so` 一起打包；
4. 组装发布版 APK 并验证其签名；
5. 启动 Android 14 模拟器，打开应用，运行一个指南片段、一个示例、REPL 和两个联合仿真示例，并截取屏幕截图；
6. 在并行的 macOS 任务中，把 MuJoCo 和 Rust 桥接层（`ios/native`）构建为面向 iOS 设备和模拟器的静态库，用 XcodeGen 生成 Xcode 项目，在 iPhone 模拟器上运行 XCUITest 冒烟测试（指南、库、编辑器、REPL、传感器、倒立摆小车联合仿真），然后归档 Release 构建，并打包一个临时签名的 `TulpaField-<version>.ipa` 以及 AltStore/SideStore 源；
7. 当 `main` 上的 `android/VERSION` 发生变化时，发布包含 APK 和 IPA 的 `field-v<version>`（1.3.0 及之前的版本仅为 Android 的 `android-v<version>`）。

iOS 步骤是 `ios/ci/` 中的脚本，在任何 Mac 上都以相同方式运行；参见 [ios/README.md](https://github.com/LoQiseaking69/Tulpa/blob/main/ios/README.md)。

## 本地构建

你需要 Android SDK 和 NDK、带 Android 目标的 Rust、`cargo-ndk`、CMake、Ninja 和 Gradle 8.11。

⟦CODE 1⟧

## 签名

发布版本使用 HermiTech 发布密钥签名，密钥来自四个仓库密钥（或变量）：`KEYSTORE_BASE64`、`KEYSTORE_PASSWORD`、`KEY_ALIAS` 和 `KEY_PASSWORD`。缺少 `KEY_ALIAS` 时会从密钥库中读取别名。没有密钥库时，APK 使用调试签名，仅作为工作流产物保留，绝不会发布。
