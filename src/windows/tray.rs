//! Notification area icon and its callback message.
use super::wide;
use std::{
    mem::{size_of, zeroed},
    ptr::null,
};
use windows_sys::Win32::{
    Foundation::HWND,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Shell::*, WindowsAndMessaging::*},
};

pub(super) const TRAY: u32 = WM_APP + 41;

pub(super) fn icon() -> HICON {
    unsafe {
        LoadIconW(
            GetModuleHandleW(null()),
            std::ptr::without_provenance::<u16>(1),
        )
    }
}
fn tray_info(h: HWND) -> NOTIFYICONDATAW {
    let mut v: NOTIFYICONDATAW = unsafe { zeroed() };
    v.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    v.hWnd = h;
    v.uID = 31;
    v.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
    v.hIcon = icon();
    v.uCallbackMessage = TRAY;
    let text = wide("アリス　星時計のおさんぽ\nクリックでメニュー");
    v.szTip[..text.len()].copy_from_slice(&text);
    v
}
pub(super) fn create(h: HWND) -> bool {
    let mut v = tray_info(h);
    unsafe {
        if Shell_NotifyIconW(NIM_ADD, &v) == 0 {
            return false;
        }
        v.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        Shell_NotifyIconW(NIM_SETVERSION, &v);
        true
    }
}

pub(super) fn remove(h: HWND) {
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &tray_info(h));
    }
}
