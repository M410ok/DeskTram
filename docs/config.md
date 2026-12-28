# الإعدادات

الملف: `%APPDATA%\DeskTram\config.json` (UTF-8).

## 1. مثال كامل

```json
{
  "language": "auto",
  "arrows": "auto",
  "osd": {
    "enabled": true,
    "duration_ms": 1300
  },
  "hotkey": {
    "enabled": true,
    "next": "Win+Shift+Left",
    "prev": "Win+Shift+Right"
  },
  "overlay": {
    "mode": "both",
    "edge_dwell_ms": 300,
    "side_dwell_ms": 500,
    "top_offset_px": 96,
    "follow_window": true,
    "cell_width": 180,
    "cell_height": 120,
    "edge_nav": true,
    "side_nav": true
  },
  "log_level": "info"
}
```

## 2. الحقول

| المفتاح | القيم | الافتراضي | الشرح |
|---|---|---|---|
| `language` | `auto` \| `ar` \| `en` | `auto` | `auto` = لغة واجهة ويندوز |
| `arrows` | `auto` \| `normal` \| `reversed` | `auto` | `auto` = معكوسة في الواجهات RTL |
| `osd.enabled` | bool | `true` | إظهار اللافتة |
| `osd.duration_ms` | 400–8000 | `1300` | مدة بقاء اللافتة |
| `hotkey.enabled` | bool | `true` | تعطيل الاختصار كليًا |
| `hotkey.next` | نص | `Win+Shift+Left` | نقل إلى السطح التالي. القيمة غير الصالحة تُستبدل بالافتراضي وتُحفظ |
| `hotkey.prev` | نص | `Win+Shift+Right` | نقل إلى السطح السابق. يجب مشاركة معدّلات next؛ وإلا يُصلح إلى `…+Right` |
| `overlay.mode` | `edge` \| `modifier` \| `both` \| `off` | `both` | طريقة تفعيل شريط السحب |
| `overlay.edge_dwell_ms` | 100–2000 | `300` | مدة الثبات أعلى الشاشة |
| `overlay.side_dwell_ms` | 100–2000 | `500` | مدة الثبات على الحافة الجانبية (تنقّل المؤشر فقط) |
| `overlay.top_offset_px` | 64–160 | `96` | بُعد الشريط عن الحافة (تحت Snap) |
| `overlay.follow_window` | bool | `true` | الانتقال مع النافذة عند الإفلات |
| `overlay.cell_width/height` | 120–260 / 90–180 | 180/120 | حجم الخلية |
| `overlay.edge_nav` | bool | `true` | فتح الشريط بتمرير الماوس على أعلى الشاشة (بدون سحب) |
| `overlay.side_nav` | bool | `true` | تبديل سطح المكتب بلمس الحافة اليمنى/اليسرى للشاشة (تحرّك المؤشر فقط) |
| `log_level` | `off` \| `info` | `info` | `off` يوقف كتابة السجل |

## 3. صيغة الاختصار

`Mod+Mod+Key` بأسماء إنجليزية بسيطة:

- المعدّلات: `Win`, `Ctrl`, `Alt`, `Shift`
- المفاتيح: `A`–`Z`, `0`–`9`, `Left`, `Right`, `Up`, `Down`, `F1`–`F24`, `Space`, `Tab`

أمثلة: `Win+Shift+Left`, `Ctrl+Alt+1`, `Ctrl+Alt+Right`.

قواعد:
- يجب أن يحتوي مفتاحًا واحدًا على الأقل ومعدّلًا واحدًا على الأقل.
- `Win+<حرف>` قد يُحجز من النظام ← ننتقل تلقائيًا للهوك، ويُسجَّل ذلك في `log.txt`.
- تعارض بين `next` و`prev` (معدّلات مختلفة أو نفس المفتاح) ← يُصلح تلقائيًا: تُوحَّد المعدّلات مع `next`، ويُختار السهم المعاكس عند تساوي المفتاح، ويُحفظ.

## 4. التحميل والحفظ

- يُقرأ عند البدء؛ ملف مفقود = القيم الافتراضية. القيم الرقمية/النصية غير الصالحة تُصلح عند التحميل، ويُحفظ `config.json` مرة واحدة إن تغيّر شيء.
- `hotkey.enabled=false` ← لا يُعدَّل الملف ولا يُحفظ، ويُتجاهل أي تغيير.
- JSON تالف = نسخة احتياطية `.bak` + افتراضيات + سجل.
- الحفظ ذرّي: كتابة ملف مؤقت ثم `std::fs::rename` (لا `ReplaceFile`).
- التغييرات التي تحتاج إعادة تشغيل (مثل تغيير الوضع الأساسي) تُطبّق فورًا حيث أمكن.

## 5. التشغيل مع ويندوز

لا يُخزَّن في `config.json`، بل حالة حقيقية:

- مفعّل = قيمة تحت `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` باسم `DeskTram`.
- القيمة: `"C:\path\desktram.exe" --run`.
- ميزة على اختصار `.lnk`: تدعم المسارات العربية بلا مشاكل ترميز.
- قائمة التراي تقرأ الحالة الفعلية عند كل فتح، لا من الإعدادات.
