use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::HiDpi::GetDpiForWindow;

pub(crate) fn scale_of(hwnd: HWND) -> f64 {
    f64::from(unsafe { GetDpiForWindow(hwnd) }) / 96.0
}

pub fn panel_screen_point(parent: HWND, x: f64, y: f64) -> Option<(POINT, f64)> {
    let scale = scale_of(parent);
    if scale == 0.0 {
        return None;
    }
    let mut point = POINT {
        x: (x * scale).round() as i32,
        y: (y * scale).round() as i32,
    };
    unsafe { ClientToScreen(parent, &mut point) }
        .as_bool()
        .then_some((point, scale))
}
