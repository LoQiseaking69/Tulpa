# 构建安装程序

Windows 安装程序把 IDE、MuJoCo、Tulpa 工具链（`tulpa.exe` + `std/`）和 VS Code 扩展打包成一个 `RAVIDE-Setup-<version>-x64.exe`。

## 本地构建

在 Windows 上，安装好 Rust、Python、Node.js 和 [Inno Setup 6](https://jrsoftware.org/isinfo.php)，并把 Tulpa 仓库克隆到 .RAV IDE 旁边：

⟦CODE 0⟧

该脚本会：

1. 构建 Tulpa 和 VS Code 扩展
2. 准备工具链（`installer/stage_toolchain.py`）
3. 渲染品牌素材（`tools/make_brand_assets.py`）
4. 构建 PyInstaller 包（`installer/ravide.spec`）并做冒烟测试
5. 用 Inno Setup 编译 `installer/windows/ravide.iss`

## 在 CI 中构建

`windows-installer` 工作流在每个 `v*` 标签上执行同样的步骤，并把安装程序附加到 GitHub 发布版本。如果 Tulpa 仓库是私有的，请添加一个对它有读权限的 `TULPA_REPO_TOKEN` 密钥，以便工作流检出它。

## 安装程序做了什么

- 无需管理员权限即可按用户安装，也可为所有用户安装。
- 可选择将 `tulpa` 加入 `PATH`。
- 可选择将 `.rav` 和 `.tlp` 文件与 .RAV IDE 关联。
- 将可编辑项目（包括 Morty）复制到 `Documents\RAV IDE`。
