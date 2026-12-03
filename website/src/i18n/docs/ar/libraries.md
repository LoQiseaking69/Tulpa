# مكتبات Tulpa

لدى Tulpa سبع وحدات أصلية (مكتوبة بـ Rust ومتاحة دائمًا، منذ 3.2)، ومكتبة `std/` من وحدات مكتوبة بـ Tulpa (منذ 3.2؛ وحزمة تطوير التعريفات في 3.3؛ والاستقلالية والبرمجيات الوسيطة والمحاكاة في 3.4). وهي معًا تتيح كتابة منظومة روبوت كاملة بـ Tulpa: متحكمات متعلّمة، وبروتوكولات اتصال، ونماذج عتاد، وتصميم لوحات. ويستخدمها كلها مشروع Morty في .RAV IDE (‏`workspace/morty`).

| الوحدة | النوع | الغرض منها |
|---|---|---|
| `nn::` | أصلية | موترات مع اشتقاق تلقائي عكسي، و MLP، و Adam/SGD، ومُقيّسات متحركة، وسياسات غاوسية، وتصدير ONNX |
| `pack::` | أصلية | تحزيم ثنائي على طريقة `struct` في Python، ومصفوفات `f32`، و CRC-16/32، و COBS |
| `json::` | أصلية | ترميز JSON وفك ترميزه، والملفات |
| `tlm::` | أصلية | القياس عن بُعد لرسوم .RAV IDE المباشرة وأحداثها وروابط المخرجات |
| `cosim::` | أصلية | قيادة محرك فيزياء (.RAV IDE/MuJoCo) بخطوات متزامنة عبر TCP |
| `mujoco::` | أصلية (`--features mujoco`) | ‏MuJoCo عبر واجهة C: ‏MJCF/URDF، والبيئات المتوازية، واللقطات، ومصفوفات جاكوبي، والتلامسات ([الدليل](robotics.md)) |
| `proc::` | أصلية | العمليات: التشغيل، والبدء، وخطوط المعالجة، والمهل، والإشارات، وحدود الموارد، وسياسة العمليات ([الدليل](processes.md)) |
| `std/mujoco` | Tulpa | محاكاة روبوتات محددة الأنواع وواعية بالوحدات فوق الواجهة الأصلية أو المحاكاة المشتركة ([الدليل](robotics.md)) |
| `std/gym` | Tulpa | بيئات التعلّم المعزز: MuJoCo (موجّهة)، و MJX (دفعية على معالج الرسوميات)، وحدود المكافأة، والعشوائية المجالية، والمناهج، ومهام تحليلية ([الدليل](rl.md)) |
| `std/proc` | Tulpa | مشرفون بسياسات إعادة تشغيل، ومجمّعات عمال، وعمال بأسطر JSON، وتنفيذ عن بُعد عبر Link ([الدليل](processes.md#remote-execution-over-tulpa-link)) |
| `std/rtl` | Tulpa | محاكاة RTL دقيقة على مستوى الدورة مع موجات VCD |
| `std/eda` | Tulpa | رسم المخططات كشيفرة: فحص ERC، وميزانيات طاقة بالوحدات، وتصدير قوائم التوصيلات والمواد |
| `std/rl` | Tulpa | ‏PPO و SAC و TD3 و DQN، ومخزن الإعادة، وحلقة التدريب، والتجارب، والنشر، وتصدير ONNX، وواجهات JAX/PyTorch ([الدليل](rl.md)) |
| `std/lipm` | Tulpa | البندول المقلوب الخطي، و ZMP، ونقطة الالتقاط، ومضلعات الارتكاز |
| `std/walker` | Tulpa | المشي على قدمين: تخطيط الخطوات، والتحكم التنبؤي بـ ZMP، ومسارات الأرجحة، والحركيات العكسية لساق بست درجات حرية، والتغذية المسبقة للجاذبية، وتعديل الخطوة بنقطة الالتقاط |
| `std/topics` | Tulpa | نشر/اشتراك محدد الأنواع على طريقة ROS مبني على الإشارات |
| `std/frame` | Tulpa | تأطير حزم COBS + CRC-16 لـ UART/BLE/المقابس |
| `std/plan` | Tulpa | الاستقلالية: أشجار السلوك، وتخطيط GOAP، وتفكيك HTN، والاختيار بالمنفعة، والمهام (3.4) |
| `std/link` | Tulpa + أصلية | البرمجية الوسيطة Tulpa Link: مواضيع وخدمات ومعاملات محددة الوحدات، والاكتشاف، وجودة الخدمة (3.4)؛ وتشفير طرفي، وخدمات توثّق المستدعي |
| `std/world` و `std/emu` | Tulpa | فيزياء ثنائية الأبعاد حتمية؛ و MPU-6050 / PCA9685 / MCP3008 محاكاة مع حقن الأعطال (3.4) |
| `std/verify` | Tulpa | استكشاف شامل محدود لترتيبات الأحداث؛ وفحوص الحتمية (3.4) |
| `std/driver` | Tulpa | حزمة تطوير التعريفات: الواجهات `Driver`/`Imu`/`Thermometer`/`Rangefinder`/`Adc`/`PwmController`، وأدوات البتات، و `Regmap` (3.3) |
| `std/drivers/*` | Tulpa | تعريفات IMU ‏MPU-6050، و PWM/محرك مؤازر PCA9685، ومحوّل ADC ‏MCP3008؛ تُترجم ترجمة أصلية لـ RP2040/ESP32 (3.3) |

‏`pack::` و `json::encode` / `json::decode` مدمجة أيضًا في [آلة Tulpa الافتراضية للبرامج الثابتة](embedded.md#the-whole-language-on-a-microcontroller)، فتعمل شيفرة التأطير والإعداد على متحكم دقيق. وتحتاج `nn::` و `cosim::` و `json::load` / `save` إلى هدف سطح مكتب أو Linux. وفي البرامج الثابتة، يبلّغ `json::decode` عن المستند غير الصالح بموضع الحرف.

## مسار البحث عن المكتبات

يُحل `import "std/rtl"` (أو `import "rtl"` فقط حين لا يوجد ملف محلي بهذا الاسم) بالترتيب مقابل:

1. مجلد الملف المستورِد (كما من قبل)
2. كل مدخل في `$TULPA_PATH`
3. ‏`<tulpa binary>/../lib/tulpa`، وهو التخطيط المثبت الذي تستخدمه حزمة `.deb` والأرشيف وحزمة .RAV IDE
4. ‏`<tulpa binary>/lib`
5. مجلد `stdlib/` في شجرة المصدر، لبنيات `cargo build`

## `nn::`: الموترات والاشتقاق التلقائي

الموترات مصفوفات `f64` ثنائية الأبعاد كثيفة بترتيب الصفوف. والمتجه `1×n` والقيمة العددية `1×1`. تُسجَّل كل عملية على موتر يتطلب تدرجات. ثم يملأ استدعاء `loss.backward()` القيمة `.grad()` لكل معامل ساهم في `loss`.

⟦CODE 0⟧

**المُنشِئات:**
- ‏`tensor(data, requires_grad=false)` و `param(data)`
- ‏`zeros(r, c)` و `ones` و `full(r, c, v)`
- ‏`randn(r, c, scale=1)` و `rand` و `eye(n)`
- ‏`cat(list, dim=1)` و `stack(rows)`

**دوال الموتر:**
- **الشكل والوصول:** `shape rows cols numel item tolist flat row(i) get(i,j) set(i,j,v)`
- **الحساب:** `+ - * /` مع موترات (مع البث لـ `1×n` و `n×1` و `1×1`) أو أعداد. و `matmul`/`mm` و `pow` و `square` و `sqrt` و `abs` و `neg` و `scale` و `add_scalar`
- **دوال التنشيط:** `tanh relu sigmoid softplus exp log clamp(lo, hi) dropout(p, training)`
- **الاختزالات:** `sum(dim=nil)` و `mean(dim=nil)`. و `dim` إما 0 (عبر الصفوف) أو 1 (عبر الأعمدة). وكذلك `max min argmax norm isfinite`
- **إعادة التشكيل:** `t()` و `slice_cols(a, b)` و `slice_rows(a, b)`
- **الاشتقاق التلقائي:** `backward grad zero_grad detach param clone`
- **الشبكات الهدف:** `copy_from(t)` و `lerp_from(t, tau)`

**الطبقات:**
- لـ `Linear(in, out, gain=1)` الدوال `forward params weight bias`.
- ولـ `MLP(sizes, act, dropout, out_act, out_gain)` الدوال `forward params n_params train(bool) eval save(path) load(path) copy_from(other, tau=1)`.

**المحسّنات:** `Adam(params, lr=1e-3, weight_decay=0)` و `SGD(params, lr=0.01, momentum=0)`. ولكليهما `step zero_grad grad_norm clip_grad(max) set_lr lr steps`.

**الأدوات:**
- ‏`Scaler(features, clip=10)`: متوسط وانحراف معياري متحركان بطريقة Welford للتطبيع المباشر. الدوال: `update(rows) transform(rows) mean std count ready(n) save load`.
- ‏`mse(a, b)`
- ‏`gaussian_log_prob(x, mu, log_std)`، وتعيد `R×1`
- ‏`sample_gaussian(mu, log_std)`
- ‏`save(path, params)` و `load(path, params)`
- ‏`gauss(mu, s)` و `uniform()` و `seed(n)`

الأداء: تعمل نوى المصفوفات بـ Rust، لذا تتدرب شبكة 60→256→256→128→60 بآلاف العينات في الثانية، حتى من Tulpa المفسَّرة.

## `pack::`: التخطيطات الثنائية

⟦CODE 1⟧

**رموز الصيغة:**
- ترتيب البايتات: `<` (الترتيب الصغير، الافتراضي)، و `>` أو `!` (الترتيب الكبير)
- الرموز: `x b B ? h H i I q Q f d`
- تعمل أعداد التكرار كما في Python:‏ `"<60f"`

يمكن تمرير القيم كوسائط منفصلة أو كقائمة واحدة. والأعداد الصحيحة خارج النطاق أخطاء؛ ولا تلتف أبدًا.

## `json::`

‏`json::encode(v, pretty=false)` و `json::decode(s)` و `json::load(path)` و `json::save(path, v)`.
- تُرمَّز الكميات بقيمتها في النظام الدولي.
- تُرمَّز البنى ككائنات.
- تُرمَّز الموترات كقوائم متداخلة.

## `tlm::`: القياس عن بُعد

حين يُضبط `TULPA_TELEMETRY=1` (تضبطه .RAV IDE)، تُطلق هذه الاستدعاءات أسطر `@@tlm {json}` على stdout. ومن دونه لا تفعل شيئًا، فتبقى البرامج صامتة في سطر الأوامر.

- يضيف `tlm::plot(name, value, t=nil)` عينة إلى سلسلة رسم مباشر. ومن دون `t` تُرسم السلسلة مقابل الزمن منذ بدء البرنامج.
- يرسل `tlm::event(name, data)` علامة أو حدث سجل.
- يحدّث `tlm::status(text)` شريط حالة بيئة التطوير.
- يجعل `tlm::artifact(path, kind)` بيئة التطوير تعرض فتح ملف أنتجه البرنامج (VCD أو CSV أو قائمة توصيلات).
- يبلّغ `tlm::enabled()` عمّا إذا كان القياس عن بُعد مفعّلًا.

## `cosim::`: المحاكاة المشتركة

⟦CODE 2⟧

- **البروتوكول:** ‏JSON-RPC مفصول بأسطر جديدة عبر TCP. الطلبات `{"id", "method", "params"}`؛ والردود `{"id", "result"}` أو `{"id", "error"}`.
- **الدوال:** `info reset observe step(ctrl, substeps) set_ctrl set_state apply_force(body, f, torque) plot log call(method, params) close addr`.
- **الملاحظات:** `time qpos qvel ctrl sensors{name: [..]} com com_vel bodies contacts`.
- **التشغيل:** يبدأ *Run in Simulator* في .RAV IDE و `ravide-cli run prog.rav --model m.xml` الخادم ويضبطان `TULPA_COSIM` نيابةً عنك.
- **محركات أخرى:** يمكن ربط أي محرك بتنفيذ الدوال القليلة نفسها.

## `std/rtl`: محاكاة RTL

دلالات على مستوى نقل السجلات، كما في Verilog:
- تُقاد الأسلاك (`sim.sig`) في `comb(self)`.
- تُحمَّل السجلات (`sim.reg`) بـ `.d(v)` في `seq(self)`. وتُعتمد كل السجلات معًا عند حافة الساعة.
- يكتب `sim.trace("out.vcd")` ملف VCD قياسيًا يمكنك فتحه في عارض الموجات في .RAV IDE أو في GTKWave.

تشحن المكتبة لبنتي البناء `Divider` و `Fifo`. ويحتوي مجلد `fpga/` في Morty على نواة UART + منظّم عزم كاملة، مفحوصة بدقة البت مقابل نموذج سلوكي.

## `std/eda`: اللوحات كشيفرة

**بناء لوحة:** `Board.part(ref, kind, value, pins, cost, draw: [W])` و `regulator(ref, kind, value, input_rail, outputs, efficiency)` و `power(net, volts)` و `ground(net)` و `connect(net, pins)` و `decouple(part, pin, gnd, count)`.

**فحصها:**
- يشير `erc()` إلى المنافذ غير الموصولة، ومنافذ الطاقة أو الأرضي على نوع شبكة خاطئ، والشبكات الفارغة أو ذات المنفذ الواحد.
- يجمع `power_budget()` حمل كل خط طاقة بوحدات حقيقية (`[W]` و `[V]` و `[A]`) رجوعًا عبر كفاءات المنظمات.

**المخرجات:** `bom()` و `total_cost()` و `write_netlist` و `write_bom` و `write_json`.

## `std/rl` و `std/lipm` و `std/topics` و `std/frame`

راجع التعليق في رأس كل ملف في `stdlib/` لمثال قابل للتشغيل.
- **`rl`:** ‏`PPO(obs_dim, act_dim, hidden, lr, clip, epochs, ...)` مع `act(obs, deterministic)` و `buffer.add` و `update(last_obs)` و `save/load`.
- **`lipm`:** ‏`omega` و `capture_point` و `zmp` و `residual` و `step` و `support_polygon` و `margin` و `hull`.
- **`walker`:** ‏`plan_steps` و `adjust_step` و `dcm` و `Gait` و `zmp_reference` و `Preview` (`step` و `reset` و `set_state` و `zmp`), `swing` و `swing_yaw` و `leg_ik` و `leg_fk` و `leg_jacobian` و `support_torques` و `Walker` (`start` و `update` و `set_landing` و `dcm_ref`). يمشي بها Morty Mk II (`examples/morty/lib/gait.rav` في Tulpa Field).
- **`topics`:** ‏`Bus.publish/subscribe/topic`، إضافة إلى المُنشِئات `JointState` و `Wrench` و `Imu` و `Float64MultiArray`.
- **`frame`:** ‏`encode(payload, type, seq)` و `Decoder.feed(bytes)`، الذي يعيد المزامنة عند `0x00` التالي بعد التلف.

## `std/driver` و `std/drivers/*`

واجهات تنفّذها تعريفات العتاد (`struct X impl Imu`)، وأدوات بتات وبايتات للأعداد الصحيحة تُترجم ترجمة أصلية، وتعريفات مرجعية. الدليل الكامل في [حزمة تطوير التعريفات](drivers.md)، وبناء التعريفات للمتحكمات الدقيقة في [الأهداف الأصلية والمدمجة](embedded.md).

## `std/plan` و `std/link` و `std/world` و `std/emu` و `std/verify`

- [الاستقلالية](autonomy.md):‏ `std/plan`.
- [Tulpa Link](link.md):‏ `std/link` (وسيلة النقل الأصلية هي `tlink::`؛ استخدمها عبر `std/link`).
- [المحاكاة والتحقق](simulation.md):‏ `std/world` و `std/emu` و `std/verify`.

## `depin::` و `std/depin`

هوية الأجهزة (‏Ed25519، وعناوين متوافقة مع Solana)، والأظرف الموقّعة، وسجل المُحقِّق (القبول والإيصالات والحقب وجذور Merkle)، والقسمة الدقيقة للمكافآت. راجع [DePIN](depin.md).

## `std/fleet` و `std/ros2`

وكيل الأسطول على جانب الروبوت ووحدة تحكم المشغّل، وجسر ROS 2. راجع [عمليات الأسطول](fleet.md).
