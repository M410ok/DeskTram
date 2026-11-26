# دعم إصدارات ويندوز

## 1. السياسة

ندعم ما نختبره فقط، ونرفض الباقي برسالة واضحة. لا ندّعي «كل الإصدارات».

| النظام | البناء | الحالة | ملاحظات |
|---|---|---|---|
| Windows 10 2004–22H2 | 19041–19045 | مدعوم (مُختبر في نسخة PowerShell) | المعرّفات مستقرة من 19041 إلى 19045 |
| Windows 11 24H2 | 26100 | مدعوم نظريًا (يحتاج اختبارًا) | نفس تخطيط 25H2 |
| Windows 11 25H2 | 26200 | مدعوم نظريًا (يحتاج اختبارًا) | حسب جدول VD.ahk |
| Windows 11 26H2 | 26300+ (متوقع) | **ينتظر التحقق** | نستخدم `>= 26100`؛ إن تغيّرت الواجهة نضيف مدخلًا |
| Windows 11 21H2/22H2/23H2 | 22000–22631 | **غير مدعوم** | تخطيطات وIIDs مختلفة (HMONITOR وغيرها) |

## 2. الواجهات والقيم

### Windows 10 2004–22H2 (19041–19045)

| العنصر | القيمة |
|---|---|
| CLSID_ImmersiveShell | `{C2F03A33-21F5-47FA-B4BB-156362A2F239}` |
| CLSID_VirtualDesktopManagerInternal | `{C5E0CDCA-7B6E-41B2-9FC4-D93975CC467B}` |
| IID IVirtualDesktopManagerInternal | `{F31574D6-B682-4CDC-BD56-1827860ABEC6}` |
| IID IVirtualDesktop | `{FF72FFDD-BE7E-43FC-9C03-AD81681E88E4}` |
| IID IApplicationViewCollection | `{1841C6D7-4F9D-42C0-AF41-8747538F10E5}` |
| MoveViewToDesktop | slot 4 |
| GetCurrentDesktop | slot 6 |
| GetDesktops | slot 7 |
| SwitchDesktop | slot 9 |
| CreateDesktop | slot 10 |
| GetViewForHwnd | slot 6 (في IApplicationViewCollection) |

### Windows 11 24H2+ (26100، 26200، 26H2؟)

| العنصر | القيمة |
|---|---|
| IID IVirtualDesktopManagerInternal | `{53F5CA0B-158F-4124-900C-057158060B27}` |
| IID IVirtualDesktop | `{3F07F4BE-B107-441A-AF0F-39D82529072C}` |
| MoveViewToDesktop | slot 4 |
| GetCurrentDesktop | slot 6 |
| GetDesktops | slot 7 |
| SwitchDesktop | slot 9 |
| CreateDesktop | slot 11 |

> المصدر: جدول `VD.ahk` (مُختبر من المجتمع على 26100/26200). الـslots هي أرقام مطلقة
> في vtable حيث 0=QueryInterface، 1=AddRef، 2=Release.

## 3. كيفية الاستخدام

- `builds::current_build()` يقرأ البناء عبر `RtlGetVersion` (وليس `GetVersionEx` المهجور).
- `builds::profile_for(build)` يرجّع `&'static BuildProfile` أو `None`.
- `None` → `CoreError::UnsupportedBuild { build }` → رسالة مترجمة + سجل.
- كل الوصول للواجهات يمر عبر `com::VirtualDesktops` ولا يعرف عن البناء شيئًا سوى الملف الشخصي.

## 4. إضافة إصدار جديد

1. شغّل `windesktop2.exe --diagnose` على الجهاز المستهدف.
2. انسخ سطر التشخيص: البناء، نتائج اختبار كل IID/slot.
3. أضف `BuildProfile` في `crates/core/src/builds.rs`.
4. اختبر: النقل، التبديل، العدد، إعادة تشغيل المستكشف.
5. أضف صفًا في جدول `README.md` و`docs/builds.md`.

## 5. مخرجات `--diagnose` (نموذج)

```
WinDesktop2 0.1.0
Windows build      : 19045
Profile            : Windows 10 2004-22H2 (19041-19045)
ImmersiveShell     : OK
ManagerInternal    : OK  (F31574D6-B682-4CDC-BD56-1827860ABEC6)
Desktops           : 2
Current index      : 0
Move test          : OK  (window moved to 1 and back)
Hotkey             : RegisterHotKey OK  (Win+Shift+Left)
Overlay            : OK
Config             : C:\Users\...\AppData\Roaming\WinDesktop2\config.json
```

## 6. مخاطر

- مايكروسوفت قد تغيّر الواجهات في أي تحديث تراكمي (كما حدث سابقًا). لذلك:
  - `--diagnose` هو أداة الدعم الأولى.
  - خطأ الواجهة لا ينهار: يظهر كرسالة «غير مدعوم» ويُسجّل.
  - لا نستخدم `IHx` أو حقن؛ فقط COM + رسائل Win32 موثقة.
