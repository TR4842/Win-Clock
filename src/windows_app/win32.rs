#![allow(non_camel_case_types, non_snake_case, dead_code)]

use std::ffi::c_void;

pub type BOOL = i32;
pub type BYTE = u8;
pub type DWORD = u32;
pub type HANDLE = *mut c_void;
pub type HBITMAP = HANDLE;
pub type HBRUSH = HANDLE;
pub type HDC = HANDLE;
pub type HGDIOBJ = HANDLE;
pub type HICON = HANDLE;
pub type HINSTANCE = HANDLE;
pub type HMENU = HANDLE;
pub type HWND = HANDLE;
pub type HKEY = HANDLE;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type UINT = u32;
pub type WPARAM = usize;

pub const FALSE: BOOL = 0;
pub const TRUE: BOOL = 1;

pub const WM_CREATE: UINT = 0x0001;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETTINGCHANGE: UINT = 0x001A;
pub const WM_TIMECHANGE: UINT = 0x001E;
pub const WM_DISPLAYCHANGE: UINT = 0x007E;
pub const WM_NCCREATE: UINT = 0x0081;
pub const WM_NCDESTROY: UINT = 0x0082;
pub const WM_CONTEXTMENU: UINT = 0x007B;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_LBUTTONDBLCLK: UINT = 0x0203;
pub const WM_RBUTTONUP: UINT = 0x0205;
pub const WM_DPICHANGED: UINT = 0x02E0;
pub const WM_APP: UINT = 0x8000;
pub const WM_SETFONT: UINT = 0x0030;

pub const GWLP_USERDATA: i32 = -21;
pub const GWL_EXSTYLE: i32 = -20;

pub const WS_OVERLAPPED: DWORD = 0x0000_0000;
pub const WS_CHILD: DWORD = 0x4000_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_BORDER: DWORD = 0x0080_0000;
pub const WS_CAPTION: DWORD = 0x00C0_0000;
pub const WS_SYSMENU: DWORD = 0x0008_0000;
pub const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
pub const WS_TABSTOP: DWORD = 0x0001_0000;
pub const WS_POPUP: DWORD = 0x8000_0000;

pub const WS_EX_DLGMODALFRAME: DWORD = 0x0000_0001;
pub const WS_EX_TRANSPARENT: DWORD = 0x0000_0020;
pub const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
pub const WS_EX_APPWINDOW: DWORD = 0x0004_0000;
pub const WS_EX_LAYERED: DWORD = 0x0008_0000;
pub const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const SW_SHOWNOACTIVATE: i32 = 4;

pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOZORDER: UINT = 0x0004;
pub const SWP_NOACTIVATE: UINT = 0x0010;
pub const SWP_FRAMECHANGED: UINT = 0x0020;
pub const SWP_SHOWWINDOW: UINT = 0x0040;

pub const CS_HREDRAW: UINT = 0x0002;
pub const CS_VREDRAW: UINT = 0x0001;
pub const CS_DBLCLKS: UINT = 0x0008;

pub const IDI_APPLICATION: usize = 32_512;
pub const IDC_ARROW: usize = 32_512;
pub const DEFAULT_GUI_FONT: i32 = 17;

pub const TPM_RIGHTBUTTON: UINT = 0x0002;
pub const TPM_NONOTIFY: UINT = 0x0080;
pub const TPM_RETURNCMD: UINT = 0x0100;
pub const MF_STRING: UINT = 0x0000;
pub const MF_CHECKED: UINT = 0x0008;
pub const MF_SEPARATOR: UINT = 0x0800;

pub const BM_GETCHECK: UINT = 0x00F0;
pub const BM_SETCHECK: UINT = 0x00F1;
pub const BST_UNCHECKED: usize = 0;
pub const BST_CHECKED: usize = 1;

pub const CB_ADDSTRING: UINT = 0x0143;
pub const CB_GETCURSEL: UINT = 0x0147;
pub const CB_SETCURSEL: UINT = 0x014E;

pub const BS_PUSHBUTTON: DWORD = 0x0000_0000;
pub const BS_AUTOCHECKBOX: DWORD = 0x0000_0003;
pub const BS_GROUPBOX: DWORD = 0x0000_0007;
pub const BS_DEFPUSHBUTTON: DWORD = 0x0000_0001;
pub const ES_LEFT: DWORD = 0x0000_0000;
pub const ES_AUTOHSCROLL: DWORD = 0x0000_0080;
pub const SS_LEFT: DWORD = 0x0000_0000;
pub const CBS_DROPDOWNLIST: DWORD = 0x0000_0003;
pub const CBS_HASSTRINGS: DWORD = 0x0000_0200;
pub const WS_VSCROLL: DWORD = 0x0020_0000;

pub const MB_OK: UINT = 0x0000;
pub const MB_ICONERROR: UINT = 0x0010;
pub const MB_ICONINFORMATION: UINT = 0x0040;
pub const MB_ICONWARNING: UINT = 0x0030;

pub const MONITOR_DEFAULTTOPRIMARY: DWORD = 0x0000_0001;
pub const DIB_RGB_COLORS: UINT = 0;
pub const BI_RGB: DWORD = 0;
pub const AC_SRC_OVER: BYTE = 0;
pub const AC_SRC_ALPHA: BYTE = 1;
pub const ULW_ALPHA: DWORD = 2;

pub const ERROR_ALREADY_EXISTS: DWORD = 183;
pub const ERROR_FILE_NOT_FOUND: i32 = 2;
pub const ERROR_PATH_NOT_FOUND: i32 = 3;
pub const ERROR_CLASS_ALREADY_EXISTS: DWORD = 1410;
pub const KEY_SET_VALUE: DWORD = 0x0002;
pub const REG_SZ: DWORD = 1;

pub const NIM_ADD: DWORD = 0x0000;
pub const NIM_MODIFY: DWORD = 0x0001;
pub const NIM_DELETE: DWORD = 0x0002;
pub const NIF_MESSAGE: DWORD = 0x0001;
pub const NIF_ICON: DWORD = 0x0002;
pub const NIF_TIP: DWORD = 0x0004;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HANDLE,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct CREATESTRUCTW {
    pub lpCreateParams: *mut c_void,
    pub hInstance: HINSTANCE,
    pub hMenu: HMENU,
    pub hwndParent: HWND,
    pub cy: i32,
    pub cx: i32,
    pub y: i32,
    pub x: i32,
    pub style: i32,
    pub lpszName: *const u16,
    pub lpszClass: *const u16,
    pub dwExStyle: DWORD,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
    pub lPrivate: DWORD,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [BYTE; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SYSTEMTIME {
    pub wYear: u16,
    pub wMonth: u16,
    pub wDayOfWeek: u16,
    pub wDay: u16,
    pub wHour: u16,
    pub wMinute: u16,
    pub wSecond: u16,
    pub wMilliseconds: u16,
}

#[repr(C)]
pub struct MONITORINFO {
    pub cbSize: DWORD,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: DWORD,
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}

#[repr(C)]
pub struct RGBQUAD {
    pub rgbBlue: BYTE,
    pub rgbGreen: BYTE,
    pub rgbRed: BYTE,
    pub rgbReserved: BYTE,
}

#[repr(C)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [RGBQUAD; 1],
}

#[repr(C)]
pub struct BLENDFUNCTION {
    pub BlendOp: BYTE,
    pub BlendFlags: BYTE,
    pub SourceConstantAlpha: BYTE,
    pub AlphaFormat: BYTE,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [u16; 256],
    pub uTimeoutOrVersion: UINT,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: DWORD,
    pub guidItem: [u8; 16],
    pub hBalloonIcon: HICON,
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(module_name: *const u16) -> HINSTANCE;
    pub fn GetLastError() -> DWORD;
    pub fn GetLocalTime(system_time: *mut SYSTEMTIME);
    pub fn GetDateFormatEx(
        locale_name: *const u16,
        flags: DWORD,
        date: *const SYSTEMTIME,
        format: *const u16,
        date_string: *mut u16,
        count: i32,
        calendar: *const u16,
    ) -> i32;
    pub fn GetTimeFormatEx(
        locale_name: *const u16,
        flags: DWORD,
        time: *const SYSTEMTIME,
        format: *const u16,
        time_string: *mut u16,
        count: i32,
    ) -> i32;
    pub fn CreateMutexW(
        attributes: *mut c_void,
        initial_owner: BOOL,
        name: *const u16,
    ) -> HANDLE;
    pub fn CloseHandle(handle: HANDLE) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(window_class: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        extended_style: DWORD,
        class_name: *const u16,
        window_name: *const u16,
        style: DWORD,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        parameter: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hwnd: HWND, message: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn ShowWindow(hwnd: HWND, command: i32) -> BOOL;
    pub fn UpdateWindow(hwnd: HWND) -> BOOL;
    pub fn IsWindow(hwnd: HWND) -> BOOL;
    pub fn IsWindowVisible(hwnd: HWND) -> BOOL;
    pub fn SetWindowPos(
        hwnd: HWND,
        insert_after: HWND,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: UINT,
    ) -> BOOL;
    pub fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    pub fn SetWindowLongPtrW(hwnd: HWND, index: i32, value: isize) -> isize;
    pub fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn SetProcessDPIAware() -> BOOL;
    pub fn BeginPaint(hwnd: HWND, paint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hwnd: HWND, paint: *const PAINTSTRUCT) -> BOOL;
    pub fn GetMessageW(message: *mut MSG, hwnd: HWND, min: UINT, max: UINT) -> BOOL;
    pub fn TranslateMessage(message: *const MSG) -> BOOL;
    pub fn DispatchMessageW(message: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(exit_code: i32);
    pub fn SetTimer(
        hwnd: HWND,
        timer_id: usize,
        elapse: UINT,
        callback: Option<unsafe extern "system" fn(HWND, UINT, usize, DWORD)>,
    ) -> usize;
    pub fn KillTimer(hwnd: HWND, timer_id: usize) -> BOOL;
    pub fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, kind: UINT) -> i32;
    pub fn RegisterWindowMessageW(message: *const u16) -> UINT;
    pub fn GetCursorPos(point: *mut POINT) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(menu: HMENU, flags: UINT, item: usize, text: *const u16) -> BOOL;
    pub fn TrackPopupMenu(
        menu: HMENU,
        flags: UINT,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: HWND,
        rect: *const RECT,
    ) -> UINT;
    pub fn DestroyMenu(menu: HMENU) -> BOOL;
    pub fn LoadIconW(instance: HINSTANCE, name: *const u16) -> HICON;
    pub fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HANDLE;
    pub fn GetDlgItem(hwnd: HWND, id: i32) -> HWND;
    pub fn SendMessageW(hwnd: HWND, message: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    pub fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    pub fn GetWindowTextW(hwnd: HWND, text: *mut u16, count: i32) -> i32;
    pub fn SetWindowTextW(hwnd: HWND, text: *const u16) -> BOOL;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn GetDC(hwnd: HWND) -> HDC;
    pub fn ReleaseDC(hwnd: HWND, dc: HDC) -> i32;
    pub fn MonitorFromWindow(hwnd: HWND, flags: DWORD) -> HANDLE;
    pub fn GetMonitorInfoW(monitor: HANDLE, info: *mut MONITORINFO) -> BOOL;
    pub fn CharUpperBuffW(text: *mut u16, count: DWORD) -> DWORD;
}

#[cfg(target_pointer_width = "32")]
#[link(name = "user32")]
extern "system" {
    #[link_name = "GetWindowLongW"]
    pub fn GetWindowLongPtrW32(hwnd: HWND, index: i32) -> i32;
    #[link_name = "SetWindowLongW"]
    pub fn SetWindowLongPtrW32(hwnd: HWND, index: i32, value: i32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: HDC) -> HDC;
    pub fn DeleteDC(dc: HDC) -> BOOL;
    pub fn CreateDIBSection(
        dc: HDC,
        bitmap_info: *const BITMAPINFO,
        usage: UINT,
        bits: *mut *mut c_void,
        section: HANDLE,
        offset: DWORD,
    ) -> HBITMAP;
    pub fn SelectObject(dc: HDC, object: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(object: HGDIOBJ) -> BOOL;
    pub fn GetStockObject(object: i32) -> HGDIOBJ;
}

#[link(name = "user32")]
extern "system" {
    pub fn UpdateLayeredWindow(
        hwnd: HWND,
        destination_dc: HDC,
        destination_point: *const POINT,
        size: *const POINT,
        source_dc: HDC,
        source_point: *const POINT,
        color_key: DWORD,
        blend: *const BLENDFUNCTION,
        flags: DWORD,
    ) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(message: DWORD, data: *const NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegCreateKeyExW(
        key: HKEY,
        sub_key: *const u16,
        reserved: DWORD,
        class_name: *mut u16,
        options: DWORD,
        desired_access: DWORD,
        security_attributes: *mut c_void,
        result: *mut HKEY,
        disposition: *mut DWORD,
    ) -> i32;
    pub fn RegOpenKeyExW(
        key: HKEY,
        sub_key: *const u16,
        options: DWORD,
        desired_access: DWORD,
        result: *mut HKEY,
    ) -> i32;
    pub fn RegSetValueExW(
        key: HKEY,
        value_name: *const u16,
        reserved: DWORD,
        value_type: DWORD,
        data: *const BYTE,
        data_size: DWORD,
    ) -> i32;
    pub fn RegDeleteValueW(key: HKEY, value_name: *const u16) -> i32;
    pub fn RegCloseKey(key: HKEY) -> i32;
}

#[cfg(target_pointer_width = "64")]
pub unsafe fn get_window_long_ptr(hwnd: HWND, index: i32) -> isize {
    GetWindowLongPtrW(hwnd, index)
}

#[cfg(target_pointer_width = "32")]
pub unsafe fn get_window_long_ptr(hwnd: HWND, index: i32) -> isize {
    GetWindowLongPtrW32(hwnd, index) as isize
}

#[cfg(target_pointer_width = "64")]
pub unsafe fn set_window_long_ptr(hwnd: HWND, index: i32, value: isize) -> isize {
    SetWindowLongPtrW(hwnd, index, value)
}

#[cfg(target_pointer_width = "32")]
pub unsafe fn set_window_long_ptr(hwnd: HWND, index: i32, value: isize) -> isize {
    SetWindowLongPtrW32(hwnd, index, value as i32) as isize
}
