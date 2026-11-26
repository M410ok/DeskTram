# دعم إصدارات ويندوز

## 1. السياسة

ندعم ما نختبره فقط، ونرفض الباقي برسالة واضحة. لا ندّعي «كل الإصدارات».

| النظام | البناء | الحالة | ملاحظات |
|---|---|---|---|
| Windows 10 2004–22H2 | 19041–19045 | **مدعوم ومُختبر** | المعرّفات مستقرة من 19041 إلى 19045 |
| Windows 11 24H2 / 25H2 / 26H2 | 26100+ | **مدعوم ومُختبر** | تم اختباره على ويندوز 11 بنجاح |
| Windows 11 21H2 / 22H2 / 23H2 | 22000–22631 | **غير مدعوم** | تخطيطات ومعرّفات مختلفة |

إذا كان البناء غير مدعوم تظهر رسالة عربية/إنجليزية واضحة، ويُسجّل البناء في `log.txt`.
لا نحاول التخمين: استخدام معرّفات خاطئة قد يؤدي إلى سلوك غير متوقع.

## 2. كيف نكتشف البناء

`GetVersionEx` مهجور ويعيد قيمًا مزيفة بدون manifest، لذلك نقرأ:

```
HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion
    CurrentBuildNumber (REG_SZ)
```

ثم يطابق `builds::profile_for(build)` أحد الملفّين المعرّفين أدناه.

## 3. Windows 10 2004–22H2 (19041–19045)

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
| GetViewForHwnd | slot 6 في IApplicationViewCollection |

## 4. Windows 11 24H2+ (26100 وما بعده)

| العنصر | القيمة |
|---|---|
| IID IVirtualDesktopManagerInternal | `{53F5CA0B-158F-4124-900C-057158060B27}` |
| IID IVirtualDesktop | `{3F07F4BE-B107-441A-AF0F-39D82529072C}` |
| IID IApplicationViewCollection | `{1841C6D7-4F9D-42C0-AF41-8747538F10E5}` |
| MoveViewToDesktop | slot 4 |
| GetCurrentDesktop | slot 6 |
| GetDesktops | slot 7 |
| SwitchDesktop | slot 9 |
| GetViewForHwnd | slot 6 في IApplicationViewCollection |

نستخدم `>= 26100` كحد أدنى، فتشمل 26100 (24H2) و26200 (25H2) و26H2 المتوقع.
لو تغيّرت الواجهة في إصدار مستقبلي ستظهر رسالة «غير مدعوم» بدل السلوك العشوائي.

## 5. أرقام vtable

كل الواجهات تبدأ بثلاث دوال قياسية:

| الفهرس | الدالة |
|---|---|
| 0 | QueryInterface |
| 1 | AddRef |
| 2 | Release |

وبعدها تأتي دوال الواجهة بأرقامها أعلاه. أي إزاحة خاطئة تعني استدعاء دالة أخرى — لذلك
نُبقي الجدول صريحًا لكل إصدار بدل استخدام أرقام ثابتة.

## 6. التحقق

```
windesktop2 --diagnose
```

يطبع: بناء ويندوز، الملف التعريفي المطابق، نجاح الاتصال بـImmersiveShell، عدد أسطح المكتب،
والفهرس الحالي. ويُكتب نفس التقرير في:

```
%LOCALAPPDATA%\WinDesktop2\diagnose.txt
```

## 7. سجل التحقق

| التاريخ | النظام | النتيجة |
|---|---|---|
| 2026-11 | Windows 10 19045 | نجح: نقل بالاختصار، شريط السحب، التنقّل، التراي، التشخيص |
| 2026-11 | Windows 11 (26100+) | نجح الاختبار اليدوي من مستخدم خارجي |
