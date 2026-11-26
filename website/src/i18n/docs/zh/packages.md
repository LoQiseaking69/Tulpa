# 包与社区注册表

`tulpa pkg` 管理项目的依赖。`tulpa registry` 运行供第三方开发者发布的社区注册表。一个包只需发布一次，同一个归档就能安装在任何运行 `tulpa` 的地方：桌面、CI、.RAV IDE 项目和 Tulpa Field。

⟦CODE 0⟧

## 清单：`tulpa.json`

⟦CODE 1⟧

| 字段 | 取值 |
|---|---|
| `name` | 小写字母、数字、`-` 和 `_`，以字母开头。用 `import "servo-tools"` 导入，绑定名为 `servo_tools`。 |
| `kind` | `library`、`robotics`、`sim-backend`、`language-extension`、`ide-plugin`、`std-extension`、`runtime-integration` 或 `tool` |
| `capabilities` | 包所使用的特权 API：`proc`、`net`、`fs`、`sim`、`hw`、`native`。注册表会检查它们（参见[安全](#security)）。 |
| `tulpa` | 包支持的 Tulpa 版本。安装时检查。 |
| `platforms` | `desktop`、`android`、`ios`、`firmware` |
| `channel` | `stable`（默认）、`beta` 或 `dev`。这是项目愿意接受的最新一类发布。 |

**版本**遵循 semver 2.0。版本的预发布标签决定其频道：`-alpha`、`-dev` 和 `-nightly` 属于 dev；其他任何预发布标签，例如 `-beta` 或 `-rc`，属于 beta。

**版本要求**可以采用以下形式：`^1.2`（兼容；裸写 `1.2` 含义相同）、`~1.2.3`（仅补丁更新）、`>=1.0, <2.0`、`=1.2.3`、`1.x`、`*`，以及 `a || b`。

## 命令

| 命令 | |
|---|---|
| `init`、`add <name>[@req]`、`remove <name>` | 编辑依赖（`add` 固定为 `^最新版本`） |
| `install [--locked] [--offline] [--deny proc,net]` | 精确安装 `tulpa.lock` 所列内容。没有锁文件时先进行解析。若锁文件已过期，`--locked` 会失败。 |
| `update [name] [--channel beta]` | 重新解析到允许的最新版本。旧锁文件保存为 `tulpa.lock.prev`。 |
| `rollback` | 恢复上一个锁文件，并从缓存重新安装 |
| `list`、`tree` | 已安装的内容 |
| `verify` | 对照安装时记录的哈希检查已安装文件 |
| `audit` | 每个已安装包的安全公告、能力和扫描结果 |
| `search <q> [--kind K]`、`info <name>`、`docs <name> [version]` | 发现。`--json` 为 IDE 提供机器可读输出。 |
| `scan [dir]` | 在本地运行注册表的安全扫描 |
| `publish [--dry-run]` | 签名并上传当前包 |
| `yank <name> <v> [--undo]`、`owner add\|remove <name> <key>` | 维护 |
| `review <name> <1-5> [text]`、`issue <name> <title> <body> [--kind ...]`、`comment <name> <id> <text>`、`profile --display_name=…` | 社区 |
| `key` | 你的发布者密钥。首次使用时创建（`~/.tulpa/publisher.key`，权限 0600，或 `$TULPA_PUBLISHER_KEY`）。 |
| `cache dir\|clean` | 按内容寻址的归档缓存（`~/.tulpa/cache`，或 `$TULPA_CACHE`） |

**注册表选择。** 使用以下各项中第一个已设置的：`--registry`、清单中的 `registry`、`$TULPA_REGISTRY`，最后是位于 `https://tulpa-website.vercel.app/registry` 的公共注册表。注册表 URL 可以是 `https://…`、`http://…`（本地开发）或 `file:///path`。

## 安装如何进行

1. **解析。** 回溯搜索为每个包选出满足所有要求的最新版本。在这一阶段被排除的版本包括：频道比项目更新的、需要不同 Tulpa 版本的，以及已撤回的版本。只要仍然满足要求，`tulpa.lock` 中已有的版本就会被保留，因此添加一个依赖不会升级其他依赖。冲突会连同所有相关要求一起报告（`left 1.0.0 needs motor ^1.0`、`right 1.0.0 needs motor ^2.0`）。
2. **锁定。** `tulpa.lock` 记录每个包的确切版本、注册表、SHA-256、发布者密钥、发布签名和能力。请提交它：在另一台机器上运行 `tulpa pkg install --locked` 会逐字节复现同一棵依赖树。
3. **获取与验证。**
   - 归档按其 SHA-256 存入缓存。
   - 哈希与锁文件不一致的归档会被拒绝。
   - 发布者签名验证不通过的归档也会被拒绝。
   - 解包后名称或版本不同，或包含不安全路径（绝对路径、`..`、符号链接）的归档同样会被拒绝。
4. **安装。**
   - 包被解压到 `tulpa_modules/<name>/`，先写入临时目录，再重命名到位。
   - 每次安装都会记录每个文件的哈希，`tulpa pkg verify` 检查的就是这些哈希。
   - 已不在锁文件中的包会被移除。
5. **导入。** `import "name"` 在标准库之后，搜索最近的含有 `tulpa.json` 的目录中的 `tulpa_modules/`。

已撤回的版本仍可从现有锁文件安装（这样构建不会中断），但新的解析会跳过它们。

## 安全

- **发布者身份。**
  - 每个发布都用 Ed25519 对 `tulpa-pkg/1 <name> <version> <sha256>` 签名。
  - 第一个发布某个名称的密钥拥有该名称。所有者可以添加或移除共同所有者。
  - 注册表只接受来自所有者的版本，且版本不可修改。
  - 注册表管理员可以把发布者标记为已验证（`verify-publisher`）。
- **签名请求。**
  - 每次写操作（发布、撤回、所有者、评价、问题、资料、安全公告）都是由发送者密钥签名的 JSON 对象。没有账号，也没有密码。
  - 超过 5 分钟的请求、重放的请求和被篡改的请求都会被拒绝。
- **安全扫描。** 注册表在每次发布时运行它，`tulpa pkg scan` 在本地运行它。
  - 源码中使用的每个特权 API 都必须在 `capabilities` 中声明。未声明的使用是错误，上传会被拒绝。
  - 以下内容作为警告报告：shell 命令、生成的代码、大段编码数据，以及原生二进制文件（它们还需要 `native` 能力）。
- **能力同意。** 安装时会列出每个包的能力，`--deny proc,net` 会拒绝需要这些能力的包。
- **安全公告。**
  - 注册表管理员发布安全公告（`tulpa pkg advisory <name> <affected> <severity> <summary> [--malicious]`）。`install` 和 `audit` 会检查它们。
  - 被标记为恶意的包根本不会被安装。
  - 任何人都可以用 `tulpa pkg issue <name> ... --kind security` 或 `--kind malicious` 举报一个包。
- **传输。** `https://` 注册表使用 TLS 1.3（rustls）。即使通过明文 HTTP 或被入侵的镜像，完整性也由锁文件哈希和发布者签名保证。

扫描读取的是源码文本，而在 Tulpa 中每个特权操作都是一个具名模块，因此扫描能看到所有特权操作。它是一道关卡和一份披露，而不是沙箱。请在你自己的进程策略（`TULPA_PROC=deny`）和网络策略下运行你不信任的代码。

## 运行注册表

⟦CODE 2⟧

在静态布局之上，服务器还响应以下请求：

| 请求 | 返回或作用 |
|---|---|
| `GET /api/search?q=&kind=&category=&tag=` | 搜索结果 |
| `GET /api/package/<name>` | 元数据、版本、所有者资料、评分、评价、问题、安全公告 |
| `GET /api/docs/<name>/<version>` | README、更新日志、贡献指南、示例，以及根据顶层 `fn`、`struct` 和 `const` 声明上方的 `#` 注释生成的 API 参考 |
| `POST /api/publish`、`/api/yank`、`/api/owners`、`/api/review`、`/api/issue`、`/api/comment`、`/api/profile`、`/api/advisory`、`/api/verify-publisher` | [安全](#security)一节中描述的签名写操作 |

没有 TLS 时，它拒绝监听回环地址以外的地址。

**静态托管。** 注册表目录也可以作为静态站点工作，公共注册表就是这样运行的：仓库的 `registry/` 文件夹随网站一起发布。静态注册表提供安装、搜索（`search.json`）和安全公告。向其发布意味着运行 `tulpa pkg publish --registry file://…` 并提交结果。

## 在整个生态中分发

- **处处相同的归档。** `.tpkg` 归档包含 Tulpa 源码和元数据，并且是规范化的：相同的源码总是得到相同的字节和哈希。因此同一个归档可以安装在每种桌面操作系统、CI、.RAV IDE 项目和 Tulpa Field 中。
- **IDE 集成。** IDE 调用 `tulpa pkg search|info|install|list --json`。
- **固件。** 在 `platforms` 中声明 `firmware` 的包，会像其他任何导入一样被 `tulpa bundle` / `tulpa deploy` 打包进固件。
- **原生代码。** 需要原生代码的包声明 `native`，发布时会被标记。参见下文的按平台构建。

### 按平台的原生构建

包在 `native/<os>-<arch>/` 中携带原生构建，每个目标一个文件夹（os 为 `linux`、`macos`、`windows`、`android`、`ios`；arch 为 `x86_64`、`aarch64`、`armv7`、`x86`、`riscv64`）：

⟦CODE 3⟧

- **一次签名发布。** 所有目标都放在同一个归档中发布，因此发布者签名和锁文件哈希覆盖每一个构建。索引会列出该发布的 `targets`。
- **安装只保留一个。** `tulpa pkg install` 只解压 `native/<本机>/`（并标记为可执行）。`--platform <os>-<arch>` 或 `TULPA_PKG_PLATFORM` 可为另一台机器安装，例如树莓派或 Android 设备。若包有原生构建却没有该平台的构建，会被拒绝，错误信息会列出它拥有的目标。
- **查找构建。** `proc::native(package, program)` 返回本机已安装构建的路径（在 Windows 上会加上 `.exe`）。`proc::platform().target` 是本机的 `<os>-<arch>`。
- **检查。** 原生构建需要 `native` 能力，`--deny native` 会在安装时拒绝它。文件夹名称必须是有效的目标。
- **构建它们。** 在各自的运行器上构建每个目标（覆盖 Linux、macOS 和 Windows 的 CI 矩阵，或交叉编译器），把输出收集到 `native/<target>/`，然后执行一次 `tulpa pkg publish`。
