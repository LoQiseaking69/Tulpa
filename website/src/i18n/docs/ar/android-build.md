# بناء Tulpa Field والإصدارات

يوجد Tulpa Field في [`android/`](https://github.com/LoQiseaking69/Tulpa/tree/main/android) ضمن مستودع Tulpa.

⟦CODE 0⟧

ينسخ بناء Gradle المجلدات `examples/` و `docs/` و `stdlib/` من المستودع إلى ملف APK، إضافة إلى نماذج MuJoCo المضمّنة، فيشحن التطبيق دائمًا ما تشحنه الأدوات.

## ما يفعله التكامل المستمر

يعمل `.github/workflows/android.yml` عند كل طلب سحب ودفع إلى `main` يمس التطبيق أو اللغة:

1. يبني MuJoCo للمضيف ولـ `arm64-v8a` و `armeabi-v7a` و `x86_64` باستخدام NDK (مع تخزين مؤقت)؛
2. يشغّل اختبارات الجسر على المضيف: `phone::` والفيزياء والمحاكاة المشتركة (يجب أن تتوازن العربة والبندول وأن يعمل Morty)، وكل مثال مضمّن؛
3. يترجم `libtulpa_android.so` ترجمة متقاطعة باستخدام `cargo ndk` ويحزم `libmujoco.so` بجانبه؛
4. يجمع ملف APK للإصدار ويتحقق من توقيعه؛
5. يشغّل محاكي Android 14، ويفتح التطبيق، ويشغّل مقتطفًا من الدليل ومثالًا و REPL ومثالي المحاكاة المشتركة، ويلتقط صورًا للشاشة؛
6. في مهمة macOS موازية، يبني MuJoCo وجسر Rust (‏`ios/native`) كمكتبات ثابتة لأجهزة iOS والمحاكي، ويولّد مشروع Xcode باستخدام XcodeGen، ويشغّل مجموعة اختبارات XCUITest السريعة على محاكي iPhone (الدليل والمكتبة والمحرر و REPL والحساسات ومحاكاة العربة والبندول)، ثم يؤرشف بناء Release ويحزم `TulpaField-<version>.ipa` بتوقيع مخصص إضافة إلى مصدر AltStore/SideStore؛
7. ينشر `field-v<version>` مع ملفي APK و IPA عند تغيّر `android/VERSION` على `main` (كانت الإصدارات حتى 1.3.0 لـ Android فقط باسم `android-v<version>`).

خطوات iOS برامج نصية في `ios/ci/` وتعمل بالطريقة نفسها على أي Mac؛ راجع [ios/README.md](https://github.com/LoQiseaking69/Tulpa/blob/main/ios/README.md).

## البناء محليًا

تحتاج إلى Android SDK و NDK، و Rust مع أهداف Android، و `cargo-ndk` و CMake و Ninja و Gradle 8.11.

⟦CODE 1⟧

## التوقيع

تُوقَّع الإصدارات بمفتاح إصدار HermiTech المأخوذ من أربعة أسرار (أو متغيرات) في المستودع: `KEYSTORE_BASE64` و `KEYSTORE_PASSWORD` و `KEY_ALIAS` و `KEY_PASSWORD`. ويُقرأ الاسم المستعار من مخزن المفاتيح إن غاب `KEY_ALIAS`. ومن دون مخزن مفاتيح يُوقَّع ملف APK بتوقيع التصحيح، ويُحفظ كمخرج لسير العمل، ولا يُنشر أبدًا.
