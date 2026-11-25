# بناء المثبّت

يجمع مثبّت Windows بيئة التطوير و MuJoCo وأدوات Tulpa (‏`tulpa.exe` + `std/`) وإضافة VS Code في ملف واحد هو `RAVIDE-Setup-<version>-x64.exe`.

## البناء محليًا

على Windows، مع تثبيت Rust و Python و Node.js و [Inno Setup 6](https://jrsoftware.org/isinfo.php)، واستنساخ مستودع Tulpa بجانب .RAV IDE:

⟦CODE 0⟧

يقوم البرنامج النصي بما يلي:

1. يبني Tulpa وإضافة VS Code
2. يجهّز الأدوات (`installer/stage_toolchain.py`)
3. يولّد عناصر العلامة التجارية (`tools/make_brand_assets.py`)
4. يبني حزمة PyInstaller (‏`installer/ravide.spec`) ويجري عليها اختبارًا سريعًا
5. يترجم `installer/windows/ravide.iss` باستخدام Inno Setup

## البناء في التكامل المستمر

يفعل سير العمل `windows-installer` الشيء نفسه عند كل وسم `v*` ويرفق المثبّت بإصدار GitHub. وإن كان مستودع Tulpa خاصًا، فأضف سرًا باسم `TULPA_REPO_TOKEN` بصلاحية قراءة له كي يتمكن سير العمل من جلبه.

## ما يفعله المثبّت

- يُثبَّت لكل مستخدم دون صلاحيات مسؤول، أو لجميع المستخدمين.
- يضيف `tulpa` إلى `PATH` اختياريًا.
- يربط ملفات `.rav` و `.tlp` بـ .RAV IDE اختياريًا.
- ينسخ المشاريع القابلة للتعديل (ومنها Morty) إلى `Documents\RAV IDE`.
