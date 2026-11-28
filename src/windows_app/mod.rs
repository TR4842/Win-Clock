mod render;
mod win32;

use crate::config::{Config, DateFormat, FontChoice, HorizontalAlign};
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use win32::*;

#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;

const WIDGET_CLASS: &str = "WinClockWidgetWindow";
const SETTINGS_CLASS: &str = "WinClockSettingsWindow";
const TIMER_CLOCK: usize = 1;
const TRAY_ICON_ID: UINT = 1;
const TRAY_CALLBACK: UINT = WM_APP + 11;

const MENU_SHOW_HIDE: UINT = 1001;
const MENU_SETTINGS: UINT = 1002;
const MENU_AUTO_START: UINT = 1003;
const MENU_START_HIDDEN: UINT = 1004;
const MENU_HIDE_TASKBAR: UINT = 1005;
const MENU_ABOUT: UINT = 1006;
const MENU_EXIT: UINT = 1007;

const ID_SHOW_WEEKDAY: i32 = 110;
const ID_SHOW_DATE: i32 = 111;
const ID_SHOW_TIME: i32 = 112;
const ID_24_HOUR: i32 = 113;
const ID_SECONDS: i32 = 114;
const ID_CLICK_THROUGH: i32 = 115;
const ID_HIDE_TASKBAR: i32 = 116;
const ID_AUTO_START: i32 = 117;
const ID_START_HIDDEN: i32 = 118;
const ID_FONT: i32 = 210;
const ID_FONT_SIZE: i32 = 211;
const ID_DATE_FORMAT: i32 = 212;
const ID_COLOR: i32 = 213;
const ID_OPACITY: i32 = 214;
const ID_ALIGNMENT: i32 = 215;
const ID_VERTICAL_POSITION: i32 = 216;
const ID_X_OFFSET: i32 = 217;
const ID_Y_OFFSET: i32 = 218;
const ID_SAVE: i32 = 310;
const ID_CANCEL: i32 = 311;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE_NAME: &str = "WinClock";
const HKEY_CURRENT_USER: HKEY = -2_147_483_647isize as HKEY;

struct AppState {
    instance: HINSTANCE,
    widget: HWND,
    settings: HWND,
    config: Config,
    config_path: PathBuf,
    tray_icon: HICON,
    taskbar_created_message: UINT,
    gdiplus_token: usize,
}

pub fn run() {
    unsafe { run_inner() }
}

unsafe fn run_inner() {
    SetProcessDPIAware();

    let mutex_name = wide("Local\\WinClockWidget.Singleton");
    let mutex = CreateMutexW(null_mut(), TRUE, mutex_name.as_ptr());
    if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
        if !mutex.is_null() {
            CloseHandle(mutex);
        }
        return;
    }

    let instance = GetModuleHandleW(null());
    let token = match render::startup() {
        Ok(token) => token,
        Err(status) => {
            show_message(
                null_mut(),
                "Win Clock could not start",
                &format!("Windows GDI+ could not be initialized (error {status})."),
                MB_OK | MB_ICONERROR,
            );
            CloseHandle(mutex);
            return;
        }
    };

    let config_path = config_file_path();
    let config = load_config(&config_path);
    let taskbar_created_message = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
    let mut app = AppState {
        instance,
        widget: null_mut(),
        settings: null_mut(),
        config,
        config_path,
        tray_icon: LoadIconW(null_mut(), IDI_APPLICATION as usize as *const u16),
        taskbar_created_message,
        gdiplus_token: token,
    };

    if !register_window_classes(instance) {
        show_message(
            null_mut(),
            "Win Clock could not start",
            "Windows could not register the widget window classes.",
            MB_OK | MB_ICONERROR,
        );
        render::shutdown(token);
        CloseHandle(mutex);
        return;
    }

    let widget_class = wide(WIDGET_CLASS);
    let widget_title = wide("Win Clock");
    let app_ptr = &mut app as *mut AppState;
    let widget = CreateWindowExW(
        widget_ex_style(&app.config),
        widget_class.as_ptr(),
        widget_title.as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        instance,
        app_ptr.cast::<c_void>(),
    );
    if widget.is_null() {
        show_message(
            null_mut(),
            "Win Clock could not start",
            "Windows could not create the desktop clock window.",
            MB_OK | MB_ICONERROR,
        );
        render::shutdown(token);
        CloseHandle(mutex);
        return;
    }
    app.widget = widget;

    let _ = add_tray_icon(&app);
    if app.config.auto_start {
        if let Err(error) = sync_auto_start(&app.config) {
            show_message(
                app.widget,
                "Startup setting could not be applied",
                &error,
                MB_OK | MB_ICONWARNING,
            );
        }
    }
    if !app.config_path.exists() {
        let _ = save_config(&app.config_path, &app.config);
    }

    let startup_launch = std::env::args_os().any(|arg| arg.to_string_lossy().as_ref() == "--startup");
    if startup_launch && app.config.start_hidden {
        hide_clock(&app);
    } else {
        show_clock(&app);
    }

    let mut message: MSG = zeroed();
    loop {
        let result = GetMessageW(&mut message, null_mut(), 0, 0);
        if result <= 0 {
            break;
        }
        TranslateMessage(&message);
        DispatchMessageW(&message);
    }

    if !app.settings.is_null() && IsWindow(app.settings) != FALSE {
        DestroyWindow(app.settings);
    }
    if !app.widget.is_null() && IsWindow(app.widget) != FALSE {
        DestroyWindow(app.widget);
    }
    render::shutdown(app.gdiplus_token);
    CloseHandle(mutex);
}

unsafe fn register_window_classes(instance: HINSTANCE) -> bool {
    let icon = LoadIconW(null_mut(), IDI_APPLICATION as usize as *const u16);
    let cursor = LoadCursorW(null_mut(), IDC_ARROW as usize as *const u16);

    let widget_name = wide(WIDGET_CLASS);
    let widget_class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as UINT,
        style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
        lpfnWndProc: Some(widget_window_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: icon,
        hCursor: cursor,
        hbrBackground: null_mut(),
        lpszMenuName: null(),
        lpszClassName: widget_name.as_ptr(),
        hIconSm: icon,
    };
    if RegisterClassExW(&widget_class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
        return false;
    }

    let settings_name = wide(SETTINGS_CLASS);
    let settings_class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as UINT,
        style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
        lpfnWndProc: Some(settings_window_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: icon,
        hCursor: cursor,
        hbrBackground: null_mut(),
        lpszMenuName: null(),
        lpszClassName: settings_name.as_ptr(),
        hIconSm: icon,
    };
    RegisterClassExW(&settings_class) != 0 || GetLastError() == ERROR_CLASS_ALREADY_EXISTS
}

unsafe extern "system" fn widget_window_proc(
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = lparam as *const CREATESTRUCTW;
        if !create.is_null() {
            let app = (*create).lpCreateParams.cast::<AppState>();
            if !app.is_null() {
                set_window_long_ptr(hwnd, GWLP_USERDATA, app as isize);
                (*app).widget = hwnd;
            }
        }
        return TRUE as LRESULT;
    }

    let app = get_app(hwnd);
    if app.is_null() {
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }

    if (*app).taskbar_created_message != 0 && message == (*app).taskbar_created_message {
        add_tray_icon(&*app);
        return 0;
    }

    match message {
        WM_TIMER if wparam == TIMER_CLOCK => {
            if IsWindowVisible(hwnd) != FALSE {
                render::paint_widget(hwnd, &(*app).config);
                schedule_clock_timer(&*app);
            }
            0
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_TIMECHANGE | WM_DPICHANGED => {
            if IsWindowVisible(hwnd) != FALSE {
                render::paint_widget(hwnd, &(*app).config);
                schedule_clock_timer(&*app);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut paint: PAINTSTRUCT = zeroed();
            BeginPaint(hwnd, &mut paint);
            EndPaint(hwnd, &paint);
            0
        }
        WM_CLOSE => {
            hide_clock(&*app);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_CLOCK);
            remove_tray_icon(&*app);
            PostQuitMessage(0);
            0
        }
        WM_NCDESTROY => {
            set_window_long_ptr(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_CONTEXTMENU | WM_RBUTTONUP if !(*app).config.click_through => {
            show_tray_menu(&mut *app);
            0
        }
        WM_LBUTTONDBLCLK if !(*app).config.click_through => {
            open_settings(&mut *app);
            0
        }
        _ if message == TRAY_CALLBACK => {
            match lparam as UINT {
                WM_LBUTTONUP => toggle_clock(&*app),
                WM_RBUTTONUP | WM_CONTEXTMENU => show_tray_menu(&mut *app),
                WM_LBUTTONDBLCLK => open_settings(&mut *app),
                _ => {}
            }
            0
        }
        WM_COMMAND => {
            handle_menu_command(&mut *app, (wparam & 0xFFFF) as UINT);
            0
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe extern "system" fn settings_window_proc(
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = lparam as *const CREATESTRUCTW;
        if !create.is_null() {
            let app = (*create).lpCreateParams.cast::<AppState>();
            if !app.is_null() {
                set_window_long_ptr(hwnd, GWLP_USERDATA, app as isize);
                (*app).settings = hwnd;
            }
        }
        return TRUE as LRESULT;
    }

    let app = get_app(hwnd);
    if app.is_null() {
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }

    match message {
        WM_CREATE => {
            create_settings_controls(hwnd, &*app);
            0
        }
        WM_COMMAND => {
            match (wparam & 0xFFFF) as i32 {
                ID_SAVE => save_settings(hwnd, &mut *app),
                ID_CANCEL => {
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            if (*app).settings == hwnd {
                (*app).settings = null_mut();
            }
            0
        }
        WM_NCDESTROY => {
            set_window_long_ptr(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn get_app(hwnd: HWND) -> *mut AppState {
    get_window_long_ptr(hwnd, GWLP_USERDATA) as *mut AppState
}

unsafe fn widget_ex_style(config: &Config) -> DWORD {
    let mut style = WS_EX_LAYERED | WS_EX_NOACTIVATE;
    if config.click_through {
        style |= WS_EX_TRANSPARENT;
    }
    if config.hide_from_taskbar {
        style |= WS_EX_TOOLWINDOW;
    } else {
        style |= WS_EX_APPWINDOW;
    }
    style
}

unsafe fn apply_widget_styles(app: &AppState) {
    if app.widget.is_null() || IsWindow(app.widget) == FALSE {
        return;
    }
    set_window_long_ptr(
        app.widget,
        GWL_EXSTYLE,
        widget_ex_style(&app.config) as isize,
    );
    SetWindowPos(
        app.widget,
        null_mut(),
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
    );
}

unsafe fn show_clock(app: &AppState) {
    if app.widget.is_null() || IsWindow(app.widget) == FALSE {
        return;
    }
    render::paint_widget(app.widget, &app.config);
    ShowWindow(app.widget, SW_SHOWNOACTIVATE);
    schedule_clock_timer(app);
}

unsafe fn hide_clock(app: &AppState) {
    if app.widget.is_null() || IsWindow(app.widget) == FALSE {
        return;
    }
    KillTimer(app.widget, TIMER_CLOCK);
    ShowWindow(app.widget, SW_HIDE);
}

unsafe fn toggle_clock(app: &AppState) {
    if IsWindowVisible(app.widget) != FALSE {
        hide_clock(app);
    } else {
        show_clock(app);
    }
}

unsafe fn schedule_clock_timer(app: &AppState) {
    if app.widget.is_null() || IsWindowVisible(app.widget) == FALSE {
        return;
    }
    KillTimer(app.widget, TIMER_CLOCK);
    if !app.config.show_weekday && !app.config.show_date && !app.config.show_time {
        return;
    }

    let now = {
        let mut time: SYSTEMTIME = zeroed();
        GetLocalTime(&mut time);
        time
    };
    let delay = if app.config.show_time && app.config.show_seconds {
        1_000u32.saturating_sub(u32::from(now.wMilliseconds)).max(100)
    } else if app.config.show_time {
        60_000u32
            .saturating_sub(u32::from(now.wSecond) * 1_000 + u32::from(now.wMilliseconds))
            .max(100)
    } else {
        let elapsed_today = (((u32::from(now.wHour) * 60 + u32::from(now.wMinute)) * 60
            + u32::from(now.wSecond))
            * 1_000)
            + u32::from(now.wMilliseconds);
        86_400_000u32.saturating_sub(elapsed_today).max(100)
    };
    SetTimer(app.widget, TIMER_CLOCK, delay, None);
}

unsafe fn add_tray_icon(app: &AppState) -> bool {
    if app.widget.is_null() {
        return false;
    }
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
    data.hWnd = app.widget;
    data.uID = TRAY_ICON_ID;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = TRAY_CALLBACK;
    data.hIcon = app.tray_icon;
    let tip = wide("Win Clock - right-click for options");
    let copy_length = tip.len().min(data.szTip.len());
    data.szTip[..copy_length].copy_from_slice(&tip[..copy_length]);
    Shell_NotifyIconW(NIM_ADD, &data) != FALSE
}

unsafe fn remove_tray_icon(app: &AppState) {
    if app.widget.is_null() {
        return;
    }
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
    data.hWnd = app.widget;
    data.uID = TRAY_ICON_ID;
    Shell_NotifyIconW(NIM_DELETE, &data);
}

unsafe fn show_tray_menu(app: &mut AppState) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    let visible = IsWindowVisible(app.widget) != FALSE;
    append_menu_item(
        menu,
        if visible { "Hide clock" } else { "Show clock" },
        MENU_SHOW_HIDE,
        false,
    );
    append_menu_item(menu, "Settings...", MENU_SETTINGS, false);
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    append_menu_item(
        menu,
        "Start with Windows",
        MENU_AUTO_START,
        app.config.auto_start,
    );
    append_menu_item(
        menu,
        "Start hidden at login",
        MENU_START_HIDDEN,
        app.config.start_hidden,
    );
    append_menu_item(
        menu,
        "Hide widget from taskbar",
        MENU_HIDE_TASKBAR,
        app.config.hide_from_taskbar,
    );
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    append_menu_item(menu, "About Win Clock", MENU_ABOUT, false);
    append_menu_item(menu, "Quit", MENU_EXIT, false);

    let mut point: POINT = zeroed();
    GetCursorPos(&mut point);
    SetForegroundWindow(app.widget);
    let command = TrackPopupMenu(
        menu,
        TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
        point.x,
        point.y,
        0,
        app.widget,
        null(),
    );
    DestroyMenu(menu);
    if command != 0 {
        handle_menu_command(app, command);
    }
}

unsafe fn append_menu_item(menu: HMENU, text: &str, id: UINT, checked: bool) {
    let label = wide(text);
    let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
    AppendMenuW(menu, flags, id as usize, label.as_ptr());
}

unsafe fn handle_menu_command(app: &mut AppState, command: UINT) {
    match command {
        MENU_SHOW_HIDE => toggle_clock(app),
        MENU_SETTINGS => open_settings(app),
        MENU_AUTO_START => {
            let mut next = app.config.clone();
            next.auto_start = !next.auto_start;
            let owner = app.widget;
            commit_config(app, next, owner);
        }
        MENU_START_HIDDEN => {
            let mut next = app.config.clone();
            next.start_hidden = !next.start_hidden;
            let owner = app.widget;
            commit_config(app, next, owner);
        }
        MENU_HIDE_TASKBAR => {
            let mut next = app.config.clone();
            next.hide_from_taskbar = !next.hide_from_taskbar;
            let owner = app.widget;
            commit_config(app, next, owner);
        }
        MENU_ABOUT => show_message(
            app.widget,
            "About Win Clock",
            "Win Clock is a tiny native Windows desktop clock.\n\
             It uses the Windows desktop APIs directly, updates only when needed,\n\
             and stores its settings in your user profile.",
            MB_OK | MB_ICONINFORMATION,
        ),
        MENU_EXIT => {
            if !app.settings.is_null() && IsWindow(app.settings) != FALSE {
                DestroyWindow(app.settings);
            }
            if !app.widget.is_null() && IsWindow(app.widget) != FALSE {
                DestroyWindow(app.widget);
            } else {
                PostQuitMessage(0);
            }
        }
        _ => {}
    }
}

unsafe fn open_settings(app: &mut AppState) {
    if !app.settings.is_null() && IsWindow(app.settings) != FALSE {
        ShowWindow(app.settings, SW_SHOW);
        SetForegroundWindow(app.settings);
        SetFocus(app.settings);
        return;
    }

    let class_name = wide(SETTINGS_CLASS);
    let title = wide("Win Clock - Settings");
    let hwnd = CreateWindowExW(
        WS_EX_DLGMODALFRAME,
        class_name.as_ptr(),
        title.as_ptr(),
        WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
        0x8000_0000u32 as i32,
        0x8000_0000u32 as i32,
        620,
        620,
        app.widget,
        null_mut(),
        app.instance,
        (app as *mut AppState).cast::<c_void>(),
    );
    if hwnd.is_null() {
        show_message(
            app.widget,
            "Settings could not open",
            "Windows could not create the settings window.",
            MB_OK | MB_ICONERROR,
        );
        return;
    }
    app.settings = hwnd;
    ShowWindow(hwnd, SW_SHOW);
    UpdateWindow(hwnd);
    SetForegroundWindow(hwnd);
    SetFocus(hwnd);
}

unsafe fn create_settings_controls(hwnd: HWND, app: &AppState) {
    create_control(
        hwnd,
        "BUTTON",
        "Display",
        WS_CHILD | WS_VISIBLE | BS_GROUPBOX,
        0,
        14,
        12,
        574,
        134,
        0,
    );
    create_checkbox(hwnd, "Show weekday", ID_SHOW_WEEKDAY, 32, 39, app.config.show_weekday);
    create_checkbox(hwnd, "Show date", ID_SHOW_DATE, 208, 39, app.config.show_date);
    create_checkbox(hwnd, "Show time", ID_SHOW_TIME, 384, 39, app.config.show_time);
    create_checkbox(hwnd, "24-hour time", ID_24_HOUR, 32, 69, app.config.use_24_hour_time);
    create_checkbox(hwnd, "Show seconds", ID_SECONDS, 208, 69, app.config.show_seconds);
    create_checkbox(hwnd, "Click-through", ID_CLICK_THROUGH, 384, 69, app.config.click_through);
    create_checkbox(
        hwnd,
        "Hide from taskbar",
        ID_HIDE_TASKBAR,
        32,
        99,
        app.config.hide_from_taskbar,
    );
    create_checkbox(hwnd, "Start with Windows", ID_AUTO_START, 208, 99, app.config.auto_start);
    create_checkbox(
        hwnd,
        "Start hidden at login",
        ID_START_HIDDEN,
        384,
        99,
        app.config.start_hidden,
    );

    create_control(
        hwnd,
        "BUTTON",
        "Appearance",
        WS_CHILD | WS_VISIBLE | BS_GROUPBOX,
        0,
        14,
        156,
        574,
        176,
        0,
    );
    create_label(hwnd, "Font", 32, 183, 60, 22);
    let font_combo = create_control(
        hwnd,
        "COMBOBOX",
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | CBS_DROPDOWNLIST | CBS_HASSTRINGS | WS_VSCROLL,
        0,
        94,
        179,
        180,
        180,
        ID_FONT,
    );
    for (index, font) in FontChoice::ALL.iter().enumerate() {
        add_combo_item(font_combo, font.label());
        if *font == app.config.font {
            SendMessageW(font_combo, CB_SETCURSEL, index, 0);
        }
    }
    create_label(hwnd, "Font size", 308, 183, 78, 22);
    create_edit(hwnd, ID_FONT_SIZE, &app.config.font_size.to_string(), 389, 179, 68, 24);

    create_label(hwnd, "Date format", 32, 219, 76, 22);
    let date_combo = create_control(
        hwnd,
        "COMBOBOX",
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | CBS_DROPDOWNLIST | CBS_HASSTRINGS | WS_VSCROLL,
        0,
        110,
        215,
        215,
        170,
        ID_DATE_FORMAT,
    );
    for (index, date_format) in DateFormat::ALL.iter().enumerate() {
        let label = match date_format {
            DateFormat::Long => "Long (28 November, 2026)",
            DateFormat::Short => "Short (28 Nov 2026)",
            DateFormat::Iso => "ISO (2026-11-28)",
        };
        add_combo_item(date_combo, label);
        if *date_format == app.config.date_format {
            SendMessageW(date_combo, CB_SETCURSEL, index, 0);
        }
    }
    create_label(hwnd, "Text color", 338, 219, 78, 22);
    create_edit(
        hwnd,
        ID_COLOR,
        &format!("#{:06X}", app.config.color & 0x00FF_FFFF),
        417,
        215,
        92,
        24,
    );

    create_label(hwnd, "Opacity %", 32, 255, 76, 22);
    create_edit(hwnd, ID_OPACITY, &app.config.opacity.to_string(), 110, 251, 54, 24);
    create_label(hwnd, "Alignment", 205, 255, 66, 22);
    let align_combo = create_control(
        hwnd,
        "COMBOBOX",
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | CBS_DROPDOWNLIST | CBS_HASSTRINGS,
        0,
        271,
        251,
        118,
        110,
        ID_ALIGNMENT,
    );
    for (index, align) in HorizontalAlign::ALL.iter().enumerate() {
        add_combo_item(align_combo, align.label());
        if *align == app.config.horizontal_align {
            SendMessageW(align_combo, CB_SETCURSEL, index, 0);
        }
    }
    create_label(hwnd, "Tip: use a color such as #FFFFFF", 404, 255, 172, 22);

    create_control(
        hwnd,
        "BUTTON",
        "Position",
        WS_CHILD | WS_VISIBLE | BS_GROUPBOX,
        0,
        14,
        344,
        574,
        112,
        0,
    );
    create_label(hwnd, "Vertical position (%)", 32, 372, 145, 22);
    create_edit(
        hwnd,
        ID_VERTICAL_POSITION,
        &app.config.vertical_position.to_string(),
        180,
        368,
        56,
        24,
    );
    create_label(hwnd, "Horizontal offset (px)", 286, 372, 142, 22);
    create_edit(
        hwnd,
        ID_X_OFFSET,
        &app.config.x_offset.to_string(),
        430,
        368,
        72,
        24,
    );
    create_label(hwnd, "Vertical offset (px)", 32, 408, 145, 22);
    create_edit(
        hwnd,
        ID_Y_OFFSET,
        &app.config.y_offset.to_string(),
        180,
        404,
        56,
        24,
    );
    create_label(hwnd, "0% is top, 100% is bottom", 286, 408, 220, 22);

    create_label(
        hwnd,
        "The clock passes clicks through by default. Use its tray icon for settings.",
        24,
        474,
        560,
        24,
    );
    create_label(
        hwnd,
        "Settings are saved under %APPDATA%\\Win-Clock.",
        24,
        498,
        400,
        24,
    );
    create_control(
        hwnd,
        "BUTTON",
        "Save",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON,
        0,
        406,
        536,
        82,
        30,
        ID_SAVE,
    );
    create_control(
        hwnd,
        "BUTTON",
        "Cancel",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
        0,
        498,
        536,
        82,
        30,
        ID_CANCEL,
    );
}

unsafe fn create_control(
    parent: HWND,
    class_name: &str,
    text: &str,
    style: DWORD,
    extended_style: DWORD,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: i32,
) -> HWND {
    let class_name = wide(class_name);
    let text = wide(text);
    let control = CreateWindowExW(
        extended_style,
        class_name.as_ptr(),
        text.as_ptr(),
        style,
        x,
        y,
        width,
        height,
        parent,
        id as isize as HMENU,
        GetModuleHandleW(null()),
        null_mut(),
    );
    if !control.is_null() {
        let font = GetStockObject(DEFAULT_GUI_FONT);
        SendMessageW(control, WM_SETFONT, font as usize, TRUE as LPARAM);
    }
    control
}

unsafe fn create_checkbox(
    parent: HWND,
    text: &str,
    id: i32,
    x: i32,
    y: i32,
    checked: bool,
) -> HWND {
    let control = create_control(
        parent,
        "BUTTON",
        text,
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
        0,
        x,
        y,
        170,
        24,
        id,
    );
    SendMessageW(
        control,
        BM_SETCHECK,
        if checked { BST_CHECKED } else { BST_UNCHECKED },
        0,
    );
    control
}

unsafe fn create_label(parent: HWND, text: &str, x: i32, y: i32, width: i32, height: i32) -> HWND {
    create_control(
        parent,
        "STATIC",
        text,
        WS_CHILD | WS_VISIBLE | SS_LEFT,
        0,
        x,
        y,
        width,
        height,
        0,
    )
}

unsafe fn create_edit(
    parent: HWND,
    id: i32,
    text: &str,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> HWND {
    create_control(
        parent,
        "EDIT",
        text,
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | ES_LEFT | ES_AUTOHSCROLL,
        0,
        x,
        y,
        width,
        height,
        id,
    )
}

unsafe fn add_combo_item(combo: HWND, text: &str) {
    let text = wide(text);
    SendMessageW(combo, CB_ADDSTRING, 0, text.as_ptr() as LPARAM);
}

unsafe fn save_settings(hwnd: HWND, app: &mut AppState) {
    let mut next = app.config.clone();
    next.show_weekday = checkbox_value(hwnd, ID_SHOW_WEEKDAY);
    next.show_date = checkbox_value(hwnd, ID_SHOW_DATE);
    next.show_time = checkbox_value(hwnd, ID_SHOW_TIME);
    next.use_24_hour_time = checkbox_value(hwnd, ID_24_HOUR);
    next.show_seconds = checkbox_value(hwnd, ID_SECONDS);
    next.click_through = checkbox_value(hwnd, ID_CLICK_THROUGH);
    next.hide_from_taskbar = checkbox_value(hwnd, ID_HIDE_TASKBAR);
    next.auto_start = checkbox_value(hwnd, ID_AUTO_START);
    next.start_hidden = checkbox_value(hwnd, ID_START_HIDDEN);

    let font_index = combo_selection(hwnd, ID_FONT);
    let Some(font) = FontChoice::ALL.get(font_index).copied() else {
        show_message(hwnd, "Check your settings", "Choose a font.", MB_OK | MB_ICONWARNING);
        return;
    };
    next.font = font;

    let date_index = combo_selection(hwnd, ID_DATE_FORMAT);
    let Some(date_format) = DateFormat::ALL.get(date_index).copied() else {
        show_message(
            hwnd,
            "Check your settings",
            "Choose a date format.",
            MB_OK | MB_ICONWARNING,
        );
        return;
    };
    next.date_format = date_format;

    let align_index = combo_selection(hwnd, ID_ALIGNMENT);
    let Some(align) = HorizontalAlign::ALL.get(align_index).copied() else {
        show_message(
            hwnd,
            "Check your settings",
            "Choose an alignment.",
            MB_OK | MB_ICONWARNING,
        );
        return;
    };
    next.horizontal_align = align;

    let Some(font_size) = integer_control(hwnd, ID_FONT_SIZE, 18, 96) else {
        show_message(
            hwnd,
            "Check your settings",
            "Font size must be a whole number from 18 to 96.",
            MB_OK | MB_ICONWARNING,
        );
        return;
    };
    next.font_size = font_size as u8;

    let Some(color) = parse_hex_color(&control_text(hwnd, ID_COLOR)) else {
        show_message(
            hwnd,
            "Check your settings",
            "Text color must be six hexadecimal digits, for example #FFFFFF.",
            MB_OK | MB_ICONWARNING,
        );
        return;
    };
    next.color = color;

    let Some(opacity) = integer_control(hwnd, ID_OPACITY, 10, 100) else {
        show_message(
            hwnd,
            "Check your settings",
            "Opacity must be a whole number from 10 to 100.",
            MB_OK | MB_ICONWARNING,
        );
        return;
    };
    next.opacity = opacity as u8;

    let Some(position) = integer_control(hwnd, ID_VERTICAL_POSITION, 0, 100) else {
        show_message(
            hwnd,
            "Check your settings",
            "Vertical position must be a whole number from 0 to 100.",
            MB_OK | MB_ICONWARNING,
        );
        return;
    };
    next.vertical_position = position as u8;

    let Some(x_offset) = integer_control(hwnd, ID_X_OFFSET, -2000, 2000) else {
        show_message(
            hwnd,
            "Check your settings",
            "Horizontal offset must be a whole number from -2000 to 2000.",
            MB_OK | MB_ICONWARNING,
        );
        return;
    };
    next.x_offset = x_offset as i16;

    let Some(y_offset) = integer_control(hwnd, ID_Y_OFFSET, -2000, 2000) else {
        show_message(
            hwnd,
            "Check your settings",
            "Vertical offset must be a whole number from -2000 to 2000.",
            MB_OK | MB_ICONWARNING,
        );
        return;
    };
    next.y_offset = y_offset as i16;

    if commit_config(app, next, hwnd) {
        DestroyWindow(hwnd);
    }
}

unsafe fn checkbox_value(hwnd: HWND, id: i32) -> bool {
    SendMessageW(GetDlgItem(hwnd, id), BM_GETCHECK, 0, 0) == BST_CHECKED as LRESULT
}

unsafe fn combo_selection(hwnd: HWND, id: i32) -> usize {
    let index = SendMessageW(GetDlgItem(hwnd, id), CB_GETCURSEL, 0, 0);
    if index < 0 {
        usize::MAX
    } else {
        index as usize
    }
}

unsafe fn control_text(hwnd: HWND, id: i32) -> String {
    let control = GetDlgItem(hwnd, id);
    let length = GetWindowTextLengthW(control).max(0) as usize;
    let mut buffer = vec![0u16; length + 1];
    let copied = GetWindowTextW(control, buffer.as_mut_ptr(), buffer.len() as i32).max(0) as usize;
    String::from_utf16_lossy(&buffer[..copied.min(buffer.len())])
}

unsafe fn integer_control(hwnd: HWND, id: i32, minimum: i32, maximum: i32) -> Option<i32> {
    let value = control_text(hwnd, id).trim().parse::<i32>().ok()?;
    (minimum..=maximum).contains(&value).then_some(value)
}

fn parse_hex_color(value: &str) -> Option<u32> {
    let digits = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if digits.len() != 6 {
        return None;
    }
    u32::from_str_radix(digits, 16).ok().map(|color| color & 0x00FF_FFFF)
}

unsafe fn commit_config(app: &mut AppState, next: Config, owner: HWND) -> bool {
    let startup_changed = next.auto_start != app.config.auto_start;
    let styles_changed = next.click_through != app.config.click_through
        || next.hide_from_taskbar != app.config.hide_from_taskbar;
    if startup_changed {
        if let Err(error) = sync_auto_start(&next) {
            show_message(
                owner,
                "Startup setting could not be applied",
                &error,
                MB_OK | MB_ICONERROR,
            );
            return false;
        }
    }
    if let Err(error) = save_config(&app.config_path, &next) {
        if startup_changed {
            let _ = sync_auto_start(&app.config);
        }
        show_message(
            owner,
            "Settings could not be saved",
            &error,
            MB_OK | MB_ICONERROR,
        );
        return false;
    }

    app.config = next;
    if styles_changed {
        apply_widget_styles(app);
    }
    if IsWindowVisible(app.widget) != FALSE {
        render::paint_widget(app.widget, &app.config);
        schedule_clock_timer(app);
    }
    true
}

unsafe fn sync_auto_start(config: &Config) -> Result<(), String> {
    let run_key = wide(RUN_KEY);
    let value_name = wide(RUN_VALUE_NAME);
    if !config.auto_start {
        let mut key: HKEY = null_mut();
        let open_result = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            run_key.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut key,
        );
        if open_result == ERROR_FILE_NOT_FOUND || open_result == ERROR_PATH_NOT_FOUND {
            return Ok(());
        }
        if open_result != 0 {
            return Err(format!("Could not open the current user's Startup registry key (error {open_result})."));
        }
        let result = RegDeleteValueW(key, value_name.as_ptr());
        RegCloseKey(key);
        return if result == 0 || result == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(format!("Could not remove Win Clock from Windows startup (error {result})."))
        };
    }

    let executable = std::env::current_exe()
        .map_err(|error| format!("Could not locate Win Clock: {error}"))?;
    let mut command: Vec<u16> = vec![b'"' as u16];
    command.extend(executable.as_os_str().encode_wide());
    command.extend("\" --startup".encode_utf16());
    command.push(0);

    let mut key: HKEY = null_mut();
    let mut disposition = 0u32;
    let create_result = RegCreateKeyExW(
        HKEY_CURRENT_USER,
        run_key.as_ptr(),
        0,
        null_mut(),
        0,
        KEY_SET_VALUE,
        null_mut(),
        &mut key,
        &mut disposition,
    );
    if create_result != 0 {
        return Err(format!("Could not open the current user's Startup registry key (error {create_result})."));
    }
    let bytes = command.len().saturating_mul(size_of::<u16>()) as DWORD;
    let set_result = RegSetValueExW(
        key,
        value_name.as_ptr(),
        0,
        REG_SZ,
        command.as_ptr().cast::<u8>(),
        bytes,
    );
    RegCloseKey(key);
    if set_result == 0 {
        Ok(())
    } else {
        Err(format!("Could not add Win Clock to Windows startup (error {set_result})."))
    }
}

fn config_file_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok().and_then(|path| path.parent().map(PathBuf::from)))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Win-Clock").join("config.ini")
}

fn load_config(path: &PathBuf) -> Config {
    std::fs::read_to_string(path)
        .map(|contents| Config::from_ini(&contents))
        .unwrap_or_default()
}

fn save_config(path: &PathBuf, config: &Config) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create the settings folder: {error}"))?;
    }
    std::fs::write(path, config.to_ini())
        .map_err(|error| format!("Could not write {}: {error}", path.display()))
}

unsafe fn show_message(owner: HWND, title: &str, text: &str, flags: UINT) {
    let title = wide(title);
    let text = wide(text);
    MessageBoxW(owner, text.as_ptr(), title.as_ptr(), flags);
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
