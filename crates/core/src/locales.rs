//! نصوص الواجهة (عربي/إنجليزي).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ar,
    En,
}

pub struct Strings {
    pub rtl: bool,
    pub app_name: &'static str,
    pub desktop_word: &'static str,
    pub no_desktop_left: &'static str,
    pub no_desktop_right: &'static str,
    pub cannot_move: &'static str,
    pub service_error: &'static str,
    pub already_running: &'static str,
    pub startup_on: &'static str,
    pub startup_off: &'static str,
    pub menu_startup: &'static str,
    pub menu_settings: &'static str,
    pub menu_logs: &'static str,
    pub menu_hotkey: &'static str,
    pub hotkey_free: &'static str,
    pub hotkey_reserved: &'static str,
    pub hotkey_current: &'static str,
    pub hotkey_label: &'static str,
    pub menu_elevate: &'static str,
    pub menu_admin: &'static str,
    pub menu_task: &'static str,
    pub menu_task_off: &'static str,
    pub task_warning: &'static str,
    pub task_failed: &'static str,
    pub mode_switch: &'static str,
    pub mode_move: &'static str,
    pub menu_about: &'static str,
    pub menu_exit: &'static str,
    pub about_title: &'static str,
    pub about_text: &'static str,
    pub shortcuts: &'static str,
    pub tray_tip: &'static str,
    pub overlay_hint: &'static str,
    pub unsupported_build: &'static str,
    pub file_explorer: &'static str,
}

pub static AR: Strings = Strings {
    rtl: true,
    app_name: "DeskTram",
    desktop_word: "سطح المكتب",
    no_desktop_left: "لا يوجد سطح مكتب على اليسار",
    no_desktop_right: "لا يوجد سطح مكتب على اليمين",
    cannot_move: "لا يمكن نقل هذه النافذة",
    service_error:
        "تعذر الاتصال بخدمة أسطح المكتب في ويندوز. تأكد من أن مستكشف الملفات يعمل ثم أعد المحاولة.",
    already_running: "الأداة تعمل بالفعل في الخلفية.",
    startup_on: "تم تفعيل التشغيل مع بدء ويندوز",
    startup_off: "تم إيقاف التشغيل مع بدء ويندوز",
    menu_startup: "التشغيل مع بدء ويندوز",
    menu_logs: "فتح مجلد السجل",
    menu_hotkey: "تغيير الاختصار",
    hotkey_free: "متاح",
    hotkey_reserved: "محجوز",
    hotkey_current: "الحالي",
    hotkey_label: "الاختصار الحالي",
    menu_elevate: "إعادة التشغيل كمسؤول",
    menu_admin: "الأداة تعمل كمسؤول",
    menu_task: "تشغيل تلقائي كمسؤول عند الدخول",
    menu_task_off: "إلغاء التشغيل التلقائي كمسؤول",
    task_warning: "سيعمل \u{200E}DeskTram\u{200E} بصلاحيات المسؤول عند كل تسجيل دخول.\n\nمجلد التطبيق قابل للكتابة بحسابك، لذا يمكن لبرنامج آخر استبدال الملف وتشغيله بصلاحيات مسؤول.\n\nالأفضل نقل التطبيق إلى \u{200E}Program Files\u{200E} أولًا.\n\nهل تريد المتابعة؟",
    task_failed: "تعذّر تعديل التشغيل التلقائي كمسؤول. شغّل الأداة كمسؤول ثم حاول مجددًا.",
    mode_switch: "تنقّل",
    mode_move: "نقل",
    menu_settings: "الإعدادات",
    menu_about: "عن الأداة",
    menu_exit: "خروج",
    about_title: "عن الأداة",
    about_text:
        "DeskTram - انقل نوافذ التطبيقات بين أسطح المكتب بالاختصار أو بسحب النافذة إلى أعلى الشاشة.",
    shortcuts: "اختصارات لوحة المفاتيح:\n\n\
• Win+Ctrl+Left / Right\n\
   الانتقال بين أسطح المكتب (اختصار ويندوز الأصلي)\n\n\
• Win+Shift+Left / Right\n\
   نقل التطبيق الحالي إلى السطح التالي أو السابق\n\n\
• Ctrl+Alt بدون سحب تطبيق\n\
   يفتح شريط الانتقال (تنقّل فقط)\n\n\
• Ctrl+Alt مع سحب تطبيق\n\
   يفتح الشريط لنقل التطبيق معك\n\n\
────────────────────\n\n\
باستخدام الماوس:\n\n\
• سحب تطبيق إلى أعلى الشاشة\n\
   يفتح الشريط تلقائيًا\n\n\
• تمرير الماوس إلى أعلى الشاشة\n\
   يفتح الشريط للانتقال بدون سحب\n\n\
ملاحظة: في الواجهة العربية ينعكس اتجاه الأسهم (Left = السطح التالي).",
    tray_tip: "DeskTram - نقل النوافذ بين أسطح المكتب",
    overlay_hint: "أفلت النافذة على سطح المكتب المطلوب",
    unsupported_build: "إصدار ويندوز لديك غير مدعوم في هذه النسخة.",
    file_explorer: "مستكشف الملفات",
};

pub static EN: Strings = Strings {
    rtl: false,
    app_name: "DeskTram",
    desktop_word: "Desktop",
    no_desktop_left: "No desktop to the left",
    no_desktop_right: "No desktop to the right",
    cannot_move: "This window cannot be moved",
    service_error: "Could not reach the Windows virtual desktop service. Make sure File Explorer is running.",
    already_running: "DeskTram is already running in the background.",
    startup_on: "Enabled: start with Windows",
    startup_off: "Disabled: no longer starts with Windows",
    menu_startup: "Start with Windows",
    menu_settings: "Settings",
    menu_logs: "Open log folder",
    menu_hotkey: "Change shortcut",
    hotkey_free: "available",
    hotkey_reserved: "reserved",
    hotkey_current: "current",
    hotkey_label: "Current shortcut",
    menu_elevate: "Restart as administrator",
    menu_admin: "Running as administrator",
    menu_task: "Start elevated at logon",
    menu_task_off: "Disable elevated autostart",
    task_warning: "DeskTram will start with administrator rights at every sign-in.\n\nThe app folder is writable by your account, so another program could replace DeskTram.exe and run it elevated. Prefer moving DeskTram to Program Files first.\n\nContinue?",
    task_failed: "Could not change elevated autostart. Run DeskTram as administrator and try again.",
    mode_switch: "Switch",
    mode_move: "Move",
    menu_about: "About",
    menu_exit: "Exit",
    about_title: "About",
    about_text: "DeskTram - move app windows between virtual desktops with a shortcut or by dragging a window to the top of the screen.",
    shortcuts: "Keyboard shortcuts:\n\n\
• Win+Ctrl+Left / Right\n\
   Switch between virtual desktops (Windows built-in)\n\n\
• Win+Shift+Left / Right\n\
   Move the current app to the next or previous desktop\n\n\
• Ctrl+Alt without dragging\n\
   Opens the picker (switch only)\n\n\
• Ctrl+Alt while dragging an app\n\
   Opens the picker to move the app with you\n\n\
────────────────────\n\n\
With the mouse:\n\n\
• Drag an app to the top of the screen\n\
   Opens the picker automatically\n\n\
• Move the mouse to the top edge\n\
   Opens the picker without dragging\n\n\
Note: in Arabic (RTL) the arrow direction is reversed (Left = next desktop).",
    tray_tip: "DeskTram - move windows between desktops",
    overlay_hint: "Drop the window on a desktop",
    unsupported_build: "Your Windows build is not supported by this version.",
    file_explorer: "File Explorer",
};

pub fn strings(lang: Lang) -> &'static Strings {
    match lang {
        Lang::Ar => &AR,
        Lang::En => &EN,
    }
}

/// يكتشف لغة واجهة ويندوز من LANGID (العربية = 0x01).
pub fn detect() -> Lang {
    let lang_id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() } as u32;
    if lang_id & 0x03FF == 0x01 {
        Lang::Ar
    } else {
        Lang::En
    }
}
