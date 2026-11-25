# المشاريع وإعدادات التشغيل

مشروع .RAV IDE مجلد. إن احتوى على `ravide.json`، تقرأ منه .RAV IDE اسم المشروع ونموذج المحاكاة وملف الدخول وإعدادات التشغيل. ومن دونه يُفتح المجلد أيضًا ويمكنك تشغيل الملف الحالي. وتحتفظ المشاريع المنشأة قبل تغيير الاسم بملف `hermisim.json`؛ وتقرأ .RAV IDE و Tulpa Field أيًا من الاسمين.

## `ravide.json`

هذا هو الملف المرفق بمشروع Morty (مختصرًا):

⟦CODE 0⟧

### حقول المشروع

| الحقل | مطلوب | المعنى |
|---|---|---|
| `name` | لا | الاسم المعروض في المستكشف وعنوان النافذة. الافتراضي اسم المجلد. |
| `description` | لا | نص حر. |
| `model` | لا | نموذج MuJoCo بصيغة XML، نسبةً إلى مجلد المشروع. يُحمَّل عند فتح المشروع وتستخدمه إعدادات `cosim`. |
| `entry` | لا | الملف الذي يُفتح في المحرر عند فتح المشروع. |
| `run_configurations` | لا | قائمة إعدادات التشغيل (أدناه). |

### حقول إعداد التشغيل

| الحقل | الافتراضي | المعنى |
|---|---|---|
| `name` | — | التسمية في مربع هدف التشغيل وقائمة **Run ▸ Configurations**. |
| `kind` | `run` | أحد الأنواع أدناه. |
| `file` | — | ملف Tulpa، نسبةً إلى مجلد المشروع. |
| `args` | `[]` | وسائط إضافية للبرنامج، متاحة عبر `ARGS`. |
| `realtime` | `1.0` | لـ `cosim`:‏ `0` بأقصى سرعة ممكنة، و `1` بالزمن الحقيقي، و `2` بضعفه، وهكذا. يضبط منزلق السرعة. |
| `target` | `rp2040` | لـ `firmware`: الهدف الأصلي (يسردها `tulpa targets`)، مثل `esp32c3`.‏ .RAV IDE 2.1+. |

مجلد العمل هو مجلد المشروع.

### الأنواع

| النوع | يشغّل |
|---|---|
| `run` | `tulpa <file> [args]` |
| `test` | `tulpa test <file>` |
| `verify` | `tulpa verify <file>` |
| `check` | `tulpa check <file>` |
| `bytecode` | `tulpa bytecode <file>` |
| `build` | `tulpa build <file> -o <file>.o` |
| `native` | `tulpa build <file> --target sim --exe -o <file>-native`، ثم يشغّله مع `[args]` (‏Tulpa 3.3+) |
| `prove` | `tulpa prove [args] <file>` |
| `bundle` | `tulpa bundle <file> -o <file>-app` |
| `deploy` | `tulpa deploy <folder of file> [args]`، مثل `"args": ["--dry-run"]` |
| `firmware` | `tulpa build <file> --target <target> -o <file>-<target>.o`، حيث `target` حقل في الإعداد (الافتراضي `rp2040`) |
| `vm` | `tulpa build <file> --target sim --exe --dynamic -o <file>-vm`، ثم يشغّله: البرنامج على آلة Tulpa الافتراضية للبرامج الثابتة.‏ .RAV IDE 2.3+ |
| `cosim` | يحمّل `model`، ويبدأ خادم محاكاة مشتركة، ويضبط `TULPA_COSIM`، ثم يشغّل `tulpa <file> [args]`. |

> [!TIP]
> احتفظ بإعداد `cosim` مع `realtime: 0` للتدريب أو التجارب الدفعية، وآخر بقيمة `1.0` لمشاهدة الروبوت. ويمكن أن يشير الاثنان إلى الملف نفسه مع `args` مختلفة.

## البنية المقترحة

⟦CODE 1⟧

يُحلّ `import` أولًا نسبةً إلى الملف المستورِد، ثم عبر مسار البحث عن المكتبات الذي يشمل `std/` الخاص بالأدوات وكل ما في `TULPA_PATH`.
