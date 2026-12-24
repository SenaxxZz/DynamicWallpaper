#[derive(Clone, Debug)]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
    pub device_name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
    pub is_primary: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MemoryInfo {
    pub working_set_mb: f32,
    pub peak_working_set_mb: f32,
    pub private_mb: f32,
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct DesktopAttachment {
    pub parent: isize,
    pub used_worker_w: bool,
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicIsize, Ordering};

    use windows::core::{w, BOOL, PCWSTR};
    use windows::Win32::Foundation::{COLORREF, ERROR_SUCCESS, HWND, LPARAM, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE};
    use windows::Win32::Graphics::Gdi::{
        ClientToScreen, EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW, MonitorFromWindow, DEVMODEW, ENUM_CURRENT_SETTINGS, HDC, HMONITOR,
        MONITORINFO, MONITORINFOEXW, MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::System::ProcessStatus::{EmptyWorkingSet, GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Registry::{RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ};
    use windows::Win32::System::Threading::GetCurrentProcess;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, FindWindowExW, FindWindowW, GetForegroundWindow, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible,
        SendMessageTimeoutW, SetLayeredWindowAttributes, SetParent, SetWindowLongW, SetWindowPos, ShowWindow, GWL_EXSTYLE, GWL_STYLE, HWND_BOTTOM,
        LWA_ALPHA, MONITORINFOF_PRIMARY, SMTO_NORMAL, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNOACTIVATE, WS_CAPTION, WS_CHILD,
        WS_EX_LAYERED, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME, WS_VISIBLE,
    };

    static WORKER_W: AtomicIsize = AtomicIsize::new(0);

    unsafe extern "system" fn enum_windows_proc(hwnd: HWND, _lparam: LPARAM) -> BOOL {
        if let Ok(shell) = FindWindowExW(Some(hwnd), None, w!("SHELLDLL_DefView"), PCWSTR::null()) {
            if !shell.is_invalid() {
                if let Ok(worker) = FindWindowExW(None, Some(hwnd), w!("WorkerW"), PCWSTR::null()) {
                    if !worker.is_invalid() {
                        WORKER_W.store(worker.0 as isize, Ordering::SeqCst);
                        return BOOL(0);
                    }
                }
            }
        }
        BOOL(1)
    }

    pub fn find_worker_w() -> Option<HWND> {
        unsafe {
            let progman = FindWindowW(w!("Progman"), PCWSTR::null()).ok();
            if let Some(progman) = progman {
                let mut result: usize = 0;
                let _ = SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(0), SMTO_NORMAL, 1000, Some(&mut result));
                let _ = SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(1), SMTO_NORMAL, 1000, Some(&mut result));
                let _ = SendMessageTimeoutW(progman, 0x052C, WPARAM(0), LPARAM(0), SMTO_NORMAL, 1000, Some(&mut result));
            }
            WORKER_W.store(0, Ordering::SeqCst);
            let _ = EnumWindows(Some(enum_windows_proc), LPARAM(0));
            let found = WORKER_W.load(Ordering::SeqCst);
            if found != 0 {
                return Some(HWND(found as *mut c_void));
            }
            if let Some(progman) = progman {
                if let Ok(worker) = FindWindowExW(Some(progman), None, w!("WorkerW"), PCWSTR::null()) {
                    if !worker.is_invalid() {
                        return Some(worker);
                    }
                }
                return Some(progman);
            }
            None
        }
    }

    pub fn attach_window_to_desktop(hwnd_isize: isize, monitor: &MonitorInfo) -> Result<DesktopAttachment, String> {
        unsafe {
            let hwnd = HWND(hwnd_isize as *mut c_void);
            let progman = FindWindowW(w!("Progman"), PCWSTR::null()).ok();
            let mut raised_parent = None;
            let mut insert_after = None;
            if let Some(pm) = progman {
                if let Ok(defview) = FindWindowExW(Some(pm), None, w!("SHELLDLL_DefView"), PCWSTR::null()) {
                    if !defview.is_invalid() {
                        raised_parent = Some(pm);
                        insert_after = Some(defview);
                    }
                }
            }
            let layered = raised_parent.is_some();
            let parent = match raised_parent {
                Some(p) => p,
                None => find_worker_w().ok_or_else(|| "Could not find Progman/WorkerW".to_string())?,
            };
            let used_worker_w = {
                let mut class_buf = [0u16; 64];
                let len = windows::Win32::UI::WindowsAndMessaging::GetClassNameW(parent, &mut class_buf);
                let class = String::from_utf16_lossy(&class_buf[..len as usize]);
                class.eq_ignore_ascii_case("WorkerW")
            };
            let style = GetWindowLongW(hwnd, GWL_STYLE);
            let chrome = WS_POPUP.0 | WS_CAPTION.0 | WS_THICKFRAME.0 | WS_MINIMIZEBOX.0 | WS_MAXIMIZEBOX.0 | WS_SYSMENU.0;
            let child_style = (style & !(chrome as i32)) | WS_CHILD.0 as i32 | WS_VISIBLE.0 as i32;
            SetWindowLongW(hwnd, GWL_STYLE, child_style);
            if layered {
                let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
                SetWindowLongW(hwnd, GWL_EXSTYLE, ex_style | WS_EX_LAYERED.0 as i32);
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
            }
            SetParent(hwnd, Some(parent)).map_err(|e| format!("SetParent failed: {e}"))?;
            let mut origin = POINT { x: 0, y: 0 };
            let _ = ClientToScreen(parent, &mut origin);
            let child_x = monitor.x - origin.x;
            let child_y = monitor.y - origin.y;
            let after = insert_after.unwrap_or(HWND_BOTTOM);
            SetWindowPos(
                hwnd,
                Some(after),
                child_x,
                child_y,
                monitor.width as i32,
                monitor.height as i32,
                SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
            )
            .map_err(|e| format!("SetWindowPos failed: {e}"))?;
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            Ok(DesktopAttachment {
                parent: parent.0 as isize,
                used_worker_w,
            })
        }
    }

    pub fn detach_window_from_desktop(hwnd_isize: isize) {
        unsafe {
            let hwnd = HWND(hwnd_isize as *mut c_void);
            let _ = ShowWindow(hwnd, SW_HIDE);
            let _ = SetParent(hwnd, None);
        }
    }

    unsafe extern "system" fn enum_monitor_proc(hmonitor: HMONITOR, _hdc: HDC, _rect: *mut RECT, lparam: LPARAM) -> BOOL {
        let list = &mut *(lparam.0 as *mut Vec<MonitorInfo>);
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(hmonitor, &mut info.monitorInfo as *mut MONITORINFO).as_bool() {
            let device_name = String::from_utf16_lossy(&info.szDevice)
                .trim_end_matches('\0')
                .to_string();
            let mut devmode = DEVMODEW::default();
            devmode.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            let mut refresh = 0u32;
            let width = (info.monitorInfo.rcMonitor.right - info.monitorInfo.rcMonitor.left).max(0) as u32;
            let height = (info.monitorInfo.rcMonitor.bottom - info.monitorInfo.rcMonitor.top).max(0) as u32;
            if EnumDisplaySettingsW(PCWSTR::from_raw(info.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut devmode).as_bool() {
                refresh = devmode.dmDisplayFrequency;
            }
            let index = list.len();
            list.push(MonitorInfo {
                index,
                name: format!("Monitor {}", index + 1),
                device_name,
                x: info.monitorInfo.rcMonitor.left,
                y: info.monitorInfo.rcMonitor.top,
                width,
                height,
                refresh_hz: refresh,
                is_primary: (info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY) != 0,
            });
        }
        BOOL(1)
    }

    pub fn enumerate_monitors() -> Vec<MonitorInfo> {
        let mut list: Vec<MonitorInfo> = Vec::new();
        unsafe {
            let _ = EnumDisplayMonitors(None, None, Some(enum_monitor_proc), LPARAM(&mut list as *mut Vec<MonitorInfo> as isize));
        }
        if list.is_empty() {
            list.push(MonitorInfo {
                index: 0,
                name: "Monitor 1".to_string(),
                device_name: String::new(),
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                refresh_hz: 60,
                is_primary: true,
            });
        }
        list.sort_by_key(|m| (!m.is_primary, m.x, m.y));
        for (i, m) in list.iter_mut().enumerate() {
            m.index = i;
            m.name = format!("Monitor {}", i + 1);
        }
        list
    }

    pub fn trim_working_set() {
        unsafe {
            let _ = EmptyWorkingSet(GetCurrentProcess());
        }
    }

    pub fn process_memory() -> MemoryInfo {
        unsafe {
            let mut pmc = PROCESS_MEMORY_COUNTERS_EX::default();
            pmc.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            let ok = GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc as *mut _ as *mut _, pmc.cb).is_ok();
            if ok {
                let mb = 1024.0 * 1024.0;
                MemoryInfo {
                    working_set_mb: pmc.WorkingSetSize as f32 / mb,
                    peak_working_set_mb: pmc.PeakWorkingSetSize as f32 / mb,
                    private_mb: pmc.PrivateUsage as f32 / mb,
                }
            } else {
                MemoryInfo::default()
            }
        }
    }

    pub fn foreground_is_fullscreen(own_hwnd: isize) -> bool {
        unsafe {
            let fg = GetForegroundWindow();
            if fg.is_invalid() || fg.0 as isize == own_hwnd {
                return false;
            }
            let mut fg_pid = 0u32;
            GetWindowThreadProcessId(fg, Some(&mut fg_pid));
            if fg_pid == std::process::id() {
                return false;
            }
            if !IsWindowVisible(fg).as_bool() {
                return false;
            }
            let mut class_buf = [0u16; 64];
            let len = windows::Win32::UI::WindowsAndMessaging::GetClassNameW(fg, &mut class_buf);
            let class = String::from_utf16_lossy(&class_buf[..len as usize]);
            if class.eq_ignore_ascii_case("Progman") || class.eq_ignore_ascii_case("WorkerW") || class.eq_ignore_ascii_case("Shell_TrayWnd") {
                return false;
            }
            let mut rect = RECT::default();
            if GetWindowRect(fg, &mut rect).is_err() {
                return false;
            }
            let monitor = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO::default();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if !GetMonitorInfoW(monitor, &mut mi).as_bool() {
                return false;
            }
            let w = rect.right - rect.left;
            let h = rect.bottom - rect.top;
            let mw = mi.rcMonitor.right - mi.rcMonitor.left;
            let mh = mi.rcMonitor.bottom - mi.rcMonitor.top;
            w >= mw && h >= mh
        }
    }

    pub fn set_start_with_windows(enable: bool) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| format!("current_exe failed: {e}"))?;
        let value = format!("\"{}\"", exe.display());
        let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let mut key = HKEY::default();
            let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run".encode_utf16().chain(std::iter::once(0)).collect();
            let open = RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR::from_raw(subkey.as_ptr()), Some(0), KEY_SET_VALUE, &mut key);
            if open != ERROR_SUCCESS {
                return Err(format!("RegOpenKeyExW failed: {}", open.0));
            }
            let name: Vec<u16> = "DynamicWallpaper".encode_utf16().chain(std::iter::once(0)).collect();
            let result = if enable {
                let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
                let err = RegSetValueExW(key, PCWSTR::from_raw(name.as_ptr()), Some(0), REG_SZ, Some(bytes));
                if err == ERROR_SUCCESS { Ok(()) } else { Err(format!("RegSetValueExW failed: {}", err.0)) }
            } else {
                let _ = RegDeleteValueW(key, PCWSTR::from_raw(name.as_ptr()));
                Ok(())
            };
            let _ = RegCloseKey(key);
            result
        }
    }

    pub fn apply_dark_window_chrome(hwnd_isize: isize) {
        unsafe {
            let hwnd = HWND(hwnd_isize as *mut c_void);
            let dark: i32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark as *const i32 as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );
            let corner: i32 = 2; // DWMWCP_ROUND
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner as *const i32 as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }
    }

    pub fn local_ip() -> Option<String> {
        let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
        socket.connect("8.8.8.8:80").ok()?;
        socket.local_addr().ok().map(|a| a.ip().to_string())
    }

}

#[cfg(not(windows))]
mod imp {
    use super::*;

    pub fn enumerate_monitors() -> Vec<MonitorInfo> {
        vec![MonitorInfo {
            index: 0,
            name: "Monitor 1".to_string(),
            device_name: String::new(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            refresh_hz: 60,
            is_primary: true,
        }]
    }

    pub fn trim_working_set() {}

    pub fn process_memory() -> MemoryInfo {
        MemoryInfo::default()
    }

    pub fn attach_window_to_desktop(_hwnd: isize, _monitor: &MonitorInfo) -> Result<DesktopAttachment, String> {
        Err("Desktop wallpaper attachment is only implemented on Windows".to_string())
    }

    pub fn detach_window_from_desktop(_hwnd: isize) {}

    pub fn foreground_is_fullscreen(_own_hwnd: isize) -> bool {
        false
    }

    pub fn set_start_with_windows(_enable: bool) -> Result<(), String> {
        Err("Start with Windows is only implemented on Windows".to_string())
    }

    pub fn apply_dark_window_chrome(_hwnd: isize) {}

    pub fn local_ip() -> Option<String> {
        Some("127.0.0.1".to_string())
    }

}

pub use imp::*;
