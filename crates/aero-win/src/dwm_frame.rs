use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, IsZoomed, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCLIENT, HTLEFT, HTRIGHT,
    HTTOP, HTTOPLEFT, HTTOPRIGHT, NCCALCSIZE_PARAMS, WM_NCCALCSIZE, WM_NCHITTEST,
};

const SUBCLASS_ID: usize = 0xAE00_0001;

/// Instala subclassing na janela frameless para manter redimensionamento nas bordas,
/// encaixe nativo do Windows e maximização sem vazar para trás da barra de tarefas.
pub fn install_frameless_subclass(hwnd: HWND) {
    unsafe {
        let _ = SetWindowSubclass(hwnd, Some(frame_subclass_proc), SUBCLASS_ID, 0);
    }
}

unsafe extern "system" fn frame_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uid: usize,
    _ref_data: usize,
) -> LRESULT {
    match msg {
        WM_NCCALCSIZE => {
            if wparam.0 != 0 && lparam.0 != 0 {
                let params = &mut *(lparam.0 as *mut NCCALCSIZE_PARAMS);
                if IsZoomed(hwnd).as_bool() {
                    let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                    let mut mi = MONITORINFO {
                        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                        ..Default::default()
                    };
                    if GetMonitorInfoW(hmon, &mut mi).as_bool() {
                        params.rgrc[0] = mi.rcWork;
                    }
                }
                return LRESULT(0);
            }
        }
        WM_NCHITTEST => {
            if !IsZoomed(hwnd).as_bool() {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let mut rc = RECT::default();
                if GetWindowRect(hwnd, &mut rc).is_ok() {
                    let dpi = GetDpiForWindow(hwnd).max(96);
                    let border = ((6 * dpi) / 96) as i32;
                    let left = x < rc.left + border;
                    let right = x >= rc.right - border;
                    let top = y < rc.top + border;
                    let bottom = y >= rc.bottom - border;

                    if top && left { return LRESULT(HTTOPLEFT as isize); }
                    if top && right { return LRESULT(HTTOPRIGHT as isize); }
                    if bottom && left { return LRESULT(HTBOTTOMLEFT as isize); }
                    if bottom && right { return LRESULT(HTBOTTOMRIGHT as isize); }
                    if left { return LRESULT(HTLEFT as isize); }
                    if right { return LRESULT(HTRIGHT as isize); }
                    if top { return LRESULT(HTTOP as isize); }
                    if bottom { return LRESULT(HTBOTTOM as isize); }
                }
            }
            return LRESULT(HTCLIENT as isize);
        }
        _ => {}
    }

    DefSubclassProc(hwnd, msg, wparam, lparam)
}
