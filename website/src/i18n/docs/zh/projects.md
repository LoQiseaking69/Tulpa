# 项目与运行配置

.RAV IDE 项目就是一个文件夹。如果其中包含 `ravide.json`，.RAV IDE 会从中读取项目名称、仿真模型、入口文件和运行配置。没有它，文件夹照样可以打开，你也能运行当前文件。品牌更名前创建的项目保留它们的 `hermisim.json`；.RAV IDE 和 Tulpa Field 两个名字都认。

## `ravide.json`

这是 Morty 项目附带的文件（有删节）：

⟦CODE 0⟧

### 项目字段

| 字段 | 必需 | 含义 |
|---|---|---|
| `name` | 否 | 资源管理器和窗口标题中显示的名称。默认为文件夹名。 |
| `description` | 否 | 自由文本。 |
| `model` | 否 | MuJoCo XML 模型，相对于项目文件夹。项目打开时加载，供 `cosim` 配置使用。 |
| `entry` | 否 | 项目打开时在编辑器中打开的文件。 |
| `run_configurations` | 否 | 运行配置列表（见下文）。 |

### 运行配置字段

| 字段 | 默认值 | 含义 |
|---|---|---|
| `name` | — | 在运行目标框和 **Run ▸ Configurations** 菜单中的标签。 |
| `kind` | `run` | 下列类型之一。 |
| `file` | — | Tulpa 文件，相对于项目文件夹。 |
| `args` | `[]` | 额外的程序参数，可通过 `ARGS` 获取。 |
| `realtime` | `1.0` | 用于 `cosim`：`0` 表示尽可能快地运行，`1` 为实时，`2` 为 2 倍速，依此类推。会设置速度滑块。 |
| `target` | `rp2040` | 用于 `firmware`：原生目标（`tulpa targets` 会列出），例如 `esp32c3`。.RAV IDE 2.1+。 |

工作目录是项目文件夹。

### 类型

| 类型 | 运行 |
|---|---|
| `run` | `tulpa <file> [args]` |
| `test` | `tulpa test <file>` |
| `verify` | `tulpa verify <file>` |
| `check` | `tulpa check <file>` |
| `bytecode` | `tulpa bytecode <file>` |
| `build` | `tulpa build <file> -o <file>.o` |
| `native` | `tulpa build <file> --target sim --exe -o <file>-native`，然后用 `[args]` 运行它（Tulpa 3.3+） |
| `prove` | `tulpa prove [args] <file>` |
| `bundle` | `tulpa bundle <file> -o <file>-app` |
| `deploy` | `tulpa deploy <folder of file> [args]`，例如 `"args": ["--dry-run"]` |
| `firmware` | `tulpa build <file> --target <target> -o <file>-<target>.o`，其中 `target` 是配置中的一个字段（默认 `rp2040`） |
| `vm` | `tulpa build <file> --target sim --exe --dynamic -o <file>-vm`，然后运行它：程序运行在固件版 Tulpa VM 上。.RAV IDE 2.3+ |
| `cosim` | 加载 `model`，启动联合仿真服务器，设置 `TULPA_COSIM`，然后运行 `tulpa <file> [args]`。 |

> [!TIP]
> 保留一个 `realtime: 0` 的 `cosim` 配置用于训练或批量实验，再保留一个 `1.0` 的用于观察机器人。两者可以指向同一个文件，只是 `args` 不同。

## 建议的目录结构

⟦CODE 1⟧

`import` 首先相对于导入它的文件解析，然后通过库搜索路径解析，搜索路径包括工具链的 `std/` 以及 `TULPA_PATH` 中的任何内容。
