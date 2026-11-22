//! تتبّع سحب النوافذ عبر `SetWinEventHook`.
//!
//! `EVENT_SYSTEM_MOVESIZESTART` و`EVENT_SYSTEM_MOVESIZEEND` يصلان لأي نافذة
//! تدخل حلقة النقل/التغيير، بدون حقن. الأحداث تُسلَّم عبر قناة، والاستدعاء
//! نفسه يعمل على خيط الرسائل الخاص بالمثبّت (OUTOFCONTEXT).

use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

pub const EVENT_MOVESIZESTART: u32 = 0x000A;
pub const EVENT_MOVESIZEEND: u32 = 0x000B;

/// `WINEVENT_OUTOFCONTEXT`
const WINEVENT_OUTOFCONTEXT: u32 = 0x0000;

static SENDER: OnceLock<Mutex<Option<Sender<DragEvent>>>> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragPhase {
    Start,
    End,
}

#[derive(Debug, Clone, Copy)]
pub struct DragEvent {
    /// مقبض النافذة كعدد صحيح حتى يعبر القناة بين الخيوط.
    pub hwnd: isize,
    pub phase: DragPhase,
}

/// جلسة سحب واحدة.
#[derive(Debug, Clone)]
pub struct DragSession {
    pub hwnd: HWND,
    /// مستطيل النافذة لحظة بدء السحب (قبل أي Snap/تكبير).
    pub start_rect: RECT,
    pub started_at: Instant,
}

impl DragSession {
    pub fn new(hwnd: HWND, start_rect: RECT) -> Self {
        Self {
            hwnd,
            start_rect,
            started_at: Instant::now(),
        }
    }

    pub fn elapsed_ms(&self) -> u128 {
        self.started_at.elapsed().as_millis()
    }
}

/// مثبّت الهوك. يعيش ما دام التطبيق يعمل.
pub struct MoveTracker {
    hook: HWINEVENTHOOK,
}

impl MoveTracker {
    /// يثبّت الهوك على خيط الاستدعاء الحالي (يجب أن يملك حلقة رسائل).
    pub fn install(tx: Sender<DragEvent>) -> Result<Self, String> {
        let slot = SENDER.get_or_init(|| Mutex::new(None));
        *slot
            .lock()
            .map_err(|_| "sender lock poisoned".to_string())? = Some(tx);

        let hook = unsafe {
            SetWinEventHook(
                EVENT_MOVESIZESTART,
                EVENT_MOVESIZEEND,
                None,
                Some(callback),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        };
        if hook.is_invalid() {
            return Err("SetWinEventHook failed".into());
        }
        Ok(Self { hook })
    }
}

impl Drop for MoveTracker {
    fn drop(&mut self) {
        unsafe {
            let _ = UnhookWinEvent(self.hook);
        }
    }
}

unsafe extern "system" fn callback(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if hwnd.0.is_null() {
        return;
    }
    let phase = match event {
        EVENT_MOVESIZESTART => DragPhase::Start,
        EVENT_MOVESIZEEND => DragPhase::End,
        _ => return,
    };
    if let Some(slot) = SENDER.get() {
        if let Ok(guard) = slot.lock() {
            if let Some(tx) = guard.as_ref() {
                let _ = tx.send(DragEvent {
                    hwnd: hwnd.0 as isize,
                    phase,
                });
            }
        }
    }
}

fn key_down(vk: i32) -> bool {
    (unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000) != 0
}

/// حالة `Win` و`Alt` الآن (لوضع التفعيل بالمعدّل).
pub fn win_alt_down() -> (bool, bool) {
    const VK_LWIN: i32 = 0x5B;
    const VK_RWIN: i32 = 0x5C;
    const VK_MENU: i32 = 0x12;
    let win = key_down(VK_LWIN) || key_down(VK_RWIN);
    (win, key_down(VK_MENU))
}

pub fn left_button_down() -> bool {
    key_down(VK_LBUTTON.0 as i32)
}

pub fn cursor_pos() -> (i32, i32) {
    let mut point = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut point);
    }
    (point.x, point.y)
}
