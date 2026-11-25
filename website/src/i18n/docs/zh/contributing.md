# 编写文档

本站位于 Tulpa 仓库的 [`website/`](https://github.com/LoQiseaking69/Tulpa/tree/main/website) 文件夹中，由 Markdown 生成。添加一个页面只需两步，除 Node.js 外不需要其他构建工具。

## 添加页面

1. 创建 `website/src/docs/my-page.md`。第一个 `# Heading` 会成为页面标题。
2. 在 `website/src/docs/_nav.json` 中合适的分区下注册它：

⟦CODE 0⟧

3. 本地预览：

⟦CODE 1⟧

推送到 `main` 后，GitHub Actions 会重新构建并部署站点。

## Markdown 功能

| 功能 | 用法 |
|---|---|
| Tulpa 高亮 | 用 ` ```tulpa `（也可用 `rav`）围起代码。`bash`、`json`、`python`、`rust`、`toml`、`yaml`、`xml`、`lua` 和 `powershell` 也会高亮。 |
| 程序输出 | 用 ` ```text ` 围起。 |
| 提示框 | 以 `> [!NOTE]`、`> [!TIP]`、`> [!WARNING]` 或 `> [!IMPORTANT]` 开头的引用块。 |
| 页面间链接 | 链接到 Markdown 文件：`[CLI](cli.md)` 或 `[units](language-guide.md#units-of-measure)`。构建时会改写为 `.html`。 |
| 图片 | 放在 `src/assets/img/` 中，并链接 `../assets/img/...`。 |
| 目录 | 根据 `##` 和 `###` 标题自动生成。 |

> [!TIP]
> 每个页面都有一个 **Edit this page** 链接，可在 GitHub 上打开源文件。

## 从仓库读取的页面

语言指南、库、设备集成和编辑器设置页面直接由 `docs/language_guide.md`、`docs/libraries.md`、`docs/device_integration.md` 和 `editors/README.md` 渲染，示例库则来自 `examples/`。每个文件只有一份：直接编辑它，下一次构建时站点就会采用。这类页面在 `_nav.json` 中用 `"repo"` 而不是 `"file"` 注册：

⟦CODE 2⟧

## 落地页代码片段

落地页上的代码来自 `website/src/snippets/`，每个片段的真实输出保存在一个 `.out.txt` 文件中。修改语言后，请重新构建并刷新它们：

⟦CODE 3⟧

## 风格

- 先说读者能做什么，再讲细节。
- 保持代码示例可运行，并在 `text` 块中展示真实输出。
- 在示例中使用单位（写 `0.5[m/s]`，而不是 `0.5`）。这正是这门语言的意义所在。

## 翻译

翻译后的页面文字位于 `website/src/i18n/<lang>.json`，翻译后的文档位于 `website/src/i18n/docs/<lang>/<slug>.md`。在译文中，每个代码块都写成 `⟦CODE n⟧` 标记，构建时会从英文源文件复制回来；标题必须与英文保持相同的顺序和数量。用 `python3 scripts/i18n.py` 和 `python3 scripts/docs_i18n.py check` 检查覆盖率。
