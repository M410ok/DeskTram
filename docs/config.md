# الإعدادات

الملف: `%APPDATA%\WinDesktop2\config.json` (UTF-8).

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
    "mode": "edge",
    "edge_dwell_ms": 400,
    "top_offset_px": 96,
    "follow_window": true,
    "cell_width": 180,
    "cell_height": 120,
    "max_cells": 8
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
| `hotkey.next` | نص | `Win+Shift+Left` | نقل إلى السطح التالي |
| `hotkey.prev` | نص | `Win+Shift+Right` | نقل إلى السطح السابق |
| `overlay.mode` | `edge` \| `modifier` \| `both` \| `off` | `edge` | طريقة تفعيل شريط السحب |
| `overlay.edge_dwell_ms` | 100–2000 | `400` | مدة الثبات أعلى الشاشة |
| `overlay.top_offset_px` | 64–160 | `96` | بُعد الشريط عن الحافة (تحت Snap) |
| `overlay.follow_window` | bool | `true` | الانتقال مع النافذة عند الإفلات |
| `overlay.cell_width/height` | 120–260 / 90–180 | 180/120 | حجم الخلية |
| `overlay.max_cells` | 4–8 | `8` | أقصى عدد خلايا قبل التصغير |
| `log_level` | `off` \| `error` \| `info` \| `debug` | `info` | مستوى السجل |

## 3. صيغة الاختصار

`Mod+Mod+Key` بأسماء إنجليزية بسيطة:

- المعدّلات: `Win`, `Ctrl`, `Alt`, `Shift`
- المفاتيح: `A`–`Z`, `0`–`9`, `Left`, `Right`, `Up`, `Down`, `F1`–`F24`, `Space`, `Tab`

أمثلة: `Win+Shift+Left`, `Ctrl+Alt+1`, `Win+Alt+Right`.

قواعد:
- يجب أن يحتوي مفتاحًا واحدًا على الأقل ومعدّلًا واحدًا على الأقل.
- `Win+<حرف>` قد يُحجز من النظام → ننتقل تلقائيًا للهوك ونُظهر تنبيهًا.
- تعارض بين `next` و`prev` → خطأ في التحقق.

## 4. التحميل والحفظ

- يُقرأ عند البدء؛ ملف مفقود = القيم الافتراضية.
- JSON تالف = نسخة احتياطية `.bak` + افتراضيات + سجل.
- الحفظ من نافذة الإعدادات ذرّي: كتابة ملف مؤقت ثم `ReplaceFile`.
- التغييرات التي تحتاج إعادة تشغيل (مثل تغيير الوضع الأساسي) تُطبّق فورًا حيث أمكن.

## 5. التشغيل مع ويندوز

لا يُخزَّن في `config.json`، بل حالة حقيقية:

- مفعّل = قيمة تحت `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` باسم `WinDesktop2`.
- القيمة: `"C:\path\windesktop2.exe" --run`.
- ميزة على اختصار `.lnk`: تدعم المسارات العربية بلا مشاكل ترميز.
- قائمة التراي تقرأ الحالة الفعلية عند كل فتح، لا من الإعدادات.
