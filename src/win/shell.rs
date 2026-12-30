use super::*;
use crate::model::Opt::*;
use std::collections::HashMap;
use windows_sys::Win32::Graphics::Dwm::*;
pub unsafe fn class(h: HWND) -> String {
    let mut buf = [0; 126];
    let n = GetClassNameW(h, buf.as_mut_ptr(), 126);
    String::from_utf16_lossy(&buf[..n as usize])
}
pub unsafe fn find(name: &str) -> HWND {
    FindWindowW(wide(name).as_ptr(), null())
}
pub unsafe fn desktop(h: HWND) -> bool {
    matches!(class(h).as_str(), "WorkerW" | "Progman")
}
pub unsafe fn work() -> RECT {
    let mut r: RECT = zeroed();
    if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut _ as _, 0) == 0 {
        r.right = GetSystemMetrics(0);
        r.bottom = GetSystemMetrics(1)
    }
    r
}
pub unsafe fn status(locked: bool) -> (Activity, String, String) {
    let mut p = zeroed();
    let ok = GetSystemPowerStatus(&mut p) != 0;
    let mut t = zeroed();
    GetLocalTime(&mut t);
    let h = GetForegroundWindow();
    let mut r = zeroed();
    GetWindowRect(h, &mut r);
    let desk = desktop(h);
    let full = !desk
        && r.left <= 0
        && r.top <= 0
        && r.right >= GetSystemMetrics(0)
        && r.bottom >= GetSystemMetrics(1);
    let w = work();
    let covered = !desk
        && r.left <= w.left + 3
        && r.top <= w.top + 3
        && r.right >= w.right - 3
        && r.bottom >= w.bottom - 3;
    (
        Activity {
            locked,
            saver: ok && p.SystemStatusFlag == 1,
            full,
            covered,
            desktop: desk,
            battery: ok && p.ACLineStatus == 0,
        },
        format!("{:02}:{:02}", t.wHour, t.wMinute),
        if ok && p.BatteryLifePercent <= 100 {
            format!("{}%", p.BatteryLifePercent)
        } else {
            "PC".into()
        },
    )
}
unsafe extern "system" fn collect(h: HWND, l: LPARAM) -> i32 {
    if IsWindowVisible(h) != 0
        && GetWindow(h, GW_OWNER).is_null()
        && GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW == 0
        && GetWindowTextLengthW(h) > 0
    {
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        let mut hidden = 0i32;
        DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut hidden as *mut _ as _, 4);
        if pid != std::process::id()
            && hidden == 0
            && !matches!(
                class(h).as_str(),
                "Progman"
                    | "WorkerW"
                    | "Shell_TrayWnd"
                    | "Shell_SecondaryTrayWnd"
                    | "Windows.UI.Core.CoreWindow"
                    | "#32770"
            )
        {
            (*(l as *mut Vec<HWND>)).push(h)
        }
    }
    1
}
pub unsafe fn windows() -> Vec<HWND> {
    let mut v = vec![];
    EnumWindows(Some(collect), &mut v as *mut _ as _);
    v
}
pub unsafe fn icon(h: HWND) -> HICON {
    let mut ic = GetClassLongPtrW(h, GCLP_HICON);
    if ic == 0 {
        SendMessageTimeoutW(
            h,
            WM_GETICON,
            ICON_BIG as _,
            0,
            SMTO_ABORTIFHUNG,
            15,
            &mut ic,
        );
    }
    if ic == 0 {
        LoadIconW(null_mut(), IDI_APPLICATION)
    } else {
        ic as _
    }
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Accent {
    i: i32,
    flags: u32,
    color: u32,
    animation: i32,
}
#[repr(C)]
struct Attr {
    kind: i32,
    data: *mut Accent,
    len: usize,
}
unsafe fn composition(h: HWND, read: bool, mut a: Accent) -> Option<Accent> {
    let dll = GetModuleHandleW(wide("user32.dll").as_ptr());
    let f = GetProcAddress(
        dll,
        if read {
            c"GetWindowCompositionAttribute".as_ptr().cast()
        } else {
            c"SetWindowCompositionAttribute".as_ptr().cast()
        },
    )?;
    let call: unsafe extern "system" fn(HWND, *mut Attr) -> i32 = std::mem::transmute(f);
    let mut param = Attr {
        kind: 19,
        data: &mut a,
        len: size_of::<Accent>(),
    };
    (call(h, &mut param) != 0).then_some(a)
}
#[derive(Default)]
pub struct Finish {
    saved: HashMap<(usize, u32), (u32, i32)>,
    bars: HashMap<usize, Accent>,
    pub applied: usize,
    pub bar_ok: bool,
}
unsafe fn backdrop(h: HWND, key: u32, i: i32) -> bool {
    DwmSetWindowAttribute(h, key, &i as *const _ as _, 4) >= 0
}
impl Finish {
    pub unsafe fn restore(&mut self) {
        for ((k, key), (pid, i)) in self.saved.drain() {
            let mut p = 0;
            GetWindowThreadProcessId(k as _, &mut p);
            if pid == p {
                backdrop(k as _, key, i);
            }
        }
        for (k, a) in self.bars.drain() {
            if class(k as _).starts_with("Shell_") {
                composition(k as _, false, a);
                PostMessageW(k as _, WM_THEMECHANGED, 0, 0);
            }
        }
        self.applied = 0;
        self.bar_ok = true;
    }
    pub unsafe fn update(&mut self, s: &Settings, v: &[HWND]) {
        if s.bar != 0 {
            // Preserve the original accent before changing any taskbar.
            let mut b = find("Shell_TrayWnd");
            self.bar_ok = !b.is_null();
            while !b.is_null() {
                let current = composition(b, true, Accent::default());
                let target = if s.bar == 1 {
                    Accent {
                        i: 2,
                        color: 0x01000000,
                        ..Default::default()
                    }
                } else {
                    Accent {
                        i: if s.bar == 2 { 2 } else { 4 },
                        flags: 2,
                        color: abgr(crate::art::blend(0x101018, s.color(), 0.41))
                            | ([0x38, 0x70, 0xb0, 0xff][s.get(BarAlpha)] << 24),
                        ..Default::default()
                    }
                };
                self.bars
                    .entry(b as _)
                    .or_insert(current.unwrap_or_default());
                if current.is_none_or(|x| x.i != target.i || x.color != target.color) {
                    self.bar_ok &= composition(b, false, target).is_some()
                }
                b = FindWindowExW(
                    null_mut(),
                    if class(b) == "Shell_TrayWnd" {
                        null_mut()
                    } else {
                        b
                    },
                    wide("Shell_SecondaryTrayWnd").as_ptr(),
                    null(),
                );
            }
        }
        if s.scope == 0 {
            return;
        }
        self.saved.retain(|(k, _), _| IsWindow(*k as _) != 0);
        self.applied = 0;
        for &h in v {
            if s.scope == 1 && !matches!(class(h).as_str(), "CabinetWClass" | "ExploreWClass") {
                continue;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(h, &mut pid);

            // DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_BORDER_COLOR and DWMWA_WINDOW_CORNER_PREFERENCE.
            // Save the actual value of each property before changing it, per owner and handle.
            let props = [
                (38, [2, 3, 4][s.get(Material)], true),
                (
                    34,
                    if s.get(Border) == 1 {
                        abgr(s.color()) as i32
                    } else {
                        -2
                    },
                    s.yes(Border),
                ),
                (33, [0, 2, 3, 1][s.get(Corner)], s.yes(Corner)),
            ];
            let mut ok = false;
            for (key, new, apply) in props {
                if !apply {
                    continue;
                }
                let id = (h as usize, key);
                if self.saved.get(&id).is_some_and(|(p, _)| *p != pid) {
                    self.saved.remove(&id);
                }
                let mut old = if key == 34 { -1 } else { 0i32 };
                let known = DwmGetWindowAttribute(h, key, &mut old as *mut _ as _, 4) >= 0;
                if known && new == old {
                    ok = true;
                    continue;
                }
                if backdrop(h, key, new) {
                    ok = true;
                    self.saved.entry(id).or_insert((pid, old));
                }
            }
            self.applied += ok as usize;
        }
    }
}
pub fn abgr(c: u32) -> u32 {
    (c & 255) << 16 | c & 0xff00 | c >> 16
}
pub unsafe fn pin_icon(path: &str) -> HICON {
    let mut f: SHFILEINFOW = zeroed();
    SHGetFileInfoW(
        wide(path).as_ptr(),
        0,
        &mut f,
        size_of::<SHFILEINFOW>() as _,
        SHGFI_ICON,
    );
    f.hIcon
}
pub unsafe fn stats(last: &mut (u64, u64), cpu: &mut u32, ram: &mut u32) {
    let mut ms: MEMORYSTATUSEX = zeroed();
    ms.dwLength = size_of::<MEMORYSTATUSEX>() as _;
    if GlobalMemoryStatusEx(&mut ms) != 0 {
        *ram = ms.dwMemoryLoad;
    }
    let (mut i, mut k, mut u) = (zeroed(), zeroed(), zeroed());
    if GetSystemTimes(&mut i, &mut k, &mut u) != 0 {
        let value = |n: FILETIME| n.dwLowDateTime as u64 | ((n.dwHighDateTime as u64) << 32);
        let total = value(k) + value(u);
        let idle = value(i);
        let dt = total.saturating_sub(last.0);
        if dt > 0 && last.0 != 0 {
            *cpu = (100 - (idle.saturating_sub(last.1) * 100 / dt).min(100)) as _
        }
        *last = (total, idle)
    }
}
pub unsafe fn date() -> String {
    let mut t = zeroed();
    GetLocalTime(&mut t);
    format!(
        "{}, {} {}",
        ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][t.wDayOfWeek as usize],
        t.wDay,
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
            [t.wMonth as usize - 1]
    )
}
// Register only during a dock hover. DWM owns the live image.
pub struct Preview {
    h: HWND,
    id: isize,
}
impl Preview {
    pub unsafe fn open(src: HWND, dock: HWND, scale: f32) -> Option<Self> {
        if IsWindow(src) == 0 {
            return None;
        }
        let mut bounds = zeroed();
        GetWindowRect(dock, &mut bounds);
        let mut p = zeroed();
        GetCursorPos(&mut p);
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            wide("Static").as_ptr(),
            null(),
            WS_POPUP | 4,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if h.is_null() {
            return None;
        }
        let mut v = Self { h, id: 0 };
        let mut sz: SIZE = zeroed();
        if DwmRegisterThumbnail(h, src, &mut v.id) < 0
            || DwmQueryThumbnailSourceSize(v.id, &mut sz) < 0
            || sz.cx < 1
            || sz.cy < 1
        {
            return None;
        }
        let factor = (scale * 280. / sz.cx as f32)
            .min(scale * 170. / sz.cy as f32)
            .min(1.);
        let w = (sz.cx as f32 * factor).max(1.) as i32;
        let ht = (sz.cy as f32 * factor).max(1.) as i32;
        let x = (p.x - w / 2).max(2).min(GetSystemMetrics(0) - w - 8);
        let mut props: DWM_THUMBNAIL_PROPERTIES = zeroed();
        props.dwFlags = DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION;
        props.fVisible = 1;
        props.rcDestination = RECT {
            left: 3,
            top: 3,
            right: w + 3,
            bottom: ht + 3,
        };
        SetWindowPos(
            h,
            HWND_TOPMOST,
            x,
            bounds.top - ht - 17,
            w + 6,
            ht + 6,
            SWP_NOACTIVATE,
        );
        if DwmUpdateThumbnailProperties(v.id, &props) < 0 {
            return None;
        }
        ShowWindow(h, SW_SHOWNOACTIVATE);
        Some(v)
    }
}
impl Drop for Preview {
    fn drop(&mut self) {
        unsafe {
            if self.id != 0 {
                DwmUnregisterThumbnail(self.id);
            }
            DestroyWindow(self.h);
        }
    }
}
// Only take ownership if we are the program that enabled taskbar auto-hide.
// A pending marker also permits restoration on next launch after an abrupt exit.
#[derive(Default)]
pub struct Taskbar {
    owned: bool,
    checked: bool,
}
impl Taskbar {
    pub unsafe fn update(&mut self, enable: bool) -> bool {
        let path = Settings::slot(0).with_file_name("autohide.restore");
        let mut d: APPBARDATA = zeroed();
        d.cbSize = size_of::<APPBARDATA>() as _;
        d.hWnd = find("Shell_TrayWnd");
        if d.hWnd.is_null() {
            return false;
        }
        if !self.checked {
            self.owned = path.is_file();
            self.checked = true
        }
        if !self.owned && !enable {
            return true;
        }
        let already = SHAppBarMessage(ABM_GETSTATE, &mut d) & ABS_AUTOHIDE as usize != 0;
        if enable {
            if already {
                return true;
            }
            if std::fs::create_dir_all(path.parent().unwrap()).is_err()
                || std::fs::write(&path, "restore visible").is_err()
            {
                return false;
            }
            self.owned = true;
            d.lParam = ABS_AUTOHIDE as isize;
            return SHAppBarMessage(ABM_SETSTATE, &mut d) != 0;
        }
        if already {
            d.lParam = 0;
            if SHAppBarMessage(ABM_SETSTATE, &mut d) == 0 {
                return false;
            }
        }
        let _ = std::fs::remove_file(path);
        self.owned = false;
        true
    }
}
