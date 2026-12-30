mod music;
mod paint;
mod shell;
mod video;
use crate::{model::Opt::*, model::*, ui::*};
use std::{
    cell::RefCell,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    sync::mpsc::{Receiver, Sender},
    time::{Duration, Instant},
};
use windows::Win32::System::Com::*;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{
        LibraryLoader::*, Power::*, ProcessStatus::*, RemoteDesktop::*, SystemInformation::*,
        Threading::*,
    },
    UI::{
        Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*,
        WindowsAndMessaging::*,
    },
};
const VIDEO_EVT: u32 = WM_APP + 1;
const TRAY: u32 = WM_APP + 2;
const PICK: u32 = WM_APP + 4;
const WAKE: u32 = WM_APP + 3;
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
const CLASS: &str = "Halo.Desktop.Control.v1";
const ZOOM_TIMER: usize = 5;
const PEEK_TIMER: usize = 4;
const EYES: usize = 3;
const COLOR: u32 = WM_APP + 5;
const FRAME: usize = 2;
const PULSE: usize = 1;
thread_local! {static STATE:RefCell<Option<Halo>>=const{RefCell::new(None)};}
unsafe fn redraw(h: HWND) {
    InvalidateRect(h, null(), 0);
}
unsafe fn get_icon() -> HICON {
    let icon = LoadIconW(GetModuleHandleW(null()), 1 as _);
    if icon.is_null() {
        LoadIconW(null_mut(), IDI_APPLICATION)
    } else {
        icon
    }
}
unsafe fn tray(h: HWND, add: bool) {
    let mut n: NOTIFYICONDATAW = zeroed();
    n.cbSize = size_of::<NOTIFYICONDATAW>() as _;
    n.hWnd = h;
    n.uID = 1;
    n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    n.uCallbackMessage = TRAY;
    n.hIcon = get_icon();
    let t = wide("Halo Desktop  •  Ctrl + Alt + H");
    n.szTip[..t.len()].copy_from_slice(&t);
    Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &n);
}
unsafe fn choose(h: HWND, kind: usize) -> Option<String> {
    let mut p = vec![0u16; 32768];
    let filter = wide(if kind == 2 {
        "Applications (*.exe)\0*.exe\0"
    } else if kind == 1 {
        "Timed lyrics (*.lrc)\0*.lrc\0"
    } else {
        "Videos (*.mp4, *.m4v, *.mov, *.wmv)\0*.mp4;*.m4v;*.mov;*.wmv\0"
    });
    let mut o: OPENFILENAMEW = zeroed();
    o.lStructSize = size_of::<OPENFILENAMEW>() as _;
    o.hwndOwner = h;
    o.lpstrFile = p.as_mut_ptr();
    o.nMaxFile = p.len() as _;
    o.lpstrFilter = filter.as_ptr();
    o.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER;
    if GetOpenFileNameW(&mut o) == 0 {
        None
    } else {
        Some(String::from_utf16_lossy(
            &p[..p.iter().position(|c| *c == 0)?],
        ))
    }
}
fn read_lines(path: &str) -> Lines {
    if path.is_empty() {
        return vec![];
    }
    use std::io::Read;
    let mut t = String::new();
    if let Ok(f) = std::fs::File::open(path) {
        if f.take(1048577).read_to_string(&mut t).is_ok() && t.len() <= 1048576 {
            return parse_lrc(&t);
        }
    }
    vec![]
}
struct Halo {
    s: Settings,
    zoom: [f32; 20],
    thumb: Option<shell::Preview>,
    bar_state: shell::Taskbar,
    hw: [HWND; 5],
    scale: f32,
    hits: [Vec<(Box4, Act)>; 5],
    hot: [Option<Act>; 5],
    paused: bool,
    locked: bool,
    notice: String,
    picked: Option<String>,
    finish: shell::Finish,
    apps: Vec<(HWND, HICON)>,
    wall: Option<video::Video>,
    act: Activity,
    clock: String,
    battery: String,
    track: music::Track,
    tx: Sender<bool>,
    rx: Receiver<music::Track>,
    listening: bool,
    lyrics: Lines,
    line: Option<usize>,
    transition: Instant,
    focus: Option<Instant>,
    expanded: bool,
    open_until: Instant,
    amount: f32,
    pill_size: (i32, i32),
    refresh: Instant,
    taskbar_created: u32,
    frame: bool,
    pulse: u32,
    page: usize,
    history: Vec<Settings>,
    saved: [bool; 3],
    pin_icons: Vec<HICON>,
    scene: Option<video::SceneWindow>,
    rotation: Instant,
    cpu: u32,
    ram: u32,
    stat_base: (u64, u64),
    date: String,
    gaze: (f32, f32),
    openness: f32,
    blinking: bool,
    eye_running: bool,
    pressed: Option<Act>,
    confirm: Option<(usize, Instant)>,
    layout_dirty: bool,
}
impl Halo {
    unsafe fn init(hw: [HWND; 5]) -> Self {
        let (tx, rx) = music::monitor();
        let mut s = if GetAsyncKeyState(VK_SHIFT as i32) < 0 {
            Settings::default()
        } else {
            Settings::load()
        };
        let lyrics = read_lines(&s.lyrics);
        if lyrics.is_empty() {
            s.lyrics.clear();
            s.song.clear()
        }
        let now = Instant::now();
        Self {
            s,
            zoom: [0.; 20],
            thumb: None,
            bar_state: Default::default(),
            hw,
            scale: 1.,
            hits: Default::default(),
            hot: [None; 5],
            paused: false,
            locked: false,
            notice: String::new(),
            picked: None,
            finish: Default::default(),
            apps: vec![],
            wall: None,
            act: Default::default(),
            clock: String::new(),
            battery: String::new(),
            track: Default::default(),
            tx,
            rx,
            listening: false,
            lyrics,
            line: None,
            transition: now,
            focus: None,
            expanded: false,
            open_until: now,
            amount: 0.,
            pill_size: (198, 36),
            refresh: now,
            taskbar_created: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            frame: false,
            pulse: 0,
            page: 0,
            history: vec![],
            saved: std::array::from_fn(|i| Settings::slot(i).exists()),
            pin_icons: vec![],
            scene: None,
            rotation: now,
            cpu: 0,
            ram: 0,
            stat_base: (0, 0),
            date: shell::date(),
            gaze: (0., 0.),
            openness: 1.,
            blinking: false,
            eye_running: false,
            pressed: None,
            confirm: None,
            layout_dirty: true,
        }
    }
    fn px(&self, i: i32) -> i32 {
        (i as f32 * self.scale).round() as i32
    }
    unsafe fn place(&self, i: usize, x: i32, y: i32, w: i32, h: i32, rad: i32) {
        let hwnd = self.hw[i];
        let (cx, cy) = (self.px(w), self.px(h));
        let mut old = zeroed();
        GetWindowRect(hwnd, &mut old);
        if self.layout_dirty
            || old.left != x
            || old.top != y
            || old.right - x != cx
            || old.bottom - y != cy
        {
            let r = self.px(rad * 2);
            let region = if i == 2 && self.s.yes(Islands) {
                let (a, c, _, _, gap) = self.s.dock_dims(self.apps.len());
                let region = CreateRoundRectRgn(self.px(a), 0, self.px(a + c) + 1, cy + 1, r, r);
                for (left, right) in [(0, a - gap), (a + c + gap, w)] {
                    if right > left {
                        let p =
                            CreateRoundRectRgn(self.px(left), 0, self.px(right) + 1, cy + 1, r, r);
                        CombineRgn(region, region, p, RGN_OR);
                        DeleteObject(p);
                    }
                }
                region
            } else if rad == 0 {
                CreateRectRgn(0, 0, cx + 1, cy + 1)
            } else {
                let region = CreateRoundRectRgn(0, 0, cx + 1, cy + 1, r, r);
                if i == 1 && self.s.get(Edge) == 1 {
                    let p = CreateRectRgn(0, 0, cx + 1, cy / 2);
                    CombineRgn(region, region, p, RGN_OR);
                    DeleteObject(p);
                }
                region
            };
            if SetWindowRgn(hwnd, region, 0) == 0 {
                DeleteObject(region);
            }
            SetWindowPos(
                hwnd,
                if i == 0 { HWND_TOP } else { HWND_TOPMOST },
                x,
                y,
                cx,
                cy,
                SWP_NOACTIVATE | if i == 0 { SWP_NOZORDER } else { 0 },
            );
            redraw(hwnd);
        }
    }
    unsafe fn center(&mut self) {
        let r = shell::work();
        self.scale = (GetDpiForSystem() as f32 / 96.)
            .min((r.right - r.left - 12) as f32 / PW as f32)
            .min((r.bottom - r.top - 8) as f32 / (PH + 146) as f32)
            .max(0.5);
        self.place(
            0,
            (r.left + r.right - self.px(PW)) / 2,
            (r.top + r.bottom - self.px(PH)) / 2 - self.px(7),
            PW,
            PH,
            20,
        )
    }
    unsafe fn show(&self) {
        ShowWindow(self.hw[0], SW_SHOW);
        SetForegroundWindow(self.hw[0]);
        redraw(self.hw[0]);
    }
    unsafe fn zoom_step(&mut self) {
        let target = match self.hot[2] {
            Some(Act::Start) => Some(0),
            Some(Act::Folder) => Some(1),
            Some(Act::Open) => Some(2),
            Some(Act::Launch(i)) => Some(3 + i),
            Some(Act::App(i)) => Some(3 + self.s.pins.len() + i),
            _ => None,
        };
        let mut moving = false;
        for (j, n) in self.zoom.iter_mut().enumerate() {
            let goal = if self.s.yes(Zoom) {
                match target.map(|x| x.abs_diff(j)) {
                    Some(0) => 1.,
                    Some(1) => 0.34,
                    _ => 0.,
                }
            } else {
                0.
            };
            if self.s.motion && !self.s.yes(Thrift) && !self.act.saver && (*n - goal).abs() > 0.04 {
                *n += 0.38 * (goal - *n);
                moving = true
            } else {
                *n = goal
            }
        }
        redraw(self.hw[2]);
        if moving {
            SetTimer(self.hw[0], ZOOM_TIMER, 16, None);
        } else {
            KillTimer(self.hw[0], ZOOM_TIMER);
        }
    }
    unsafe fn overlays(&mut self) {
        let visible = !self.paused && !self.act.full && !self.locked;
        let r = shell::work();
        let sw = r.right - r.left;
        let s = &self.s;
        let lyrics = self
            .line
            .and_then(|i| self.lyrics.get(i))
            .is_some_and(|v| !v.1.is_empty());
        let active = [
            false,
            s.notch && visible,
            s.dock
                && visible
                && match s.get(Auto) {
                    1 => self.act.desktop,
                    2 => !self.act.covered,
                    _ => true,
                },
            visible && s.yes(Widget) && (self.act.desktop || s.yes(Pin)),
            visible && lyrics && s.yes(Lyric),
        ];
        let mut panel: RECT = zeroed();
        let panel_front = IsWindowVisible(self.hw[0]) != 0 && GetForegroundWindow() == self.hw[0];
        if panel_front {
            GetWindowRect(self.hw[0], &mut panel);
        }
        for (i, show) in active.iter().copied().enumerate().skip(1) {
            let hw = self.hw[i];
            if !show {
                if IsWindowVisible(hw) != 0 {
                    ShowWindow(hw, SW_HIDE);
                }
                continue;
            }
            let (x, y, w, h, rad) = match i {
                1 => {
                    let show_line = lyrics && s.get(Lyric) != 1;
                    let base = if show_line {
                        396
                    } else {
                        [152, 206, 276][s.get(Width)]
                    };
                    let height = if show_line { 78 } else { 46 };
                    let w = base + ((396 - base) as f32 * self.amount).round() as i32;
                    let h = height + ((146 - height) as f32 * self.amount).round() as i32;
                    self.pill_size = (w, h);
                    let x = match s.get(Anchor) {
                        0 => r.left + self.px(18),
                        2 => r.right - self.px(w + 18),
                        _ => (r.left + r.right - self.px(w)) / 2,
                    };
                    (
                        x,
                        r.top + self.px(if s.get(Edge) == 1 { 0 } else { 7 }),
                        w,
                        h,
                        [23, 16, 10][s.get(Edge)],
                    )
                }
                2 => {
                    let (_, _, w, h, _) = s.dock_dims(self.apps.len());
                    (
                        r.left + (sw - self.px(w)) / 2,
                        r.bottom - self.px(h + [4, 12, 24][s.get(Gap)]),
                        w,
                        h,
                        18,
                    )
                }
                3 => {
                    let pos = s.get(Place);
                    let x = if pos % 2 == 0 {
                        r.left + self.px(20)
                    } else {
                        r.right - self.px(288)
                    };
                    let y = match pos / 2 {
                        0 => r.top + self.px(88),
                        1 => (r.top + r.bottom - self.px(108)) / 2,
                        _ => r.bottom - self.px(220),
                    };
                    (x, y, 268, 108, [24, 10, 0][s.get(Shape)])
                }
                _ => {
                    let h = if s.yes(NextLine) { 96 } else { 64 };
                    let y = match s.get(LinePos) {
                        0 => r.top + self.px(if self.expanded { 162 } else { 96 }),
                        1 => (r.top + r.bottom - self.px(h)) / 2,
                        _ => r.bottom - self.px(h + 106),
                    };
                    (r.left + (sw - self.px(650)) / 2, y, 650, h, 20)
                }
            };
            if panel_front
                && i >= 2
                && x < panel.right
                && x + self.px(w) > panel.left
                && y < panel.bottom
                && y + self.px(h) > panel.top
            {
                if IsWindowVisible(hw) != 0 {
                    ShowWindow(hw, SW_HIDE);
                }
                continue;
            }
            self.place(i, x, y, w, h, rad);
            if IsWindowVisible(hw) == 0 {
                ShowWindow(hw, SW_SHOWNOACTIVATE);
                redraw(hw)
            }
        }
        if IsWindowVisible(self.hw[2]) == 0 {
            self.thumb = None;
            self.hot[2] = None;
            self.zoom = [0.; 20];
            KillTimer(self.hw[0], ZOOM_TIMER);
        }
        let animate = active[1]
            && s.motion
            && !s.yes(Thrift)
            && !self.act.saver
            && s.get(Face) != 3
            && (s.yes(Blink) || s.yes(Follow));
        if animate != self.eye_running {
            self.eye_running = animate;
            if animate {
                SetTimer(self.hw[0], EYES, 92, None);
            } else {
                KillTimer(self.hw[0], EYES);
                self.gaze = (0., 0.);
                self.openness = 1.;
                redraw(self.hw[1]);
            }
        }
    }
    unsafe fn eyes(&mut self) {
        let t = GetTickCount64();
        let op = if self.s.yes(Blink) { blink(t) } else { 1. };
        let mut p = zeroed();
        GetCursorPos(&mut p);
        let mut b = zeroed();
        GetWindowRect(self.hw[1], &mut b);
        let gaze = if self.s.yes(Follow) {
            (
                ((p.x - (b.left + b.right) / 2) as f32 / (GetSystemMetrics(0) as f32 * 0.37))
                    .clamp(-1., 1.),
                ((p.y - b.top) as f32 / (GetSystemMetrics(1) as f32 * 0.68) - 0.32).clamp(-1., 1.),
            )
        } else {
            (0., 0.)
        };
        let fast = t % 4850 < 250 && self.s.yes(Blink);
        if fast != self.blinking {
            self.blinking = fast;
            SetTimer(self.hw[0], EYES, if fast { 24 } else { 85 }, None);
        }
        if self.openness != op
            || (self.gaze.0 - gaze.0).abs() > 0.04
            || (self.gaze.1 - gaze.1).abs() > 0.04
        {
            self.openness = op;
            self.gaze = gaze;
            redraw(self.hw[1])
        }
    }
    unsafe fn paint(&mut self, i: usize, dc: HDC) {
        let p = paint::Paint {
            dc,
            k: self.scale,
            apps: &self.apps,
            pins: &self.pin_icons,
        };
        let mut v = View::new(&p, self.hot[i], &self.s);
        let t = &self.track;
        let line = self.line.and_then(|i| self.lyrics.get(i));
        let lyric = line.map_or("", |l| l.1.as_str());
        let next = self.line.and_then(|i| self.lyrics.get(i + 1));
        let remaining = self
            .focus
            .map(|e| {
                let s = e.saturating_duration_since(Instant::now()).as_secs();
                format!("{:02}:{:02}", s / 60, s % 60)
            })
            .unwrap_or_default();
        let pos = t.position();
        let progress = if t.end > 0 {
            (pos as f32 / t.end as f32).clamp(0., 1.)
        } else {
            0.
        };
        let fade =
            if self.s.motion && !self.s.yes(Thrift) && self.s.get(LineFx) != 0 && !self.act.saver {
                (self.transition.elapsed().as_secs_f32() * 4.8).min(1.)
            } else {
                1.
            };
        let song = if t.artist.is_empty() {
            t.title.clone()
        } else {
            format!("{}   ·   {}", t.title, t.artist)
        };
        let start = line.map_or(0, |l| l.0);
        let end = next.map_or(start + 4000, |l| l.0);
        let pct =
            ((pos + self.s.offset - start) as f32 / (end - start).max(1) as f32).clamp(0., 1.);
        let mut info = Info {
            zoom: self.zoom,
            page: self.page,
            paused: self.paused,
            song: &song,
            timer: &remaining,
            lyric,
            cpu: self.cpu,
            ram: self.ram,
            time: &self.clock,
            date: &self.date,
            battery: &self.battery,
            stored: self.saved,
            ..Default::default()
        };
        match i {
            0 => {
                let mut m: PROCESS_MEMORY_COUNTERS = zeroed();
                m.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as _;
                K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m, m.cb);
                let mem = format!("{:.1} MiB   ·   Memory", m.WorkingSetSize as f64 / 1048576.);
                let video = if self.paused {
                    "Paused"
                } else if self.s.yes(Art) {
                    NAMES[self.s.get(Scene)]
                } else if !self.s.video {
                    "Windows wallpaper"
                } else if self.s.video_pause(self.act) {
                    "Paused for power or visibility"
                } else if let Some(w) = &self.wall {
                    if !w.ready {
                        "Loading video…"
                    } else if w.limited {
                        "Playing   ·   Speed unavailable"
                    } else {
                        "Playing local video"
                    }
                } else {
                    "Waiting for desktop"
                };
                let glass = if self.s.scope == 0 {
                    "Window effects off".into()
                } else if self.finish.applied == 0 {
                    "No compatible windows found".into()
                } else {
                    format!("Windows accepting effects   ·   {}", self.finish.applied)
                };
                info.msg = if !self.notice.is_empty() {
                    &self.notice
                } else if self.page == 2 && self.s.bar != 0 && !self.finish.bar_ok {
                    "Windows did not accept this taskbar finish."
                } else {
                    ""
                };
                info.glass = &glass;
                info.video = video;
                info.mem = &mem;
                v.panel(&info)
            }
            1 => v.pill(
                self.pill_size.0,
                self.pill_size.1,
                &info,
                t.playing,
                progress,
                fade,
                self.gaze,
                self.openness,
                pct,
            ),
            2 => v.dock(self.apps.len(), &info),
            3 => v.widget(&info),
            _ => v.strip(lyric, next.map_or("", |l| l.1.as_str()), fade, pct),
        }
        self.hits[i] = v.hits
    }
    unsafe fn save(&mut self) {
        if self.s.save().is_err() {
            self.notice = "Could not save preferences".into()
        }
    }
    unsafe fn fail_video(&mut self) {
        self.wall = None;
        self.s.video = false;
        self.notice = "Video failed. Try a local H.264 MP4.".into();
        self.save();
        redraw(self.hw[0]);
    }
    unsafe fn sync(&mut self) {
        let on = (self.s.notch || self.s.yes(Lyric))
            && self.s.yes(Media)
            && !self.paused
            && !self.locked;
        self.layout_dirty = true;
        for i in 1..5 {
            SetLayeredWindowAttributes(
                self.hw[i],
                0,
                [192, 230, 255][self.s.get(Depth)],
                LWA_ALPHA,
            );
        }
        if self.paused || !self.s.yes(Art) || self.locked {
            self.scene = None;
        }
        if on != self.listening {
            self.listening = on;
            let _ = self.tx.send(on);
            if !on {
                self.track = Default::default();
                self.line = None;
            } else {
                let _ = self.rx.try_recv();
            }
        }
        if self.paused || !self.s.video || self.locked {
            self.wall = None
        }
        self.thumb = None;
        KillTimer(self.hw[0], PEEK_TIMER);
        if !self
            .bar_state
            .update(!self.paused && self.s.dock && self.s.yes(HideBar))
        {
            self.notice = "Taskbar auto-hide unavailable.".into()
        }
        self.refresh = Instant::now();
        self.tick();
        self.layout_dirty = false;
        for h in self.hw {
            redraw(h)
        }
    }
    unsafe fn animate(&mut self) {
        if !self.frame {
            self.frame = true;
            SetTimer(self.hw[0], FRAME, 16, None);
        }
    }
    unsafe fn step(&mut self) {
        let goal = if self.expanded { 1. } else { 0. };
        if self.amount != goal {
            let delta = if self.s.motion && !self.act.saver && !self.s.yes(Thrift) {
                0.115
            } else {
                1.
            };
            self.amount += (goal - self.amount).clamp(-delta, delta);
            self.overlays()
        }
        redraw(self.hw[1]);
        redraw(self.hw[4]);
        if self.amount == goal
            && (self.act.saver
                || !self.s.motion
                || self.s.yes(Thrift)
                || self.transition.elapsed().as_millis() > 220)
        {
            KillTimer(self.hw[0], FRAME);
            self.frame = false
        }
    }
    unsafe fn tick(&mut self) {
        let now = Instant::now();
        let (act, mut clock, battery) = shell::status(self.locked);
        if self.s.yes(Seconds) {
            let mut time = zeroed();
            GetLocalTime(&mut time);
            clock.push_str(&format!(":{:02}", time.wSecond));
        }
        let clock = clock_format(&clock, self.s.yes(Hours));
        if (self.paused || self.locked) && IsWindowVisible(self.hw[0]) == 0 {
            self.act = act;
            self.overlays();
            KillTimer(self.hw[0], PULSE);
            self.pulse = 0;
            return;
        }
        let prev = self.act;
        let mut changed =
            clock != self.clock || battery != self.battery || self.act.full != act.full;
        let time_changed = changed;
        self.clock = clock;
        self.battery = battery;
        self.act = act;
        let due = CYCLE[self.s.get(Cycle)] * 60;
        if !self.paused && !act.locked {
            if due > 0
                && self.rotation.elapsed().as_secs() >= due
                && !act.full
                && !act.covered
                && !act.saver
            {
                let old = self.s.file.clone();
                self.s.rotation();
                self.rotation = now;
                if self.s.file != old {
                    self.wall = None
                }
                self.save();
                redraw(self.hw[0]);
            }
            if self.s.yes(Art)
                && self
                    .scene
                    .as_ref()
                    .is_none_or(|w| w.id != self.s.get(Scene) || IsWindow(w.h) == 0)
            {
                self.scene = None;
                self.scene = video::SceneWindow::new(self.s.get(Scene));
                if self.scene.is_none() {
                    self.s.set(Art, 0);
                    self.notice = "Scene host unavailable. Windows wallpaper restored.".into();
                    self.save();
                    redraw(self.hw[0]);
                }
            }
        }
        if self.s.video && self.s.video_pause(act) != self.s.video_pause(prev) {
            redraw(self.hw[0]);
        }
        // Avoid allocating a decoder at all if the wallpaper starts out covered.
        if !self.paused && self.s.video && self.wall.is_none() && !self.s.video_pause(act) {
            self.wall = video::Video::start(self.hw[0], &self.s.file);
            if self.wall.is_none() {
                self.fail_video()
            }
        }
        if self.wall.as_mut().is_some_and(|w| !w.update(act, &self.s)) {
            self.fail_video()
        }
        if now >= self.refresh {
            self.refresh = now + Duration::from_secs(3);
            if !self.paused && !self.locked {
                self.date = shell::date();
                if (self.s.dock && self.s.yes(Stats)) || self.s.get(Widget) == 2 {
                    shell::stats(&mut self.stat_base, &mut self.cpu, &mut self.ram);
                    redraw(self.hw[2]);
                    redraw(self.hw[3]);
                }
                let mut v = if self.s.scope != 0 || (self.s.dock && !act.full) {
                    shell::windows()
                } else {
                    vec![]
                };
                self.finish.update(&self.s, &v);
                if self.s.dock && !act.full {
                    let (_, _, min, _, _) = self.s.dock_dims(0);
                    let room = (GetSystemMetrics(0) as f32 / self.scale) as i32 - min - 20;
                    v.truncate((room.max(0) / [38, 46, 54][self.s.get(Size)]).min(12) as usize);
                    v.sort_by_key(|h| *h as usize);
                    if !v.iter().copied().eq(self.apps.iter().map(|a| a.0)) {
                        self.thumb = None;
                        self.hot[2] = None;
                        self.apps = v.into_iter().map(|h| (h, shell::icon(h))).collect();
                        redraw(self.hw[2]);
                    }
                }
            }
            if IsWindowVisible(self.hw[0]) != 0 {
                redraw(self.hw[0])
            }
        }
        if let Some(end) = self.focus {
            changed = true;
            if now >= end {
                self.focus = None;
                windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(0x40);
                self.notice = "Focus session complete".into();
                self.show();
            }
        }
        if self.listening {
            if let Ok(t) = self.rx.try_recv() {
                changed |= self.track.title != t.title
                    || self.track.playing != t.playing
                    || self.track.artist != t.artist;
                let key = t.key();
                if !key.is_empty() && self.track.key() != key {
                    if let Some((_, path, offset)) = self.s.book.iter().find(|(k, _, _)| k == &key)
                    {
                        self.s.lyrics = path.clone();
                        self.s.offset = *offset;
                        self.s.song = key;
                        self.lyrics = read_lines(&self.s.lyrics);
                        self.line = None;
                    } else if !self.s.song.is_empty() && self.s.song != key {
                        self.s.lyrics.clear();
                        self.s.song.clear();
                        self.lyrics.clear();
                        self.s.offset = 0;
                        self.line = None;
                    }
                    self.notice.clear();
                }
                self.track = t;
            }
            if !self.lyrics.is_empty() && self.s.song.is_empty() && !self.track.title.is_empty() {
                self.s.song = self.track.key();
                self.s.remember();
                self.save()
            }
            let index = if !self.lyrics.is_empty()
                && !self.track.title.is_empty()
                && self.s.song == self.track.key()
            {
                line_at(&self.lyrics, self.track.position() + self.s.offset)
            } else {
                None
            };
            if index != self.line {
                self.line = index;
                self.transition = now;
                changed = true;
                if self.s.motion && !self.s.yes(Thrift) && !act.saver && !act.full {
                    self.animate()
                }
            }
            changed |= self.track.playing;
        }
        if self.expanded && now >= self.open_until {
            let mut pt = zeroed();
            GetCursorPos(&mut pt);
            let mut r = zeroed();
            GetWindowRect(self.hw[1], &mut r);
            if PtInRect(&r, pt) == 0 {
                self.expanded = false;
                self.animate()
            }
        }
        if changed && !act.full && !self.locked {
            if self.s.notch {
                redraw(self.hw[1]);
            }
            if self.s.yes(Lyric) {
                redraw(self.hw[4]);
            }
            if time_changed || self.focus.is_some() {
                redraw(self.hw[3]);
                redraw(self.hw[2]);
            }
            if ((self.page == 4 && self.transition.elapsed().as_millis() < 110)
                || (self.page == 5 && time_changed))
                && IsWindowVisible(self.hw[0]) != 0
            {
                redraw(self.hw[0]);
            }
        }
        self.overlays();
        let timed = self.listening
            && self.track.playing
            && !self.lyrics.is_empty()
            && self.s.song == self.track.key();
        let period = interval(
            &self.s,
            act,
            self.paused,
            self.expanded,
            timed,
            self.focus.is_some(),
        );
        if self.pulse != period {
            self.pulse = period;
            SetTimer(self.hw[0], PULSE, period, None);
        }
    }
    unsafe fn refresh_icons(&mut self) {
        for icon in self.pin_icons.drain(..) {
            if !icon.is_null() {
                DestroyIcon(icon);
            }
        }
        self.pin_icons = self.s.pins.iter().map(|p| shell::pin_icon(p)).collect();
    }
    unsafe fn apply_change(&mut self, old: Settings, undo: bool) {
        if self.s != old {
            if old.pins != self.s.pins {
                self.refresh_icons()
            }
            if old.file != self.s.file {
                self.wall = None
            }
            if old.lyrics != self.s.lyrics {
                self.line = None;
                self.lyrics = read_lines(&self.s.lyrics);
            }
            if old.video != self.s.video
                || old.file != self.s.file
                || self.s.get(Cycle) != old.get(Cycle)
                || self.s.get(Scene) != old.get(Scene)
            {
                self.rotation = Instant::now()
            }
            if self.s.scope != old.scope
                || self.s.bar != old.bar
                || self.s.color() != old.color()
                || [Border, Material, Corner, BarAlpha]
                    .iter()
                    .any(|&k| old.get(k) != self.s.get(k))
            {
                self.finish.restore()
            }
            if !undo {
                if self.history.len() >= 16 {
                    self.history.remove(0);
                }
                self.history.push(old);
            }
            self.save();
        }
        self.sync()
    }
    unsafe fn action(&mut self, a: Act) {
        use Act::*;
        let h = self.hw[0];
        self.notice.clear();
        if !matches!(a, Save(_)) {
            self.confirm = None
        }
        if self.picked.is_none()
            && (matches!(a, Lrc | Browse | PickPin) || (a == Video && self.s.file.is_empty()))
        {
            if a == PickPin && self.s.pins.len() >= 4 {
                self.notice = "Remove one pin before adding another.".into();
                redraw(h);
                return;
            }
            PostMessageW(
                h,
                PICK,
                if a == PickPin {
                    2
                } else if a == Lrc {
                    1
                } else {
                    0
                },
                0,
            );
            return;
        }
        let old = self.s.clone();
        match a {
            Tab(p) => {
                self.page = p;
                self.hot[0] = None;
                self.hits[0].clear();
                redraw(h);
                return;
            }
            Open => {
                self.show();
                return;
            }
            Hide => {
                ShowWindow(h, SW_HIDE);
                crate::art::free();
                return;
            }
            Folder | WindowsBar | System => {
                let path = match a {
                    WindowsBar => "ms-settings:taskbar",
                    System => "taskmgr.exe",
                    _ => "explorer.exe",
                };
                ShellExecuteW(
                    null_mut(),
                    null(),
                    wide(path).as_ptr(),
                    null(),
                    null(),
                    SW_SHOW,
                );
                return;
            }
            Start | Prev | Play | Next => {
                let key = match a {
                    Start => VK_LWIN,
                    Prev => VK_MEDIA_PREV_TRACK,
                    Play => VK_MEDIA_PLAY_PAUSE,
                    _ => VK_MEDIA_NEXT_TRACK,
                } as u8;
                keybd_event(key, 0, KEYEVENTF_EXTENDEDKEY, 0);
                keybd_event(key, 0, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP, 0);
                return;
            }
            App(i) => {
                self.thumb = None;
                if let Some(&(hw, _)) = self.apps.get(i) {
                    if IsWindow(hw) != 0 {
                        if GetForegroundWindow() == hw {
                            ShowWindowAsync(hw, SW_MINIMIZE);
                        } else {
                            if IsIconic(hw) != 0 {
                                ShowWindowAsync(hw, SW_RESTORE);
                            }
                            SetForegroundWindow(hw);
                        }
                    }
                }
                return;
            }
            Launch(i) => {
                if let Some(path) = self.s.pins.get(i) {
                    if local_exe(path)
                        && std::path::Path::new(path).is_file()
                        && ShellExecuteW(
                            null_mut(),
                            null(),
                            wide(path).as_ptr(),
                            null(),
                            null(),
                            SW_SHOWNORMAL,
                        ) as usize
                            > 32
                    {
                        return;
                    }
                    self.notice = "Program unavailable. Remove it and pin the new location.".into();
                    self.show();
                }
                return;
            }
            PickPin => {
                if let Some(path) = self.picked.take() {
                    if !local_exe(&path)
                        || self.s.pins.len() >= 4
                        || self.s.pins.iter().any(|p| p.eq_ignore_ascii_case(&path))
                    {
                        self.notice = "Select a new local .exe program. Four pins maximum.".into()
                    } else {
                        self.s.pins.push(path);
                        self.s.dock = true
                    }
                }
            }
            Remove(i) => {
                if i < self.s.pins.len() {
                    self.s.pins.remove(i);
                }
            }
            Screen => {
                self.s.notch = true;
                self.paused = false;
                self.expanded = true;
                self.open_until = Instant::now() + Duration::from_secs(3);
                self.animate()
            }
            Focus | StartFocus => {
                if self.focus.is_some() {
                    self.focus = None
                } else {
                    self.focus =
                        Some(Instant::now() + Duration::from_secs(60 * MINS[self.s.get(Timer)]));
                    if a == StartFocus {
                        self.s.set(Widget, 3)
                    }
                    self.paused = false
                }
            }
            Accent(i) => self.s.accent = i,
            Custom => {
                PostMessageW(h, COLOR, self.s.color() as _, 0);
                return;
            }
            Motion => self.s.motion = !self.s.motion,
            Bar(i) => self.s.bar = i,
            Scope(i) => self.s.scope = i,
            Dock => {
                self.s.dock = !self.s.dock;
                if !self.s.dock {
                    self.s.set(HideBar, 0)
                }
            }
            Notch => {
                self.s.notch = !self.s.notch;
                self.expanded = false;
                self.amount = 0.
            }
            Set(k, v) => {
                self.s.set(k, v);
                if k == Material {
                    self.s.acrylic = v == 1
                }
                if k == Face {
                    self.s.notch = true
                }
                if k == Lyric && v == 0 {
                    self.s.notch = true
                }
            }
            ToggleOpt(k) => {
                self.s.set(k, (!self.s.yes(k)) as usize);
                if k == HideBar && self.s.yes(k) {
                    self.s.dock = true
                }
            }
            Wall(i) => self.s.use_scene(i),
            Original => {
                self.s.video = false;
                self.s.set(Art, 0)
            }
            Video if !self.s.file.is_empty() => {
                self.s.video = true;
                self.s.set(Art, 0)
            }
            Video | Browse => {
                if let Some(path) = self.picked.take() {
                    if !self.s.playlist.contains(&path) && self.s.playlist.len() >= 12 {
                        self.notice = "The playlist is full. Clear it to make another.".into()
                    } else {
                        if !self.s.playlist.contains(&path) {
                            self.s.playlist.push(path.clone())
                        }
                        self.s.file = path;
                        self.wall = None;
                        self.s.video = true;
                        self.s.set(Art, 0)
                    }
                }
            }
            Forward => {
                self.s.rotation();
                self.rotation = Instant::now();
                if !self.s.video && !self.s.yes(Art) {
                    self.notice = "Choose Scene or Video first.".into()
                }
            }
            ClearList => {
                self.s.playlist.clear();
                self.s.file.clear();
                self.s.video = false;
                self.notice = "Playlist cleared. Your files are unchanged.".into()
            }
            Eco => self.s.eco = !self.s.eco,
            Audio => self.s.audio = !self.s.audio,
            Lrc => {
                if let Some(path) = self.picked.take() {
                    let l = read_lines(&path);
                    if l.is_empty() {
                        self.notice = "Choose a UTF-8 LRC with timestamps under 1 MiB.".into()
                    } else {
                        self.s.lyrics = path;
                        self.s.offset = 0;
                        self.s.song = if self.listening {
                            self.track.key()
                        } else {
                            String::new()
                        };
                        self.s.remember();
                        self.notice = if self.s.song.is_empty() {
                            "Waiting for the next song"
                        } else {
                            "Lyrics linked to the current song"
                        }
                        .into();
                        self.s.set(Media, 1);
                        if self.s.get(Lyric) == 0 {
                            self.s.notch = true
                        }
                        self.line = None;
                        self.lyrics = l;
                    }
                }
            }
            Unload => {
                self.s.book.retain(|(k, _, _)| k != &self.s.song);
                self.s.lyrics.clear();
                self.s.song.clear();
                self.lyrics.clear();
                self.s.offset = 0;
                self.line = None
            }
            Earlier | Later => {
                self.s.offset =
                    (self.s.offset + if a == Later { 100 } else { -100 }).clamp(-30000, 30000);
                self.s.remember()
            }
            Undo => {
                if let Some(cfg) = self.history.pop() {
                    self.s = cfg;
                    self.notice = "Previous settings restored.".into()
                } else {
                    self.notice = "No earlier changes in this session.".into()
                }
            }
            Preset(i) => {
                self.s.preset(i);
                self.paused = false;
                self.notice = "Setup applied. Undo restores your last setup.".into()
            }
            Save(i) => {
                if self.saved[i]
                    && !self
                        .confirm
                        .is_some_and(|(j, until)| j == i && Instant::now() < until)
                {
                    self.confirm = Some((i, Instant::now() + Duration::from_secs(5)));
                    self.notice = format!(
                        "Click Save again within 5 seconds to replace profile {}.",
                        i + 1
                    );
                } else {
                    self.confirm = None;
                    if self.s.store(i).is_ok() {
                        self.saved[i] = true;
                        self.notice = format!("Profile {} saved.", i + 1)
                    } else {
                        self.notice = "Could not save this profile.".into()
                    }
                }
                redraw(h);
                return;
            }
            Load(i) => {
                if let Some(c) = Settings::recall(i) {
                    self.s = c;
                    self.paused = false;
                    self.notice = format!("Profile {} applied.", i + 1)
                } else {
                    self.notice = "Save a setup to this slot first.".into()
                }
            }
            Pause => {
                self.paused = !self.paused;
                self.finish.restore();
                self.focus = None;
                self.expanded = false;
                self.amount = 0.;
                self.rotation = Instant::now();
            }
            Reset => {
                self.finish.restore();
                self.wall = None;
                self.focus = None;
                self.s = Settings::default();
                self.lyrics.clear();
                self.paused = false;
                self.expanded = false;
                self.amount = 0.;
                self.notice = "Defaults restored. Saved profiles are unchanged.".into();
                self.save()
            }
            Quit => {
                self.cleanup();
                PostQuitMessage(0);
                return;
            }
        }
        self.apply_change(old, a == Undo)
    }
    unsafe fn cleanup(&mut self) {
        self.finish.restore();
        self.wall = None;
        let _ = self.tx.send(false);
        self.thumb = None;
        self.bar_state.update(false);
        self.scene = None;
        for icon in self.pin_icons.drain(..) {
            if !icon.is_null() {
                DestroyIcon(icon);
            }
        }
        UnregisterHotKey(self.hw[0], 2);
        UnregisterHotKey(self.hw[0], 3);
        tray(self.hw[0], false);
        UnregisterHotKey(self.hw[0], 1);
        WTSUnRegisterSessionNotification(self.hw[0]);
    }
    unsafe fn menu(&mut self) {
        let m = CreatePopupMenu();
        for (i, s) in [
            "Open Halo",
            if self.paused { "Resume" } else { "Pause all" },
            "Quit and restore",
        ]
        .iter()
        .enumerate()
        {
            AppendMenuW(m, MF_STRING, i + 1, wide(s).as_ptr());
        }
        let mut pt = zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(self.hw[0]);
        let cmd = TrackPopupMenu(
            m,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            self.hw[0],
            null(),
        );
        DestroyMenu(m);
        PostMessageW(self.hw[0], WM_NULL, 0, 0);
        if let Some(a) = [Act::Open, Act::Pause, Act::Quit].get(cmd.wrapping_sub(1) as usize) {
            self.action(*a)
        }
    }
    unsafe fn event(&mut self, i: usize, msg: u32, w: WPARAM, l: LPARAM) -> bool {
        let h = self.hw[i];
        match msg {
            WAKE => self.show(),
            WM_HOTKEY if w == 2 => self.action(Act::Pause),
            WM_HOTKEY if w == 3 => self.action(Act::Notch),
            WM_KEYDOWN if (49..=56).contains(&w) => self.action(Act::Tab(w - 49)),
            WM_HOTKEY => {
                if IsWindowVisible(self.hw[0]) != 0 {
                    self.action(Act::Hide)
                } else {
                    self.show()
                }
            }
            WM_KEYDOWN if w == 27 => self.action(Act::Hide),
            WM_CLOSE => self.action(Act::Hide),
            WM_TIMER if w == ZOOM_TIMER => self.zoom_step(),
            WM_TIMER if w == PEEK_TIMER => {
                KillTimer(h, PEEK_TIMER);
                if let Some(Act::App(k)) = self.hot[2] {
                    if let Some(&(src, _)) = self.apps.get(k) {
                        if IsWindowVisible(self.hw[2]) != 0 && self.s.yes(Peek) {
                            self.thumb = shell::Preview::open(src, self.hw[2], self.scale)
                        }
                    }
                }
            }
            WM_TIMER if w == EYES => self.eyes(),
            WM_TIMER if w == PULSE => self.tick(),
            WM_TIMER if w == FRAME => self.step(),
            WM_DISPLAYCHANGE => {
                self.center();
                self.wall = None;
                self.scene = None;
                self.sync()
            }
            WM_WTSSESSION_CHANGE => {
                if w == WTS_SESSION_LOCK as usize || w == WTS_SESSION_UNLOCK as usize {
                    self.locked = w == WTS_SESSION_LOCK as usize;
                    self.sync()
                }
            }
            WM_ENDSESSION if w != 0 => self.cleanup(),
            TRAY => match l as u32 {
                WM_LBUTTONUP => self.show(),
                WM_RBUTTONUP => self.menu(),
                _ => (),
            },
            WM_RBUTTONUP => self.menu(),
            WM_MOUSEMOVE | WM_LBUTTONUP | WM_LBUTTONDOWN => {
                let x = (l as i16 as f32 / self.scale) as i32;
                let y = ((l >> 16) as i16 as f32 / self.scale) as i32;
                let hit = self.hits[i]
                    .iter()
                    .find(|(b, _)| inside(*b, (x, y)))
                    .map(|p| p.1);
                if msg == WM_MOUSEMOVE {
                    if i == 1 && self.s.yes(Hover) && !self.expanded {
                        self.expanded = true;
                        self.animate()
                    }
                    if hit != self.hot[i] {
                        if i == 2 {
                            self.thumb = None;
                            KillTimer(self.hw[0], PEEK_TIMER);
                            if self.s.yes(Peek) && matches!(hit, Some(Act::App(_))) {
                                SetTimer(self.hw[0], PEEK_TIMER, 410, None);
                            }
                        }
                        self.hot[i] = hit;
                        if i == 2 {
                            self.zoom_step();
                        }
                        redraw(h)
                    }
                    let mut t = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as _,
                        dwFlags: TME_LEAVE,
                        hwndTrack: h,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut t);
                    if hit.is_some() {
                        SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                    }
                } else if msg == WM_LBUTTONDOWN && i == 0 && hit.is_none() && y < 70 {
                    ReleaseCapture();
                    PostMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as _, l);
                } else if msg == WM_LBUTTONDOWN {
                    self.pressed = hit;
                } else if msg == WM_LBUTTONUP {
                    if let Some(a) = self.pressed.take().filter(|a| Some(*a) == hit) {
                        self.action(a)
                    }
                }
            }
            0x02a3 => {
                if i == 2 {
                    self.thumb = None;
                    KillTimer(self.hw[0], PEEK_TIMER);
                }
                self.hot[i] = None;
                if i == 2 {
                    self.zoom_step();
                }
                redraw(h);
                if i == 1 && Instant::now() >= self.open_until {
                    self.expanded = false;
                    self.animate()
                }
            }
            VIDEO_EVT => {
                if let Some(v) = self.wall.as_mut().filter(|v| v.h == l as _) {
                    if matches!(w, 5 | 1014)
                        || ((w == 1000 || !v.ready)
                            && matches!(w, 10 | 13 | 1000)
                            && !v.fit(&self.s)
                            && w == 13)
                    {
                        self.fail_video()
                    }
                    redraw(self.hw[0]);
                }
            }
            _ if msg == self.taskbar_created && i == 0 => {
                tray(h, true);
                self.wall = None;
                self.scene = None;
                self.sync()
            }
            _ => return false,
        }
        true
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == COLOR {
        let mut colors = [0u32; 16];
        let mut c: CHOOSECOLORW = zeroed();
        c.hwndOwner = h;
        c.lStructSize = size_of::<CHOOSECOLORW>() as _;
        c.rgbResult = shell::abgr(w as u32);
        c.lpCustColors = colors.as_mut_ptr();
        c.Flags = CC_FULLOPEN | CC_RGBINIT;
        if ChooseColorW(&mut c) != 0 {
            STATE.with(|cell| {
                if let Ok(mut app) = cell.try_borrow_mut() {
                    if let Some(a) = app.as_mut() {
                        let old = a.s.clone();
                        a.s.custom = shell::abgr(c.rgbResult);
                        a.s.accent = 12;
                        a.apply_change(old, false)
                    }
                }
            })
        }
        return 0;
    }
    if msg == PICK {
        // Native file dialogs run a nested message loop. Release the app borrow
        // before entering the picker so music and video callbacks keep working.
        if IsWindowEnabled(h) != 0 {
            if let Some(path) = choose(h, w) {
                STATE.with(|cell| {
                    if let Ok(mut a) = cell.try_borrow_mut() {
                        if let Some(a) = a.as_mut() {
                            a.picked = Some(path);
                            a.action(match w {
                                0 => Act::Browse,
                                2 => Act::PickPin,
                                _ => Act::Lrc,
                            });
                        }
                    }
                });
            }
        }
        return 0;
    }
    if msg == WM_ERASEBKGND {
        return 1;
    }
    if msg == WM_PAINT {
        let painted = STATE.with(|cell| {
            if let Ok(mut a) = cell.try_borrow_mut() {
                if let Some(a) = a.as_mut() {
                    if let Some(i) = a.hw.iter().position(|&x| x == h) {
                        paint::buffer(h, |dc| a.paint(i, dc));
                        return true;
                    }
                }
            }
            false
        });
        if !painted {
            return DefWindowProcW(h, msg, w, l);
        }
        return 0;
    }
    let handled = STATE.with(|cell| {
        let Ok(mut a) = cell.try_borrow_mut() else {
            // Windows can send synchronous messages from inside a Win32 call.
            // Never pass close to DefWindowProc while our own state is in use.
            if msg == WM_CLOSE {
                ShowWindow(h, SW_HIDE);
                return true;
            }
            return false;
        };
        let Some(a) = a.as_mut() else { return false };
        let Some(i) = a.hw.iter().position(|&x| x == h) else {
            return false;
        };
        a.event(i, msg, w, l)
    });
    if handled {
        0
    } else {
        DefWindowProcW(h, msg, w, l)
    }
}
pub unsafe fn run() {
    let class = wide(CLASS);
    let other = FindWindowW(class.as_ptr(), wide("Halo Desktop").as_ptr());
    if !other.is_null() {
        PostMessageW(other, WAKE, 0, 0);
        return;
    }
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    let instance = GetModuleHandleW(null());
    let mut wc: WNDCLASSW = zeroed();
    wc.lpszClassName = class.as_ptr();
    wc.lpfnWndProc = Some(proc);
    wc.hInstance = instance;
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    wc.hIcon = get_icon();
    if RegisterClassW(&wc) == 0 {
        return;
    }
    let sceneclass = wide("HaloBackdropV2");
    wc.lpszClassName = sceneclass.as_ptr();
    wc.lpfnWndProc = Some(video::scene_proc);
    RegisterClassW(&wc);
    let mut hw = [null_mut(); 5];
    for (i, title) in [
        "Halo Desktop",
        "Halo Notch",
        "Halo Dock",
        "Halo Widget",
        "Halo Lyrics",
    ]
    .iter()
    .enumerate()
    {
        hw[i] = CreateWindowExW(
            if i == 0 {
                WS_EX_APPWINDOW
            } else {
                WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOPMOST
                    | WS_EX_LAYERED
                    | if i >= 3 { WS_EX_TRANSPARENT } else { 0 }
            },
            class.as_ptr(),
            wide(title).as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hw[i].is_null() {
            return;
        }
    }
    let mut a = Halo::init(hw);
    a.center();
    a.refresh_icons();
    RegisterHotKey(hw[0], 2, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x50);
    RegisterHotKey(hw[0], 3, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x4e);
    tray(hw[0], true);
    if RegisterHotKey(hw[0], 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x48) == 0 {
        a.notice = "Shortcut busy. Use the tray icon.".into()
    }
    WTSRegisterSessionNotification(hw[0], NOTIFY_FOR_THIS_SESSION);
    a.sync();
    STATE.with(|c| *c.borrow_mut() = Some(a));
    ShowWindow(hw[0], SW_SHOW);
    for h in hw {
        redraw(h)
    }
    let mut m = zeroed();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    STATE.with(|c| {
        c.borrow_mut().take();
    });
    for h in hw {
        DestroyWindow(h);
    }
    CoUninitialize()
}
