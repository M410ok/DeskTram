//! تتبّع سحب النوافذ عبر `SetWinEventHook`.
//!
//! `EVENT_SYSTEM_MOVESIZESTART` و`EVENT_SYSTEM_MOVESIZEEND` يصلان لأي نافذة
//! تدخل حلقة النقل/التغيير، بدون حقن. الأحداث تُسلَّم عبر قناة، والاستدعاء
//! نفسه يعمل على خيط الرسائل الخاص بالمثبّت (OUTOFCONTEXT).

use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};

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
