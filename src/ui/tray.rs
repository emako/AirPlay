use super::gdi::wide;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{GetClassLongPtrW, GCLP_HICONSM, HICON, WM_APP};

pub const WM_TRAY: u32 = WM_APP + 1;

pub fn add(hwnd: HWND, tip: &str) {
    let mut data = icon(hwnd, tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &data);
        let _ = Shell_NotifyIconW(NIM_MODIFY, &mut data);
    }
}

pub fn remove(hwnd: HWND) {
    let data = icon(hwnd, "");
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
    }
}

pub fn set_tip(hwnd: HWND, tip: &str) {
    let data = icon(hwnd, tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
    }
}

fn icon(hwnd: HWND, tip: &str) -> NOTIFYICONDATAW {
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        ..Default::default()
    };
    unsafe {
        data.hIcon = HICON(GetClassLongPtrW(hwnd, GCLP_HICONSM) as *mut _);
    }
    let w = wide(tip);
    for (i, c) in w.iter().take(127).enumerate() {
        data.szTip[i] = *c;
    }
    data
}
