# التثبيت

تُشحن Tulpa كملف تنفيذي واحد هو `tulpa`، إضافة إلى المكتبة `std/`. تضم .RAV IDE هذه الأدوات، لذا فإن مثبّت بيئة التطوير على Windows هو أسرع طريقة للحصول على الاثنين.

## ‏.RAV IDE على Windows (موصى به)

نزّل `RAVIDE-Setup-<version>-x64.exe` من [إصدارات .RAV IDE](https://github.com/LoQiseaking69/dotRAV_IDE/releases). المثبّت:

- يضم بيئة التطوير و MuJoCo وأدوات Tulpa (`tulpa.exe` + `std/`)
- يمكنه إضافة `tulpa` إلى `PATH` وربط ملفات `.rav` / `.tlp`
- يُثبَّت لكل مستخدم دون صلاحيات مسؤول، أو لجميع المستخدمين

تُنسخ المشاريع القابلة للتعديل، ومنها Morty، إلى `Documents\RAV IDE`.

## حزم إصدارات Tulpa

يبني سير العمل `release` الحزم عند كل وسم `v*` ويرفقها بـ [إصدارات Tulpa](https://github.com/LoQiseaking69/Tulpa/releases).

| المنصة | الحزمة | التثبيت |
|---|---|---|
| Linux x86_64 / arm64 / armv7 (Raspberry Pi 3/4/5) | `tulpa-<version>-<target>.tar.gz` | فك الضغط ثم `./install.sh` أو `sudo ./install.sh /usr/local` |
| Debian / Ubuntu / Raspberry Pi OS | `tulpa_<version>_<arch>.deb` | `sudo apt install ./tulpa_<version>_<arch>.deb` |
| macOS (Intel / Apple silicon) | `tulpa-<version>-<x86_64\|aarch64>-apple-darwin.tar.gz` | فك الضغط وضع `tulpa` في `PATH` |
| Windows | مثبّت .RAV IDE | انظر أعلاه، أو ابنِ من المصدر |
| VS Code | `tulpa-lang-<version>.vsix` | `code --install-extension tulpa-lang-<version>.vsix` |

> [!NOTE]
> أحدث إصدار هو **v3.7.0**: سجل الحزم للمطورين من خارج المشروع (معرّفات المؤلفين وصفحاتهم،
> وفحوص النشر مع معاينة وتأكيد، و`tulpa pkg outdated` و`pin` و`resolve`، وذاكرة تخزين مؤقت دون اتصال،
> ودعم الوكيل، والسجل المستضاف افتراضيًا)، مع عرض Packages في .RAV IDE 2.7، فوق منظومة الروبوتات في 3.6.

## بناء Tulpa من المصدر

يتطلب Rust **1.82** أو أحدث.

⟦CODE 0⟧

ثبّته بالأمر `scripts/deploy.sh [PREFIX]`. يبني `scripts/release.sh` الأرشيف وحزمة `.deb` وملف `.vsix` للمضيف، ويترجم `scripts/cross_compile.sh` ترجمة متقاطعة لـ Raspberry Pi.

تحتاج الترجمة الأصلية (`tulpa build`) أيضًا إلى **clang 14+** في `PATH`.

وتحتاج بنيات البرامج الثابتة أيضًا إلى حزمة تطوير اللوحة:

- **RP2040:** ‏[Pico SDK](https://github.com/raspberrypi/pico-sdk) 2.x، مع ضبط `PICO_SDK_PATH`.
- **عائلة ESP32:** ‏[ESP-IDF](https://docs.espressif.com/projects/esp-idf/) 5.x. وتحتاج رقائق Xtensa ‏(ESP32 و S2 و S3) أيضًا إلى clang من Espressif:‏ `python $IDF_PATH/tools/idf_tools.py install esp-clang`.

## تشغيل .RAV IDE من المصدر (Linux و macOS و Windows)

استنسخ المستودعين جنبًا إلى جنب، مع وضع Tulpa في مجلد باسم `tulpa`. تبحث .RAV IDE تلقائيًا عن `../tulpa/target/release/tulpa`.

⟦CODE 1⟧

### توجيه .RAV IDE إلى مجموعة أدوات

تبحث .RAV IDE بالترتيب في: المسار المضبوط في **Settings ▸ Tulpa Toolchain**، ثم متغير البيئة `TULPA_BIN`، ثم `tulpa` في `PATH` والبنيات المضمّنة أو المجاورة. شغّل `python -m tulpa_bridge doctor` لترى أيها اختارت.

## التحقق من التثبيت

⟦CODE 2⟧
