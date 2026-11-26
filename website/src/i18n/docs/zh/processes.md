# 进程与子进程

`proc::` 启动并控制操作系统进程。`std/proc` 在其之上增加了监管、工作池和消息传递式工作进程。

⟦CODE 0⟧

## 运行至结束

调用有 `proc::run(cmd, args, opts)`、`proc::shell(line, opts)`（通过 `/bin/sh -c` 或 `cmd /C`）和 `proc::pipeline([[cmd, args], ...], opts)`。流水线用真正的操作系统管道连接各个阶段。

结果是一个包含以下键的字典：
- `code` 是退出码。如果进程被信号杀死，则为 `nil`。
- `signal` 是杀死它的信号，仅限 Unix。
- 退出码为 0 且未超时时，`ok` 为 true。
- `timed_out`、`stdout`、`stderr`、`duration`（以秒计）、`pid` 和 `truncated`。
- 流水线结果还包含 `codes`，每个阶段一个退出码。

| 选项 | 含义 |
|---|---|
| `cwd`、`env`（字典）、`clear_env` | 工作目录和环境。`clear_env` 只保留 `PATH`。 |
| `stdin` | 传给子进程的字符串或字节 |
| `timeout` | 秒数或时间量。时间用完时子进程会被杀死。 |
| `check` | 若不是 `ok` 则抛出错误 |
| `capture`（默认 true）、`merge_stderr`、`text`（默认 true）、`max_output`（默认每个流 16 MiB） | 输出处理 |
| `limits: {cpu: [s], memory: bytes, files: n, procs: n}` | 在子进程 `exec` 之前用 `setrlimit` 设置的资源限制（Unix） |

输出由后台线程读入有界缓冲区。写出大量内容的子进程既不会因管道写满而死锁，也不会耗尽内存。

## 活动进程

`proc::start(cmd, args, opts)` 返回一个 `Process`。它接受上述选项，外加 `interactive: true`，用于保持 stdin 打开以便写入。（这个函数不叫 `spawn`，因为 `spawn` 是 Tulpa 中用于任务的关键字。）

| 方法 | |
|---|---|
| `pid() cmd() running() elapsed()` | 标识与生命周期 |
| `poll()` | 退出码；运行中时为 `nil`。被信号杀死时为 `-signal`。 |
| `wait(timeout)` | 结果字典；若 `timeout` 到期时进程仍在运行，则为 `nil` |
| `read()`、`read_stderr()` | 自上次读取以来的新输出，非阻塞 |
| `read_line(timeout)` | 下一行 stdout |
| `write(data)`、`close_stdin()` | 原始 stdin |
| `send(obj)`、`recv(timeout)` | JSON 行消息传递 |
| `terminate()`、`kill()`、`signal(n)` | SIGTERM、SIGKILL、任意信号。在 Windows 上，除 0 之外的任何信号都会终止进程。 |
| `shutdown(grace)` | 关闭 stdin 并短暂等待，然后发送 SIGTERM，`grace` 之后再发送 SIGKILL。返回结果。 |

仍在运行时被丢弃的 `Process` 会被杀死并回收，因此不会留下孤儿进程。`proc::tulpa(script, args, opts)` 在子解释器（同一个二进制文件）中运行 Tulpa 程序，并返回一个 `Process`。

## 自省

`proc::native(package, program)` 为本机查找已安装包中 `program` 的原生构建（参见[按平台的构建](packages.md#per-platform-native-builds)）；`proc::platform()` 包含 `target`，即包使用的 `<os>-<arch>` 名称。

这些函数有 `proc::pid() ppid() cwd() env(name, default) environ() which(name) platform() native(package, program)`。`platform()` 返回 `{target, os, family, arch, can_spawn, signals, limits, cpus}`。

## 进程策略

每次启动进程都会对照每个解释器的策略进行检查：

⟦CODE 1⟧

- **只能收紧。** 允许列表取交集，`deny` 列表只增不减，`enabled` 和 `shell` 只能被关闭，`max_spawns` 只能缩小。之后运行的代码无法放宽策略。
- **`TULPA_PROC=deny`** 在整个运行期间禁止创建进程。**`TULPA_PROC=noshell`** 只禁用 `proc::shell`。
- **嵌入宿主**（Tulpa Field、沙箱）在运行用户代码前调用 `tulpa::proc::restrict(enabled, allow)`。
- **iOS** 不能启动进程，因此在那里 `can_spawn` 为 `false`。

一个被允许的程序启动后能做什么，其限制来自操作系统：资源 `limits`，以及进程所运行的容器或用户。策略决定的是程序*能否*启动，它不是约束程序行为的沙箱。

## `std/proc`

⟦CODE 2⟧

- **`Supervisor` 重启策略：** `always`、`on-failure` 或 `never`。如果某个子进程在 `window` 内重启了 `max_restarts` 次，监管者就会放弃它。重启延迟按 `backoff · 2ⁿ` 增长，上限为 `max_backoff`。设置 `on_event(name, event, detail)` 可观察 `started`、`exited`、`gave_up` 和 `stopped`。
- **`Pool`** 同时最多运行 `size` 个进程，并按顺序返回结果。
- **`Worker`** 是一个长期存在的子进程，通过 JSON 行进行请求/应答，并带有应答 `timeout`。

## 平台支持

| | Linux | macOS | Windows | Android | iOS |
|---|---|---|---|---|---|
| run / start / pipeline | 是 | 是 | 是 | 是（应用沙箱） | 否 |
| 信号、`limits` | 是 | 是 | 否 | 是 | 否 |

## 通过 Tulpa Link 远程执行

节点可以为经过认证的对等方运行程序。`serve_exec` 暴露 `/proc/<node name>/{run,start,poll,kill}`，`sp.Remote` 调用它们：

⟦CODE 3⟧

`serve_exec(node, allow, keys, timeout, max_output, limits, env)`：

| 选项 | 含义 |
|---|---|
| `allow` | 必需。对等方可运行的程序，精确匹配：裸名称通过本节点的 `PATH` 解析，路径必须按将要发送的形式列出。 |
| `keys` | 允许调用的公钥（十六进制）。`nil` 表示允许节点信任策略接受的任何对等方。 |
| `timeout` | 一次运行或一个作业的上限，以秒计。请求可以要求更短，不能更长。 |
| `max_output`、`limits` | 输出上限和资源限制，与 `proc::run` 相同 |
| `env` | 程序的环境。只能在这里设置。 |

它强制执行：

- **认证。** 除非节点设置了 `security: "required"`，否则它拒绝启动，因此每个请求都经由 Noise 到达，并携带调用方经过验证的密钥。
- **授权。** 每个请求都对照 `keys` 和 `allow` 检查，并记录在返回的服务器的 `log` 中（对等方、密钥、程序、时间）。
- **不接受来自对等方的环境。** 对等方可以传 `args`、`cwd` 和 `stdin`，但不能传 `env`：像 `LD_PRELOAD` 这样的变量会让他们运行允许列表所不允许的代码。
- **作业归属。** 由某个密钥启动的作业只能由该密钥轮询或杀死，并且在截止时间到达时会被杀死。

允许 shell 或解释器（`sh`、`python3`）会让获授权的对等方能够运行任何东西，所以请让 `allow` 只包含你本意要开放的程序。进程策略（`proc::restrict`）仍在其上生效。
