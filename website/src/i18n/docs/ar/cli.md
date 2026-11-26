# مرجع واجهة سطر الأوامر

يمر كل شيء في Tulpa عبر ملف تنفيذي واحد هو `tulpa`. ومن دون وسائط يبدأ REPL.

## الأوامر

| الأمر | ما يفعله |
|---|---|
| `tulpa <file> [args...]` | يشغّل برنامجًا. والوسائط الإضافية متاحة عبر `ARGS`. و `tulpa run <file>` مثله. |
| `tulpa repl` | محث تفاعلي (وهو أيضًا الافتراضي دون ملف). الأوامر: `:log` و `:reset` و `:quit`. |
| `tulpa test <file>...` | يشغّل كتل `define_test!`. |
| `tulpa check <file>...` | يحلل فقط ويبلّغ عن أخطاء الصياغة. |
| `tulpa ast <file>` | يطبع شجرة الصياغة المحللة. |
| `tulpa verify [--trials=N] <file>...` | يختبر عشوائيًا كل دالة ذات عقد مقابل `require` / `ensure` الخاصة بها. |
| `tulpa prove [--strict] [--json] [--trials=N] <file>...` | يُثبت ثابتيًا لكل المدخلات بنود `ensure` والتوكيدات وثوابت البنى والحلقات والشروط المسبقة للاستدعاء والقواسم غير الصفرية؛ ويختبر ما يبقى مفتوحًا ويطبع الأمثلة المضادة. رمز الخروج 1 إن دُحض أي شيء (مع `--strict`: أو لم يُثبت). راجع [إثبات السلامة](safety.html). |
| `tulpa graph <file>...` | يطبع شيفرة Mermaid ‏`stateDiagram-v2` لكل `machine`. |
| `tulpa bytecode <file>` | يعرض الشيفرة الوسيطة المولدة لكل دالة مؤهلة. |
| `tulpa emit-llvm <file> [--target T] [-o out.ll]` | يطبع تمثيل LLVM الوسيط لبرنامج. |
| `tulpa build <file> [--target T] [-o out] [--exe] [--shared] [--sim] [--dynamic] [--link-identity KEY] [-O0..3]` | يترجم ترجمة أصلية. يكتب ملف كائن مع ترويسة C، أو ملفًا تنفيذيًا مستقلًا (`--exe`، للهدفين `sim` و `linux`؛ ويعود إلى حزمة إن لم يكن البرنامج أصليًا بالكامل)، أو مكتبة مشتركة. ولهدف متحكم دقيق، يُبنى البرنامج الخارج عن المجموعة الثابتة على آلة Tulpa الافتراضية للبرامج الثابتة؛ ويفرض `--dynamic` الآلة الافتراضية على أي هدف. ويضمّن `--link-identity` هوية Tulpa Link في الصورة لعقد Link المشفّرة. يحتاج إلى clang 14+. راجع [الأهداف الأصلية والمدمجة](embedded.html). |
| `tulpa targets` | يسرد الأهداف الأصلية: `sim` و `linux` و `rp2040` و `esp32` و `esp32s2` و `esp32s3` و `esp32c3` و `esp32c6` و `cortex-m0` و `cortex-m4f` و `riscv32`. |
| `tulpa new <dir> --board B` | ينشئ مشروع برنامج ثابت للوحة (Pico SDK أو ESP-IDF أو Makefile لـ Linux). |
| `tulpa runtime <dir> [--target T]` | يكتب بيئة تشغيل C ومنفذ HAL، لاستخدامهما في نظام البناء الخاص بك. |
| `tulpa bundle <file> [-o out] [--hw] [--runtime BIN]` | يصنع ملفًا تنفيذيًا مستقلًا يحمل بيئة التشغيل والبرنامج ومستورداته: اللغة كاملة، دون تثبيت. ويقبل `--runtime` ملف Tulpa تنفيذيًا مبنيًا لجهاز آخر. |
| `tulpa deploy [dir] [--port P] [--host user@host] [--dry-run] [--no-flash] [--force]` | لمشروع أنشأه `tulpa new`: الإثبات، والفحص على المحاكي، والبناء بحزمة تطوير اللوحة، والبرمجة. راجع [المحاكاة والتحقق](simulation.html). |
| `tulpa link graph [--domain N]` / `tulpa link echo <topic>` | يسرد عقد شبكة Tulpa Link العاملة ومواضيعها وخدماتها، أو يطبع رسائل موضوع. راجع [Tulpa Link](link.html). |
| `tulpa link bridge <serial-port> [--baud N] [--domain N]` | يضم إلى نطاق UDP متحكمًا دقيقًا تستخدم عقدته وسيلة النقل `"uart"` (‏Linux). |
| `tulpa link id \| trust <key> \| revoke <key> \| rotate` | يدير هوية Tulpa Link لهذا الجهاز والمفاتيح التي يثق بها. راجع [Tulpa Link](link.html). |
| `tulpa pkg init \| add \| remove \| install \| update \| publish \| search \| info \| verify \| audit ...` | الحزم: حل الإصدارات الدلالية، و `tulpa.lock`، والإصدارات الموقّعة، والبنيات الأصلية لكل منصة (`install --platform os-arch`). راجع [الحزم](packages.html). |
| `tulpa registry serve [--root DIR] [--port N] [--tls-cert C --tls-key K]` | يشغّل سجل حزم (HTTP أو TLS 1.3). |
| `tulpa lsp` | خادم لغة عبر stdio للمحررات. |

## الخيارات

| الخيار | الأثر |
|---|---|
| `--sim` | يستخدم محاكي الأجهزة في الذاكرة (الافتراضي). |
| `--hw` | يستخدم عتاد Linux حقيقيًا: GPIO عبر gpiochip / sysfs، و `/dev/i2c-*` و `/dev/spidev*` ومنافذ TTY و SocketCAN و `hci0`. مكافئ لـ `TULPA_BACKEND=linux`. |
| `--trace` | يسجّل كل استدعاء جهاز ونتيجته في stderr. |
| `--record F` | يسجّل كل حركة الأجهزة مع الطوابع الزمنية في ملف الشريط `F`. |
| `--replay F` | يجيب عن استدعاءات الأجهزة من الشريط `F` ويفشل عند أول اختلاف. |
| `--virtual-time` | ساعة محاكاة: تتقدم `sleep` ونبضات `every!` فورًا. استخدمه لاختبار قواعد التوقيت. |
| `--no-vm` | يشغّل كل شيء على المفسّر الذي يجتاز الشجرة (دون مستوى الشيفرة الوسيطة). مكافئ لـ `TULPA_NO_VM=1`. |
| `-V`, `--version` | يطبع الإصدار. |
| `-h`, `--help` | يعرض طريقة الاستخدام. |

## رموز الخروج

| الرمز | المعنى |
|---|---|
| `0` | سليم |
| `1` | فشلت الاختبارات |
| `2` | خطأ في الاستخدام |
| `65` | خطأ في الصياغة |
| `70` | خطأ وقت التشغيل |

## متغيرات البيئة

| المتغير | يستخدمه | الغرض |
|---|---|---|
| `TULPA_BACKEND` | `tulpa` | يختار `linux` الواجهة الخلفية للعتاد، مثل `--hw`. |
| `TULPA_NO_VM` | `tulpa` | يعطّل `1` الآلة الافتراضية للشيفرة الوسيطة. |
| `TULPA_PATH` | `tulpa` و .RAV IDE | مسار بحث إضافي عن المكتبات لـ `import`. |
| `TULPA_TELEMETRY` | `tlm::` | يجعل `1` استدعاءات `tlm::*` تُطلق أسطر `@@tlm {json}`. تضبطه .RAV IDE. |
| `TULPA_COSIM` | `cosim::connect()` | عنوان خادم المحاكاة المشتركة. تضبطه .RAV IDE. |
| `TULPA_BIN` | .RAV IDE | مسار الملف التنفيذي `tulpa` المراد استخدامه. |
| `TULPA_LINK_IDENTITY` | `tulpa build` | ملف مفتاح Tulpa Link لتضمينه في البرنامج الثابت، مثل `--link-identity` (للبنيات المدارة بـ CMake). |
| `TULPA_PKG_PLATFORM` | `tulpa pkg install` | ‏`<os>-<arch>` الذي تُثبَّت له البنيات الأصلية للحزم، مثل `--platform`. |
| `TULPA_CLANG` | `tulpa build` | ملف clang التنفيذي المراد استخدامه. تحتاج بنيات ESP32 و S2 و S3 إلى clang من Espressif، ويُعثر عليه تلقائيًا في `~/.espressif`. |
| `TULPA_LINK` | `std/link` | وسيلة النقل الافتراضية للعقد: `sim` أو `udp`. |
| `TULPA_GPIOCHIP` | الهدف الأصلي `linux` | جهاز gpiochip المراد استخدامه (الافتراضي `/dev/gpiochip0`). |

## وصفات

⟦CODE 0⟧
