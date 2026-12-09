//! تحليل الاختصارات.
//!
//! الهوك نفسه يعيش في التطبيق (لأنه يحتاج نافذته ومعدّلاته)، وهنا فقط
//! التحويل من نص مثل `Win+Shift+Left` إلى `MOD_*` + `VK_*`.

pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;

pub const VK_LEFT: u32 = 0x25;
pub const VK_RIGHT: u32 = 0x27;

/// `ERROR_HOTKEY_ALREADY_REGISTERED` — يعني أن الاختصار محجوز في ويندوز.
pub const ERROR_HOTKEY_ALREADY_REGISTERED: u32 = 1409;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeySpec {
    pub modifiers: u32,
    pub vk: u32,
}

impl HotkeySpec {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut modifiers = 0u32;
        let mut key: Option<u32> = None;

        for part in text.split('+').map(str::trim) {
            if part.is_empty() {
                return Err(format!("اختصار غير صالح: {text}"));
            }
            match part.to_ascii_lowercase().as_str() {
                "win" => modifiers |= MOD_WIN,
                "ctrl" | "control" => modifiers |= MOD_CONTROL,
                "alt" => modifiers |= MOD_ALT,
                "shift" => modifiers |= MOD_SHIFT,
                other => {
                    if key.is_some() {
                        return Err(format!("أكثر من مفتاح في الاختصار: {text}"));
                    }
                    key = Some(parse_vk(other)?);
                }
            }
        }

        let vk = key.ok_or_else(|| format!("لا يوجد مفتاح في الاختصار: {text}"))?;
        if modifiers == 0 {
            return Err(format!("الاختصار يحتاج معدلًا واحدًا على الأقل: {text}"));
        }
        Ok(Self { modifiers, vk })
    }
}

/// الاسم القياسي للمفتاح، لعكس `parse_vk` عند إعادة كتابة النص.
pub fn key_label(vk: u32) -> Option<String> {
    if (b'A' as u32..=b'Z' as u32).contains(&vk) || (b'0' as u32..=b'9' as u32).contains(&vk) {
        return Some((vk as u8 as char).to_string());
    }
    let name = match vk {
        0x25 => "Left",
        0x26 => "Up",
        0x28 => "Down",
        0x27 => "Right",
        0x20 => "Space",
        0x09 => "Tab",
        0x70..=0x87 => return Some(format!("F{}", vk - 0x70 + 1)),
        _ => return None,
    };
    Some(name.to_string())
}

fn parse_vk(name: &str) -> Result<u32, String> {
    if name.chars().count() == 1 {
        let ch = name.chars().next().unwrap().to_ascii_uppercase();
        if ch.is_ascii_alphanumeric() {
            return Ok(ch as u32);
        }
    }
    let vk = match name {
        "left" => VK_LEFT,
        "up" => 0x26,
        "down" => 0x28,
        "right" => VK_RIGHT,
        "space" => 0x20,
        "tab" => 0x09,
        _ => {
            // shortcut: F12 is accepted but Windows reserves it for debuggers.
            if let Some(number) = name.strip_prefix('f') {
                if let Ok(n) = number.parse::<u32>() {
                    if (1..=24).contains(&n) {
                        return Ok(0x70 + n - 1);
                    }
                }
            }
            return Err(format!("مفتاح غير معروف: {name}"));
        }
    };
    Ok(vk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_win_shift_left() {
        let spec = HotkeySpec::parse("Win+Shift+Left").unwrap();
        assert_eq!(spec.modifiers, MOD_WIN | MOD_SHIFT);
        assert_eq!(spec.vk, VK_LEFT);
    }

    #[test]
    fn parses_ctrl_alt_digit() {
        let spec = HotkeySpec::parse("Ctrl+Alt+1").unwrap();
        assert_eq!(spec.modifiers, MOD_CONTROL | MOD_ALT);
        assert_eq!(spec.vk, b'1' as u32);
    }

    #[test]
    fn rejects_missing_modifier() {
        assert!(HotkeySpec::parse("Left").is_err());
    }

    #[test]
    fn rejects_two_keys() {
        assert!(HotkeySpec::parse("Win+A+B").is_err());
    }

    #[test]
    fn key_label_roundtrips_parse() {
        for text in [
            "A", "Z", "0", "9", "Left", "Right", "Up", "Down", "Space", "Tab", "F1", "F24",
        ] {
            let spec = HotkeySpec::parse(&format!("Ctrl+{text}")).expect("valid");
            let label = key_label(spec.vk).expect("label");
            let again = HotkeySpec::parse(&format!("Ctrl+{label}")).expect("reparse");
            assert_eq!(spec, again, "{text}");
        }
    }

    #[test]
    fn parses_function_keys() {
        assert_eq!(HotkeySpec::parse("Ctrl+F5").unwrap().vk, 0x74);
    }
}
