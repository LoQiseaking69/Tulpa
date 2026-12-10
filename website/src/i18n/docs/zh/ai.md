# Tulpa AI

Tulpa AI 是面向 Tulpa 开发者的智能体平台：一个能编写、修复和解释 Tulpa 代码的 AI 助手，并在回答前用真实的 `tulpa` 工具链验证它写的代码。它目前处于**公开预览**阶段：所有人都可以在[网页聊天](https://tulpa-api-production.up.railway.app)中免费使用聊天，Pro 增加智能体、工具和 MCP 服务器。Android 和 iOS 应用为预发布版本。

> [!NOTE]
> Tulpa AI 是独立于 [Tulpa Field](android.md) 的应用。Tulpa Field 是在手机上运行 Tulpa 的离线 IDE；Tulpa AI 是帮你编写 Tulpa 的助手。

## 它能做什么

| 任务 | 会发生什么 |
|---|---|
| **编写** | 用地道的 Tulpa 生成程序、驱动、状态机和任务。 |
| **修复** | 接收你的代码和编译器诊断，返回能通过 `tulpa check` 的版本。 |
| **解释** | 讲解代码和语言特性：单位、契约、状态机、信号、安全包络。 |
| **文档** | 为现有代码编写文档注释和使用说明。 |
| **智能体模式** | 规划一次修改，在沙箱中运行 `tulpa check`、`run`、`test` 和 `prove`，根据诊断进行修复，并呈现差异供你批准。 |

应用内置一个由本文档、示例和 `std/` 库构建的知识包，因此助手可以引用正确的 API。它也了解 .RAV IDE、Tulpa Field 和 TulpaTutor。

## 模型如何构建

Tulpa AI 模型专门针对由 Tulpa 工具链本身生成的聊天和智能体示例进行训练。每个训练样本都基于真实的 `tulpa check` 和 `tulpa run` 输出：能编译并产生所述结果的程序、真实的编译器错误及其修复、解释、文档，以及多步工具使用轨迹。

训练遵循固定顺序：

1. 在起始模型上进行考试。
2. 在 Tulpa 数据上微调。
3. 在新模型上进行同样的考试。
4. 只有当新模型的总分超过当前正在服务的模型时，才将其上线。

因此，新版本不会让助手在 Tulpa 上比前一版更差。

## 考试

每个模型都由真实的 `tulpa` 编译器评分，而不是由另一个模型评分：

| 部分 | 衡量 |
|---|---|
| 知识 | 关于语言及其库、经编译器验证的问题 |
| 代码生成 | 可执行任务的 pass@1：程序必须运行并打印正确输出 |
| 留出程序 | 从未出现在训练数据中的真实 Tulpa 程序 |
| 智能体 | 在智能体循环中针对 `tulpa` 3.5.0 的端到端任务 |

最新结果见 [Tulpa AI 页面](../ai.html#model)。

## 应用

- **Android**：原生应用，提供流式聊天、智能体、项目、编辑器和工具。
- **iOS**：SwiftUI 应用，界面相同（iOS 17+），预览期间通过 AltStore 或 SideStore 安装。

模型运行在 HermiTech 的服务器上；权重不对外分发。Pro 为按月订阅，可在网页聊天中通过 Stripe Checkout 开通。如需商业许可，请联系 [HermiTech Holdings LLC](https://hermi-tech-web.vercel.app/pages/contact/)。
