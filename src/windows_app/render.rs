#![allow(non_snake_case)]

use super::win32::*;
use crate::config::{Config, DateFormat, HorizontalAlign};
use std::ffi::{c_char, c_void};
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

#[repr(C)]
struct GpImage {
    _private: [u8; 0],
}
#[repr(C)]
struct GpBitmap {
    _private: [u8; 0],
}
#[repr(C)]
struct GpGraphics {
    _private: [u8; 0],
}
#[repr(C)]
struct GpFontFamily {
    _private: [u8; 0],
}
#[repr(C)]
struct GpFont {
    _private: [u8; 0],
}
#[repr(C)]
struct GpBrush {
    _private: [u8; 0],
}
#[repr(C)]
struct GpStringFormat {
    _private: [u8; 0],
}

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: Option<unsafe extern "system" fn(i32, *const c_char)>,
    suppress_background_thread: BOOL,
    suppress_external_codecs: BOOL,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RectF {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(
        token: *mut usize,
        input: *const GdiplusStartupInput,
        output: *mut c_void,
    ) -> i32;
    fn GdiplusShutdown(token: usize);
    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        pixel_format: i32,
        scan0: *mut u8,
        bitmap: *mut *mut GpBitmap,
    ) -> i32;
    fn GdipGetImageGraphicsContext(image: *mut GpImage, graphics: *mut *mut GpGraphics) -> i32;
    fn GdipSetSmoothingMode(graphics: *mut GpGraphics, mode: i32) -> i32;
    fn GdipSetTextRenderingHint(graphics: *mut GpGraphics, hint: i32) -> i32;
    fn GdipGraphicsClear(graphics: *mut GpGraphics, color: u32) -> i32;
    fn GdipCreateFontFamilyFromName(
        name: *const u16,
        collection: *mut c_void,
        family: *mut *mut GpFontFamily,
    ) -> i32;
    fn GdipDeleteFontFamily(family: *mut GpFontFamily) -> i32;
    fn GdipCreateFont(
        family: *mut GpFontFamily,
        em_size: f32,
        style: i32,
        unit: i32,
        font: *mut *mut GpFont,
    ) -> i32;
    fn GdipDeleteFont(font: *mut GpFont) -> i32;
    fn GdipCreateStringFormat(
        format_flags: i32,
        language: u16,
        format: *mut *mut GpStringFormat,
    ) -> i32;
    fn GdipSetStringFormatAlign(format: *mut GpStringFormat, alignment: i32) -> i32;
    fn GdipSetStringFormatLineAlign(format: *mut GpStringFormat, alignment: i32) -> i32;
    fn GdipDeleteStringFormat(format: *mut GpStringFormat) -> i32;
    fn GdipCreateSolidFill(color: u32, brush: *mut *mut GpBrush) -> i32;
    fn GdipDeleteBrush(brush: *mut GpBrush) -> i32;
    fn GdipDrawString(
        graphics: *mut GpGraphics,
        text: *const u16,
        length: i32,
        font: *mut GpFont,
        layout: *const RectF,
        format: *mut GpStringFormat,
        brush: *mut GpBrush,
    ) -> i32;
    fn GdipDeleteGraphics(graphics: *mut GpGraphics) -> i32;
    fn GdipDisposeImage(image: *mut GpImage) -> i32;
}

const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;
const STRING_FORMAT_NO_WRAP: i32 = 0x0000_1000;
const STRING_ALIGNMENT_NEAR: i32 = 0;
const STRING_ALIGNMENT_CENTER: i32 = 1;
const STRING_ALIGNMENT_FAR: i32 = 2;
const UNIT_PIXEL: i32 = 2;
const FONT_STYLE_REGULAR: i32 = 0;
const SMOOTHING_MODE_ANTIALIAS: i32 = 4;
const TEXT_RENDERING_ANTIALIAS_GRID_FIT: i32 = 3;

pub unsafe fn startup() -> Result<usize, i32> {
    let input = GdiplusStartupInput {
        gdiplus_version: 1,
        debug_event_callback: None,
        suppress_background_thread: FALSE,
        suppress_external_codecs: FALSE,
    };
    let mut token = 0usize;
    let status = GdiplusStartup(&mut token, &input, null_mut());
    if status == 0 {
        Ok(token)
    } else {
        Err(status)
    }
}

pub unsafe fn shutdown(token: usize) {
    if token != 0 {
        GdiplusShutdown(token);
    }
}

pub unsafe fn paint_widget(hwnd: HWND, config: &Config) -> bool {
    let lines = make_lines(config);
    let primary_size = config.font_size as f32;
    let sizes: Vec<f32> = lines.iter().map(|line| line.1).collect();

    let mut monitor_info: MONITORINFO = zeroed();
    monitor_info.cbSize = size_of::<MONITORINFO>() as DWORD;
    let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY);
    let have_work_area = !monitor.is_null() && GetMonitorInfoW(monitor, &mut monitor_info) != FALSE;
    let work = if have_work_area {
        monitor_info.rcWork
    } else {
        let width = GetSystemMetrics(0).max(800);
        let height = GetSystemMetrics(1).max(600);
        RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        }
    };
    let work_width = (work.right - work.left).max(1);
    let work_height = (work.bottom - work.top).max(1);

    let desired_width = (primary_size * 15.5 + 80.0).round() as i32;
    let width = desired_width.clamp(160, (work_width - 24).max(160));
    let gap = (primary_size * 0.12).round().max(4.0);
    let padding = (primary_size * 0.25).round().max(12.0);
    let text_height: f32 = sizes.iter().map(|size| (size * 1.45).ceil()).sum();
    let total_gaps = if sizes.len() > 1 {
        gap * (sizes.len() - 1) as f32
    } else {
        0.0
    };
    let height = if lines.is_empty() {
        1
    } else {
        (text_height + total_gaps + padding * 2.0)
            .ceil()
            .clamp(1.0, (work_height - 24).max(1) as f32) as i32
    };

    let mut x = match config.horizontal_align {
        HorizontalAlign::Center => work.left + (work_width - width) / 2,
        HorizontalAlign::Left => work.left + 24,
        HorizontalAlign::Right => work.right - width - 24,
    } + i32::from(config.x_offset);
    let max_x = (work.right - width).max(work.left);
    x = x.clamp(work.left, max_x);

    // Treat the configured percentage as a top-to-bottom placement, keeping the
    // complete widget on screen even when it is placed near the bottom edge.
    let travel = (work_height - height).max(0);
    let mut y = work.top + (travel * i32::from(config.vertical_position)) / 100;
    y += i32::from(config.y_offset);
    y = y.clamp(work.top, (work.bottom - height).max(work.top));

    let screen_dc = GetDC(null_mut());
    if screen_dc.is_null() {
        return false;
    }
    let memory_dc = CreateCompatibleDC(screen_dc);
    if memory_dc.is_null() {
        ReleaseDC(null_mut(), screen_dc);
        return false;
    }

    let mut bitmap_info: BITMAPINFO = zeroed();
    bitmap_info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as DWORD;
    bitmap_info.bmiHeader.biWidth = width;
    bitmap_info.bmiHeader.biHeight = -height;
    bitmap_info.bmiHeader.biPlanes = 1;
    bitmap_info.bmiHeader.biBitCount = 32;
    bitmap_info.bmiHeader.biCompression = BI_RGB;
    bitmap_info.bmiHeader.biSizeImage = (width as u32)
        .saturating_mul(height as u32)
        .saturating_mul(4);

    let mut pixel_data: *mut c_void = null_mut();
    let dib = CreateDIBSection(
        screen_dc,
        &bitmap_info,
        DIB_RGB_COLORS,
        &mut pixel_data,
        null_mut(),
        0,
    );
    if dib.is_null() || pixel_data.is_null() {
        if !dib.is_null() {
            DeleteObject(dib);
        }
        DeleteDC(memory_dc);
        ReleaseDC(null_mut(), screen_dc);
        return false;
    }
    let old_bitmap = SelectObject(memory_dc, dib);

    let mut bitmap: *mut GpBitmap = null_mut();
    let stride = width.saturating_mul(4);
    let bitmap_status = GdipCreateBitmapFromScan0(
        width,
        height,
        stride,
        PIXEL_FORMAT_32BPP_PARGB,
        pixel_data as *mut u8,
        &mut bitmap,
    );
    if bitmap_status != 0 || bitmap.is_null() {
        SelectObject(memory_dc, old_bitmap);
        DeleteObject(dib);
        DeleteDC(memory_dc);
        ReleaseDC(null_mut(), screen_dc);
        return false;
    }

    let mut graphics: *mut GpGraphics = null_mut();
    let graphics_status = GdipGetImageGraphicsContext(bitmap as *mut GpImage, &mut graphics);
    if graphics_status != 0 || graphics.is_null() {
        GdipDisposeImage(bitmap as *mut GpImage);
        SelectObject(memory_dc, old_bitmap);
        DeleteObject(dib);
        DeleteDC(memory_dc);
        ReleaseDC(null_mut(), screen_dc);
        return false;
    }

    GdipGraphicsClear(graphics, 0x0000_0000);
    GdipSetSmoothingMode(graphics, SMOOTHING_MODE_ANTIALIAS);
    GdipSetTextRenderingHint(graphics, TEXT_RENDERING_ANTIALIAS_GRID_FIT);

    let family_name = wide(config.font.label());
    let mut family: *mut GpFontFamily = null_mut();
    if GdipCreateFontFamilyFromName(family_name.as_ptr(), null_mut(), &mut family) != 0
        || family.is_null()
    {
        let fallback = wide("Segoe UI");
        if GdipCreateFontFamilyFromName(fallback.as_ptr(), null_mut(), &mut family) != 0
            || family.is_null()
        {
            let fallback = wide("Arial");
            GdipCreateFontFamilyFromName(fallback.as_ptr(), null_mut(), &mut family);
        }
    }

    let mut string_format: *mut GpStringFormat = null_mut();
    GdipCreateStringFormat(STRING_FORMAT_NO_WRAP, 0, &mut string_format);
    if !string_format.is_null() {
        let alignment = match config.horizontal_align {
            HorizontalAlign::Left => STRING_ALIGNMENT_NEAR,
            HorizontalAlign::Center => STRING_ALIGNMENT_CENTER,
            HorizontalAlign::Right => STRING_ALIGNMENT_FAR,
        };
        GdipSetStringFormatAlign(string_format, alignment);
        GdipSetStringFormatLineAlign(string_format, STRING_ALIGNMENT_CENTER);
    }

    let mut shadow_brush: *mut GpBrush = null_mut();
    let mut foreground_brush: *mut GpBrush = null_mut();
    GdipCreateSolidFill(0xA800_0000, &mut shadow_brush);
    GdipCreateSolidFill(0xFF00_0000 | (config.color & 0x00FF_FFFF), &mut foreground_brush);

    if !family.is_null() && !string_format.is_null() && !foreground_brush.is_null() {
        let mut cursor_y = padding;
        for (text, font_size) in &lines {
            let line_height = (font_size * 1.45).ceil();
            let mut font: *mut GpFont = null_mut();
            if GdipCreateFont(family, *font_size, FONT_STYLE_REGULAR, UNIT_PIXEL, &mut font) == 0
                && !font.is_null()
            {
                let utf16: Vec<u16> = text.encode_utf16().collect();
                let main_rect = RectF {
                    x: padding,
                    y: cursor_y,
                    width: (width as f32 - padding * 2.0).max(1.0),
                    height: line_height,
                };
                if !shadow_brush.is_null() {
                    let shadow_rect = RectF {
                        x: 1.5,
                        y: cursor_y + 1.5,
                        ..main_rect
                    };
                    GdipDrawString(
                        graphics,
                        utf16.as_ptr(),
                        utf16.len() as i32,
                        font,
                        &shadow_rect,
                        string_format,
                        shadow_brush,
                    );
                }
                GdipDrawString(
                    graphics,
                    utf16.as_ptr(),
                    utf16.len() as i32,
                    font,
                    &main_rect,
                    string_format,
                    foreground_brush,
                );
                GdipDeleteFont(font);
            }
            cursor_y += line_height + gap;
        }
    }

    if !shadow_brush.is_null() {
        GdipDeleteBrush(shadow_brush);
    }
    if !foreground_brush.is_null() {
        GdipDeleteBrush(foreground_brush);
    }
    if !string_format.is_null() {
        GdipDeleteStringFormat(string_format);
    }
    if !family.is_null() {
        GdipDeleteFontFamily(family);
    }
    GdipDeleteGraphics(graphics);
    GdipDisposeImage(bitmap as *mut GpImage);

    let destination = POINT { x, y };
    let source = POINT { x: 0, y: 0 };
    let size = POINT { x: width, y: height };
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER,
        BlendFlags: 0,
        SourceConstantAlpha: ((u16::from(config.opacity) * 255) / 100) as u8,
        AlphaFormat: AC_SRC_ALPHA,
    };
    let result = UpdateLayeredWindow(
        hwnd,
        screen_dc,
        &destination,
        &size,
        memory_dc,
        &source,
        0,
        &blend,
        ULW_ALPHA,
    ) != FALSE;

    SelectObject(memory_dc, old_bitmap);
    DeleteObject(dib);
    DeleteDC(memory_dc);
    ReleaseDC(null_mut(), screen_dc);
    result
}

fn make_lines(config: &Config) -> Vec<(String, f32)> {
    let time = local_time();
    let base = config.font_size as f32;
    let mut lines = Vec::with_capacity(3);

    if config.show_weekday {
        let weekday = format_date(&time, "dddd").to_uppercase();
        lines.push((weekday, base * 1.50));
    }
    if config.show_date {
        let pattern = match config.date_format {
            DateFormat::Long => "d MMMM, yyyy",
            DateFormat::Short => "dd MMM yyyy",
            DateFormat::Iso => "yyyy-MM-dd",
        };
        let date = format_date(&time, pattern).to_uppercase();
        lines.push((date, base * 0.68));
    }
    if config.show_time {
        let pattern = match (config.use_24_hour_time, config.show_seconds) {
            (true, true) => "HH':'mm':'ss",
            (true, false) => "HH':'mm",
            (false, true) => "hh':'mm':'ss tt",
            (false, false) => "hh':'mm tt",
        };
        let value = format_time(&time, pattern);
        lines.push((format!("- {value} -"), base * 0.50));
    }

    lines
}

fn local_time() -> SYSTEMTIME {
    let mut now: SYSTEMTIME = unsafe { zeroed() };
    unsafe { GetLocalTime(&mut now) };
    now
}

fn format_date(time: &SYSTEMTIME, pattern: &str) -> String {
    let format = wide(pattern);
    let mut buffer = [0u16; 256];
    let length = unsafe {
        GetDateFormatEx(
            null(),
            0,
            time,
            format.as_ptr(),
            buffer.as_mut_ptr(),
            buffer.len() as i32,
            null(),
        )
    };
    if length > 1 {
        let chars = (length as usize - 1).min(buffer.len());
        unsafe { CharUpperBuffW(buffer.as_mut_ptr(), chars as DWORD) };
        String::from_utf16_lossy(&buffer[..chars])
    } else {
        fallback_date(time, pattern)
    }
}

fn format_time(time: &SYSTEMTIME, pattern: &str) -> String {
    let format = wide(pattern);
    let mut buffer = [0u16; 128];
    let length = unsafe {
        GetTimeFormatEx(
            null(),
            0,
            time,
            format.as_ptr(),
            buffer.as_mut_ptr(),
            buffer.len() as i32,
        )
    };
    if length > 1 {
        String::from_utf16_lossy(&buffer[..(length as usize - 1).min(buffer.len())])
    } else {
        let mut hour = time.wHour;
        let suffix = if hour >= 12 { "PM" } else { "AM" };
        if pattern.starts_with("hh") {
            hour %= 12;
            if hour == 0 {
                hour = 12;
            }
        }
        if pattern.contains("ss") {
            if pattern.starts_with("HH") {
                format!("{:02}:{:02}:{:02}", time.wHour, time.wMinute, time.wSecond)
            } else {
                format!("{:02}:{:02}:{:02} {suffix}", hour, time.wMinute, time.wSecond)
            }
        } else if pattern.starts_with("HH") {
            format!("{:02}:{:02}", time.wHour, time.wMinute)
        } else {
            format!("{:02}:{:02} {suffix}", hour, time.wMinute)
        }
    }
}

fn fallback_date(time: &SYSTEMTIME, pattern: &str) -> String {
    const WEEKDAYS: [&str; 7] = [
        "SUNDAY",
        "MONDAY",
        "TUESDAY",
        "WEDNESDAY",
        "THURSDAY",
        "FRIDAY",
        "SATURDAY",
    ];
    const MONTHS: [&str; 12] = [
        "JANUARY",
        "FEBRUARY",
        "MARCH",
        "APRIL",
        "MAY",
        "JUNE",
        "JULY",
        "AUGUST",
        "SEPTEMBER",
        "OCTOBER",
        "NOVEMBER",
        "DECEMBER",
    ];

    let weekday = WEEKDAYS[(time.wDayOfWeek as usize).min(6)];
    let month_index = (time.wMonth.saturating_sub(1) as usize).min(11);
    match pattern {
        "dddd" => weekday.to_owned(),
        "yyyy-MM-dd" => format!("{:04}-{:02}-{:02}", time.wYear, time.wMonth, time.wDay),
        "dd MMM yyyy" => format!(
            "{:02} {} {:04}",
            time.wDay,
            &MONTHS[month_index][..3],
            time.wYear
        ),
        _ => format!("{} {}, {:04}", time.wDay, MONTHS[month_index], time.wYear),
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
