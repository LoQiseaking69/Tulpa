# 自主：规划、决策与任务

`std/plan` 为 Tulpa 程序提供自主软件栈的各个组成部分。它们都是普通的 Tulpa 代码，都是确定性的（时间来自 `millis()`，因此在 `--virtual-time` 下运行可完全重复），并且每个都可以单独使用。

| 层 | 它回答的问题 | API |
|---|---|---|
| 行为树 | "如何稳健地完成这一步？" | `Sequence`、`Selector`、`Parallel`、`Action`、`Condition`、装饰器 |
| 目标规划（GOAP） | "哪些动作能以最低代价达成这个目标？" | `Planner` |
| 任务分解（HTN） | "在这里，这个大任务如何拆成步骤？" | `Domain` |
| 效用决策 | "此刻哪种模式最好？" | `choose` |
| 编排 | "按优先级追求目标，执行、监控、重新规划。" | `Mission` |

⟦CODE 0⟧

## 行为树

⟦CODE 1⟧

- 动作返回 `plan.SUCCESS`、`plan.FAILURE` 或 `plan.RUNNING`。`true` 和 `nil` 视为成功，`false` 视为失败。
- `Sequence` 和 `Selector` 会记住哪个子节点正在运行。`ReactiveSequence` 和 `ReactiveSelector` 每次节拍都从第一个子节点开始，因此守卫始终有效。
- 当 `need` 个子节点成功时，`Parallel(children, need)` 即成功。
- 装饰器：`Invert`、`Succeed`、`Retry(child, n)`、`Repeat(child, n)`、`Timeout(child, 2[s])`、`Cooldown(child, 500[ms])`。
- `plan.run_tree(tree, bb, period, max_ticks)` 持续驱动节拍，直到树完成。
- `tree.snapshot()` 为工具返回 `{kind, name, status, children}`。

## 目标规划

世界状态是字典。动作有前置条件、效果和代价。前置条件是一个值（必须相等）或一个谓词；效果是一个值，或关于旧值的函数。

⟦CODE 2⟧

- `plan(state, goal)` 返回代价最低的动作名序列；若目标已满足则返回 `[]`，若不存在则返回 `nil`。搜索算法为 A\*，平局按确定性规则打破。
- `solve(state, goal)` 还会返回 `{steps, cost, state, expanded}`。
- `max_nodes`（默认 5000）限制搜索规模。

## 任务分解

⟦CODE 3⟧

方法按添加的顺序依次尝试。`explain()` 还会返回为每个复合任务选择了哪个方法。

## 效用决策

⟦CODE 4⟧

## 任务

`Mission` 拥有带优先级的目标。每次节拍，它挑选最重要的未满足目标，为其制定计划，运行当前步骤的处理程序；当某一步失败、某一步不再适用，或更重要的目标变为活跃时，它会重新规划。

⟦CODE 5⟧

- `tick(world)` 返回 `"idle"`、`"running"`、`"done"` 或 `"stuck"`。
- `run(world, period, max_ticks)` 持续驱动节拍，直到无事可做。
- `m.log` 是计划、步骤、失败和已达成目标的带时间戳记录。`m.status()` 返回当前目标、当前步骤和剩余计划。
- 连续 `max_failures`（默认 3）个步骤失败后，目标会被放弃。

`examples/autonomy` 运行全部五层：一台配送机器人在途中电量下降，于是充电目标抢占了配送任务，之后再为配送重新规划。

## 运行在哪里

`std/plan` 使用字典和闭包，因此它可以在解释器上运行，可以在桌面和 Linux 开发板上以包（`tulpa bundle`）的形式运行，也可以在微控制器上的[固件版 Tulpa VM](embedded.md#the-whole-language-on-a-microcontroller) 上运行：对导入它的程序执行 `tulpa build --target rp2040` 即可生成固件（`std/plan` 增加 64 KB 闪存）。该 VM 以解释器速度运行。如果同一块板还需要千赫级的控制回路，请把规划器放在一块板上，把静态编译的回路放在另一块板上，并用 [Tulpa Link](link.md) 连接它们。
