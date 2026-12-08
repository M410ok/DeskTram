//! تحليل سطر الأوامر.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Run,
    Install,
    Uninstall,
    StartupOn,
    StartupOff,
    Diagnose,
    /// يراقب بدء/انتهاء سحب النوافذ لعدة ثوانٍ (تشخيص).
    DragProbe,
    /// ينقل النافذة الأمامية إلى سطح المكتب المحدد (تشخيص).
    Move(i32),
    Settings,
    /// يفتح قائمة التراي عند مؤشر الفأرة (بديل لو الأيقونة مخفية).
    Menu,
    /// يعرض نافذة "عن الأداة" مع الاختصارات.
    About,
    /// يغيّر اختصار النقل في النسخة العاملة: 0=Win+Shift, 1=Ctrl+Alt, 2=Ctrl+Shift.
    Hotkey(i32),
    Help,
    Version,
}

impl Command {
    pub fn parse<I>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = String>,
    {
        let mut it = args.into_iter();
        let first = match it.next() {
            Some(arg) => arg,
            None => return Ok(Self::Run),
        };

        let command = match first.as_str() {
            "--run" | "--elevate" | "--elevated-startup" => Self::Run,
            "--install" => Self::Install,
            "--uninstall" => Self::Uninstall,
            "--diagnose" => Self::Diagnose,
            "--drag-probe" => Self::DragProbe,
            "--settings" => Self::Settings,
            "--menu" => Self::Menu,
            "--about" => Self::About,
            "--hotkey" => match it.next().as_deref() {
                Some("win+shift") => Self::Hotkey(0),
                Some("ctrl+alt") => Self::Hotkey(1),
                Some("ctrl+shift") => Self::Hotkey(2),
                _ => return Err("--hotkey يتطلب win+shift أو ctrl+alt أو ctrl+shift".to_string()),
            },
            "--help" | "-h" => Self::Help,
            "--version" | "-V" => Self::Version,
            "--move" => match it.next().and_then(|value| value.parse::<i32>().ok()) {
                Some(index) if index >= 0 => Self::Move(index),
                _ => return Err("--move يتطلب رقم سطح مكتب (0 أو أكثر)".to_string()),
            },
            "--startup" => match it.next().as_deref() {
                Some("on") => Self::StartupOn,
                Some("off") => Self::StartupOff,
                _ => return Err("--startup يتطلب on أو off".to_string()),
            },
            other => return Err(format!("خيار غير معروف: {other}")),
        };
        Ok(command)
    }
}

pub fn print_help() {
    println!(
        "DeskTram {}\n\n\
         الاستخدام:\n  \
         desktram                 تشغيل في الخلفية\n  \
         desktram --install       تسجيل التشغيل مع ويندوز + تشغيل\n  \
         desktram --uninstall     إزالة التشغيل التلقائي + إغلاق\n  \
         desktram --startup on    تفعيل التشغيل مع ويندوز\n  \
         desktram --startup off   إيقافه\n  \
         desktram --settings      فتح الإعدادات\n  \
         desktram --diagnose      فحص التوافق وطباعة النتائج\n  \
         desktram --drag-probe    مراقبة أحداث بدء/انتهاء سحب النوافذ\n  \
         desktram --move <n>      نقل النافذة الأمامية إلى سطح المكتب n\n  \
         desktram --hotkey <k>    تغيير الاختصار: win+shift | ctrl+alt | ctrl+shift\n  \
         desktram --version       الإصدار\n\n\
         Usage: run without arguments to start in the background.",
        env!("CARGO_PKG_VERSION")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, String> {
        Command::parse(args.iter().map(|value| value.to_string()))
    }

    #[test]
    fn no_args_runs() {
        assert_eq!(parse(&[]).unwrap(), Command::Run);
    }

    #[test]
    fn parses_startup_on() {
        assert_eq!(parse(&["--startup", "on"]).unwrap(), Command::StartupOn);
    }

    #[test]
    fn rejects_bad_startup() {
        assert!(parse(&["--startup", "maybe"]).is_err());
    }

    #[test]
    fn parses_move_index() {
        assert_eq!(parse(&["--move", "1"]).unwrap(), Command::Move(1));
    }

    #[test]
    fn rejects_bad_move() {
        assert!(parse(&["--move", "-1"]).is_err());
        assert!(parse(&["--move"]).is_err());
    }

    #[test]
    fn parses_hotkey_preset() {
        assert_eq!(
            parse(&["--hotkey", "ctrl+alt"]).unwrap(),
            Command::Hotkey(1)
        );
        assert!(parse(&["--hotkey", "nope"]).is_err());
    }

    #[test]
    fn parses_drag_probe() {
        assert_eq!(parse(&["--drag-probe"]).unwrap(), Command::DragProbe);
    }

    #[test]
    fn rejects_unknown() {
        assert!(parse(&["--nope"]).is_err());
    }
}
