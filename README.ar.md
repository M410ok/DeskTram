# DeskTram

[English](README.md) · **العربية** · [中文](README.zh.md) · [Русский](README.ru.md)

> **نقل النوافذ بين أسطح المكتب الافتراضية — باختصار، أو بسحب نافذة إلى أعلى الشاشة.**

تطبيق صغير بلا تبعيات في علبة نظام Windows، مكتوب بلغة Rust. يجعل نقل النوافذ
بين أسطح المكتب الافتراضية سريعًا كسرعة نقلها بالفأرة، ويعمل بالعربية (RTL)
والإنجليزية على حد سواء. وهو مفيد بخاصة على الحواسيب المحمولة وإعدادات الشاشة
الواحدة، حيث تحل أسطح المكتب الافتراضية محل الشاشة الثانية.

![DeskTram](docs/banner.png)

[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white)](#requirements)
[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?logo=rust&logoColor=white)](#build-from-source)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Release](https://img.shields.io/github/v/release/M410ok/DeskTram?color=0b7bd6)](https://github.com/M410ok/DeskTram/releases/latest)

## لماذا DeskTram

يستطيع Windows التبديل بين أسطح المكتب الافتراضية عبر `Win+Ctrl+Arrows`، لكن نقل *النافذة
الحالية* إلى سطح مكتب آخر ليس له اختصار أصلي. يضيف DeskTram هذا بالضبط — إضافةً إلى
منتقي أسطح مكتب مرئي يظهر بالضبط عندما تحتاجه.

- **اختصار واحد** لنقل النافذة النشطة.
- **إيماءة واحدة** (السحب إلى الحافة العلوية) لاختيار سطح مكتب بالفأرة.
- **نقرة واحدة** (وضع التنقل) للتبديل من دون نقل أي نافذة.

## الميزات

- **لوحة المفاتيح:** اختصار قابل للضبط لنقل النافذة النشطة (الافتراضي `Win+Shift+Left/Right`).
- **منتقي السحب:** اسحب أي نافذة إلى أعلى الشاشة وأفلتها على سطح مكتب.
- **`Ctrl+Alt` أثناء السحب:** إظهار المنتقي فورًا.
- **وضع التنقل:** اضغط باستمرار على `Ctrl+Alt`، أو حرّك الفأرة إلى الحافة العلوية، ثم انقر
  على سطح مكتب للتبديل فحسب.
- **التنقل عبر الحواف الجانبية (بالفأرة فقط):** عند عدم سحب أي نافذة، أبقِ المؤشر على
  الحافة اليسرى أو اليمنى للشاشة لمدة 500 مللي ثانية للتبديل إلى سطح المكتب على ذلك
  الجانب. تعود الفأرة للظهور في الربع الأول من الجانب المقابل (25% / 75%)، مع حركة
  التبديل الأصلية في Windows.
- **OSD:** يعرض اسم سطح المكتب واسم التطبيق.
- **ثنائي اللغة:** يتبع لغة واجهة Windows (العربية بتخطيط RTL، أو الإنجليزية).
- **واعٍ بـ DPI لكل شاشة** (FHD / 2K / 4K).
- **قائمة علبة النظام:** تغيير الاختصار (مع حالة متاح/محجوز)، فتح مجلد السجلات،
  حول التطبيق، بدء التشغيل مع Windows، الخروج.
- **مثيل واحد**، ملف سجلات دوّار، وتقرير `--diagnose` للدعم.

## الاختصارات

| الاختصار | الإجراء |
|---|---|
| `Win+Shift+Left / Right` | نقل النافذة الحالية إلى سطح المكتب على اليسار / اليمين |
| `Ctrl+Alt` (ضغط باستمرار، بلا سحب) | فتح المنتقي — تبديل فقط |
| `Ctrl+Alt` أثناء سحب نافذة | فتح المنتقي — نقل النافذة معك |
| سحب نافذة إلى الحافة العلوية | فتح المنتقي تلقائيًا |
| تحريك الفأرة إلى الحافة العلوية | فتح المنتقي دون سحب |
| تحريك الفأرة إلى الحافة اليسرى/اليمنى (بلا سحب) | التبديل إلى سطح المكتب المجاور بعد 500 مللي ثانية؛ ينتقل المؤشر إلى الربع المقابل |
| `Win+Ctrl+Left / Right` | التبديل بين أسطح المكتب المدمج في Windows |

> في الواجهة العربية (RTL) يكون اتجاه السهم معكوسًا: `Left` = سطح المكتب التالي.
> يُعترض الاختصار الافتراضي لأن Windows يحجز `Win+Shift+Arrows` لنقل
> النوافذ بين الشاشات. بدائل: `Ctrl+Alt` أو `Ctrl+Shift`.

## التثبيت

1. نزّل **`DeskTram-?-win64.zip`** من [Releases](https://github.com/M410ok/DeskTram/releases/latest).
2. فك ضغطه في أي مكان وشغّل `DeskTram.exe` (أو `run.cmd`).
3. يظهر التطبيق في منطقة الإشعارات (وقد يكون مخفيًا تحت زر `^` للعناصر الفائضة).
4. اختياري: شغّل `install.cmd` لبدء تشغيله مع Windows.

إذا لم تجد الأيقونة، شغّل:

```powershell
DeskTram.exe --menu    # open the menu at the mouse cursor
DeskTram.exe --about   # show the shortcut cheat sheet
```

## المتطلبات

| Windows | إصدار البناء | الحالة |
|---|---|---|
| Windows 10 2004–22H2 | 19041–19045 | مدعوم، مُختبَر |
| Windows 11 24H2 / 25H2 / 26H2 | 26100+ | مدعوم، مُختبَر |
| Windows 11 21H2 / 22H2 / 23H2 | 22000–22631 | غير مدعوم (رسالة واضحة) |

راجع [`docs/builds.md`](docs/builds.md) لواجهات COM وخانات vtable المستخدمة في كل إصدار.

## سطر الأوامر

```text
DeskTram.exe                 Run in the background
DeskTram.exe --install       Register autostart + launch
DeskTram.exe --uninstall     Remove autostart + close
DeskTram.exe --startup on|off
DeskTram.exe --hotkey win+shift|ctrl+alt|ctrl+shift
DeskTram.exe --menu          Open the tray menu at the cursor
DeskTram.exe --about         Show the shortcut cheat sheet
DeskTram.exe --diagnose      Compatibility report (saved to diagnose.txt)
DeskTram.exe --move <n>      Move the foreground window to desktop n
DeskTram.exe --version
```

## البناء من المصدر

```powershell
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
```

المتطلبات: Rust 1.80+ (سلسلة أدوات MSVC) وWindows SDK (لـ `rc.exe`، الذي
يضمّن الأيقونة ومعلومات الإصدار).

```text
crates/
  core/    COM access, build profiles, window queries, locales, config
  hooks/   shortcut parsing, window move/size tracking
  ui/      overlay layout and theme constants
  app/     the binary: lifecycle, tray, hotkeys, picker, CLI
packaging/ wrapper .cmd scripts shipped next to the exe
docs/      architecture, overlay, builds, config, privacy
```

## الإعداد

`%APPDATA%\DeskTram\config.json` يُنشأ عند أول حفظ. راجع [`docs/config.md`](docs/config.md).

## الخصوصية والأمان

- **لا وصول إلى الشبكة. لا تتبّع. لا جمع بيانات.**
- يعمل بحقوق المستخدم العادية (لا يلزم مسؤول).
- يستخدم خطاف لوحة مفاتيح منخفض المستوى (`WH_KEYBOARD_LL`) للاختصار المحجوز،
  ولهذا قد تُطلق بعض أدوات الفحص الاستدلالية إنذارًا كاذبًا.
- الملف التنفيذي حاليًا **غير موقّع**؛ تحقق من SHA256 المنشور قبل التشغيل.
- راجع [`docs/privacy.md`](docs/privacy.md).

## نوافذ المسؤول (UIPI)

يعمل DeskTram **دون حقوق مسؤول** بحكم التصميم: أقل صلاحية، بلا مطالبة UAC،
ومدخل بدء تشغيل عادي لكل مستخدم.

يحظر Windows على العمليات ذات الصلاحيات الأدنى التعامل مع النوافذ ذات الصلاحيات الأعلى (UIPI)،
لذلك **لا يمكن نقل نوافذ التطبيقات العاملة كمسؤول** أثناء تشغيل DeskTram
بشكله العادي. يظل التبديل بين أسطح المكتب يعمل؛ نقل تلك النوافذ وحده هو المحظور.

إذا احتجت إلى نقل النوافذ ذات الصلاحيات المرتفعة، افتح قائمة علبة النظام:

- **إعادة التشغيل كمسؤول** - يعيد تشغيل DeskTram بصلاحيات مرتفعة (مطالبة UAC واحدة).
- **بدء التشغيل بصلاحيات مرتفعة عند تسجيل الدخول** - يسجّل مهمة مجدولة تبدأ DeskTram
  بصلاحيات مرتفعة عند تسجيل الدخول دون مطالبة؛ عطّلها من القائمة نفسها.

المقايضة: عند تشغيله بصلاحيات مرتفعة، يستطيع DeskTram نقل كل النوافذ، لكن بدء تشغيله يدويًا
يتطلب مطالبة UAC ما لم تكن المهمة المجدولة مفعّلة. التشغيل بصلاحيات مرتفعة
اختياري ولا يلزم أبدًا للاستخدام العادي.

## استكشاف الأخطاء وإصلاحها

- شغّل `diagnose.cmd`، ثم أرسل `%LOCALAPPDATA%\DeskTram\diagnose.txt` و`log.txt`.
- أبلغ عن المشكلات في [GitHub Issues](https://github.com/M410ok/DeskTram/issues).
- ضمّن إصدار Windows، وعدد الشاشات، وخطوات إعادة الإنتاج الدقيقة.

## الترخيص

MIT — راجع [LICENSE](LICENSE).
