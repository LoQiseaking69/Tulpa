# إعداد المحرر لـ `tulpa lsp`

ابنِ `tulpa` أو ثبّته بحيث يكون في `PATH`، ثم وجّه عميل LSP في محررك إلى `tulpa lsp` للملفات المنتهية بـ `.rav` أو `.tlp`.

## Neovim (‏LSP مدمج، 0.10+)

⟦CODE 0⟧

## VS Code

ثبّت إضافة Tulpa. توفّر تلوين الصياغة وخادم اللغة وأوامر Run/Test/Verify/Build.

⟦CODE 1⟧

إن لم يكن `tulpa` في `PATH`، فاضبط `"tulpa.serverPath"`.

## Helix (‏`languages.toml`)

⟦CODE 2⟧
