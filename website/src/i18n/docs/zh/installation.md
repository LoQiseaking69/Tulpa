# 安装

Tulpa 以单个二进制文件 `tulpa` 加上 `std/` 库的形式发布。.RAV IDE 打包了这套工具链，因此在 Windows 上，IDE 安装程序是同时获得两者的最快方式。

## Windows 上的 .RAV IDE（推荐）

从 [.RAV IDE releases](https://github.com/LoQiseaking69/dotRAV_IDE/releases) 下载 `RAVIDE-Setup-<version>-x64.exe`。该安装程序：

- 打包了 IDE、MuJoCo 和 Tulpa 工具链（`tulpa.exe` + `std/`）
- 可将 `tulpa` 加入 `PATH`，并关联 `.rav` / `.tlp` 文件
- 无需管理员权限即可按用户安装，也可为所有用户安装

可编辑的项目（包括 Morty）会被复制到 `Documents\RAV IDE`。

## Tulpa 发布包

发布包由 `release` 工作流在每个 `v*` 标签上构建，并附加到 [Tulpa releases](https://github.com/LoQiseaking69/Tulpa/releases)。

| 平台 | 包 | 安装 |
|---|---|---|
| Linux x86_64 / arm64 / armv7（树莓派 3/4/5） | `tulpa-<version>-<target>.tar.gz` | 解压后运行 `./install.sh` 或 `sudo ./install.sh /usr/local` |
| Debian / Ubuntu / Raspberry Pi OS | `tulpa_<version>_<arch>.deb` | `sudo apt install ./tulpa_<version>_<arch>.deb` |
| macOS（Intel / Apple 芯片） | `tulpa-<version>-<x86_64\|aarch64>-apple-darwin.tar.gz` | 解压并将 `tulpa` 放入 `PATH` |
| Windows | .RAV IDE 安装程序 | 见上文，或从源码构建 |
| VS Code | `tulpa-lang-<version>.vsix` | `code --install-extension tulpa-lang-<version>.vsix` |

> [!NOTE]
> 最新版本是 **v3.7.0**：面向外部开发者的包注册表（作者标识与作者页面、带预览和确认的发布检查、
> `tulpa pkg outdated`、`pin` 和 `resolve`、离线缓存、代理支持，并默认使用托管注册表），
> 以及 .RAV IDE 2.7 的 Packages 视图，建立在 3.6 的机器人生态之上。

## 从源码构建 Tulpa

需要 Rust **1.82** 或更高版本。

⟦CODE 0⟧

使用 `scripts/deploy.sh [PREFIX]` 安装。`scripts/release.sh` 为主机构建 tarball、`.deb` 和 `.vsix`，`scripts/cross_compile.sh` 为树莓派交叉编译。

原生编译（`tulpa build`）还需要 `PATH` 中有 **clang 14+**。

固件构建还需要开发板的 SDK：

- **RP2040：** [Pico SDK](https://github.com/raspberrypi/pico-sdk) 2.x，并设置 `PICO_SDK_PATH`。
- **ESP32 系列：** [ESP-IDF](https://docs.espressif.com/projects/esp-idf/) 5.x。Xtensa 芯片（ESP32、S2、S3）还需要 Espressif 的 clang：`python $IDF_PATH/tools/idf_tools.py install esp-clang`。

## 从源码运行 .RAV IDE（Linux、macOS、Windows）

将两个仓库克隆到相邻目录，Tulpa 放在名为 `tulpa` 的文件夹中。.RAV IDE 会自动查找 `../tulpa/target/release/tulpa`。

⟦CODE 1⟧

### 为 .RAV IDE 指定工具链

.RAV IDE 按以下顺序查找：**Settings ▸ Tulpa Toolchain** 中配置的路径、`TULPA_BIN` 环境变量，然后是 `PATH` 中的 `tulpa` 以及内置/相邻目录中的构建。运行 `python -m tulpa_bridge doctor` 查看它选中了哪一个。

## 验证安装

⟦CODE 2⟧
