use crate::{
    art::{self, blend as mix},
    model::*,
};
use Opt::*;
pub const PW: i32 = 990;
pub const PH: i32 = 678;
pub const INK: u32 = 0x101116;
pub const WHITE: u32 = 0xf6f6fc;
pub const MUTED: u32 = 0xa4a7b7;
pub const BLACK: u32 = 0x08090f;
const CARD: u32 = 0x191a22;
const BTN: u32 = 0x272932;
const EDGE: u32 = 0x2b2d38;
pub const PAGES: [&str; 8] = [
    "Studio",
    "Wallpapers",
    "Taskbar & dock",
    "Anime notch",
    "Live lyrics",
    "Widgets",
    "Window glass",
    "Profiles",
];
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Act {
    Hide,
    Accent(usize),
    Motion,
    Bar(usize),
    Dock,
    Notch,
    Lrc,
    Earlier,
    Later,
    Unload,
    Video,
    Browse,
    Eco,
    Audio,
    Scope(usize),
    Pause,
    Reset,
    Quit,
    Prev,
    Play,
    Next,
    Focus,
    Open,
    Folder,
    Screen,
    App(usize),
    Tab(usize),
    Set(Opt, usize),
    ToggleOpt(Opt),
    Wall(usize),
    Original,
    Custom,
    Undo,
    Save(usize),
    Load(usize),
    Preset(usize),
    Start,
    System,
    WindowsBar,
    PickPin,
    Remove(usize),
    Launch(usize),
    Forward,
    ClearList,
    StartFocus,
}
use Act::*;
pub type Box4 = (i32, i32, i32, i32);
pub trait Canvas {
    fn rect(&self, b: Box4, r: i32, c: u32);
    fn txt(&self, x: i32, y: i32, w: i32, size: i32, bold: bool, center: bool, c: u32, s: &str);
    fn poly(&self, pts: &[(i32, i32)], c: u32);
    fn line(&self, pts: &[(i32, i32)], weight: i32, c: u32);
    fn icon(&self, _x: i32, _y: i32, _size: i32, _idx: usize) {}
    fn image(&self, b: Box4, r: i32, im: &art::Raster);
    fn karaoke(&self, w: i32, y: i32, size: i32, a: u32, s: &str, _pct: f32) {
        self.txt(16, y, w - 32, size, true, true, a, s)
    }
}
pub fn inside((x, y, w, h): Box4, p: (i32, i32)) -> bool {
    p.0 >= x && p.0 < x + w && p.1 >= y && p.1 < y + h
}
pub struct View<'a> {
    pub d: &'a dyn Canvas,
    pub hot: Option<Act>,
    pub hits: Vec<(Box4, Act)>,
    pub a: u32,
    pub s: &'a Settings,
}
#[derive(Default)]
pub struct Info<'a> {
    pub zoom: [f32; 20],
    pub page: usize,
    pub mem: &'a str,
    pub paused: bool,
    pub video: &'a str,
    pub glass: &'a str,
    pub msg: &'a str,
    pub stored: [bool; 3],
    pub song: &'a str,
    pub lyric: &'a str,
    pub timer: &'a str,
    pub cpu: u32,
    pub ram: u32,
    pub time: &'a str,
    pub date: &'a str,
    pub battery: &'a str,
}
fn logo(d: &dyn Canvas, x: i32, y: i32, a: u32) {
    d.rect((x, y, 30, 30), 15, a);
    d.rect((x + 4, y + 4, 22, 22), 11, INK);
    d.line(
        &[
            (x - 3, y + 23),
            (x + 6, y + 22),
            (x + 25, y + 13),
            (x + 33, y + 6),
        ],
        2,
        a,
    );
    d.rect((x + 24, y, 6, 6), 3, WHITE)
}
fn pict(d: &dyn Canvas, x: i32, y: i32, i: usize, c: u32) {
    let line = |p: &[(i32, i32)]| {
        d.line(
            &p.iter().map(|(a, b)| (x + a, y + b)).collect::<Vec<_>>(),
            2,
            c,
        )
    };
    match i {
        0 => {
            for u in [0, 10] {
                for v in [0, 10] {
                    d.rect((x + u, y + v, 7, 7), 2, c)
                }
            }
        }
        1 => {
            line(&[(1, 16), (1, 2), (17, 2), (17, 16), (0, 16)]);
            line(&[(2, 13), (6, 10), (9, 12), (14, 7), (17, 10)]);
            d.rect((x + 4, y + 5, 3, 3), 2, c)
        }
        2 => {
            line(&[(0, 15), (0, 4), (18, 4), (18, 15), (0, 15)]);
            for k in 0..3 {
                d.rect((x + 3 + 5 * k, y + 9, 3, 3), 1, c)
            }
        }
        3 => {
            line(&[(0, 9), (5, 4), (13, 4), (18, 9), (13, 14), (5, 14), (0, 9)]);
            d.rect((x + 6, y + 6, 6, 6), 3, c)
        }
        4 => {
            for (k, v) in [7, 13, 18, 9, 14].into_iter().enumerate() {
                d.rect((x + k as i32 * 4, y + 9 - v / 2, 2, v), 1, c)
            }
        }
        5 => {
            line(&[
                (9, 0),
                (15, 2),
                (18, 9),
                (15, 16),
                (9, 18),
                (3, 16),
                (0, 9),
                (3, 2),
                (9, 0),
            ]);
            line(&[(9, 3), (9, 9), (13, 11)])
        }
        6 => {
            line(&[(0, 6), (9, 1), (18, 6), (9, 11), (0, 6)]);
            line(&[(0, 11), (9, 16), (18, 11)])
        }
        _ => {
            for k in 0..3 {
                let y = y + 3 + k * 6;
                d.line(&[(x, y), (x + 18, y)], 1, c);
                d.rect((x + if k == 1 { 10 } else { 4 }, y - 3, 6, 6), 3, c)
            }
        }
    }
}
pub fn art_tile(d: &dyn Canvas, id: usize, b: Box4, r: i32) {
    art::cached(id, b.2 * 3 / 2, b.3 * 3 / 2, |img| d.image(b, r, img))
}
fn show_eyes(d: &dyn Canvas, s: &Settings, b: Box4, gaze: (f32, f32), op: f32) {
    let im = art::eyes(b.2 * 2, b.3 * 2, s.get(Face), s.iris(), BLACK, gaze, op);
    d.image(b, b.3 / 2, &im)
}
fn win(d: &dyn Canvas, x: i32, y: i32, r: i32) {
    for a in 0..2 {
        for b in 0..2 {
            d.rect((x + a * (r + 2), y + b * (r + 2), r, r), 1, 0x54acff)
        }
    }
}
fn folder(d: &dyn Canvas, x: i32, y: i32, w: i32) {
    d.rect((x, y, w / 2, w / 3), 2, 0xefae42);
    d.rect((x, y + w / 6, w, w * 2 / 3), 3, 0xffda7d)
}
impl<'a> View<'a> {
    pub fn new(d: &'a dyn Canvas, hot: Option<Act>, s: &'a Settings) -> Self {
        Self {
            d,
            hot,
            hits: vec![],
            a: s.highlight(),
            s,
        }
    }
    fn hit(&mut self, b: Box4, act: Act) -> bool {
        self.hits.push((b, act));
        self.hot == Some(act)
    }
    fn text(&self, x: i32, y: i32, w: i32, size: i32, c: u32, t: &str) {
        self.d.txt(x, y, w, size, size >= 15, false, c, t)
    }
    fn button(&mut self, b: Box4, s: &str, act: Act, on: bool) {
        let (x, y, w, h) = b;
        let hover = self.hit(b, act);
        let bg = if on {
            if hover {
                mix(self.a, WHITE, 0.22)
            } else {
                self.a
            }
        } else if hover {
            0x393b4e
        } else {
            BTN
        };
        self.d.rect(b, 8, bg);
        self.d.txt(
            x + 3,
            y + h / 2,
            w - 6,
            13,
            true,
            true,
            if on { INK } else { WHITE },
            s,
        )
    }
    fn switch(&mut self, x: i32, y: i32, v: bool, act: Act) {
        let hover = self.hit((x - 5, y - 6, 49, 34), act);
        let c = if v { self.a } else { 0x414459 };
        self.d.rect(
            (x, y, 39, 22),
            11,
            if hover { mix(c, WHITE, 0.2) } else { c },
        );
        self.d.rect(
            (x + if v { 20 } else { 3 }, y + 3, 16, 16),
            8,
            if v { INK } else { WHITE },
        )
    }
    fn card(&self, b: Box4) {
        self.d.rect(b, 16, EDGE);
        self.d.rect((b.0 + 1, b.1 + 1, b.2 - 2, b.3 - 2), 15, CARD)
    }
    fn choices(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        opts: &[&str],
        sel: usize,
        f: impl Fn(usize) -> Act,
    ) {
        let w = (width + 5) / opts.len() as i32;
        for (i, name) in opts.iter().enumerate() {
            self.button((x + w * i as i32, y, w - 5, 33), name, f(i), i == sel)
        }
    }
    fn choice(&mut self, y: i32, title: &str, key: Opt, opts: &[&str]) {
        self.text(251, y + 16, 201, 14, WHITE, title);
        self.choices(458, y, 481, opts, self.s.get(key), |v| Set(key, v))
    }
    fn flag(&mut self, x: i32, y: i32, name: &str, act: Act, on: bool) {
        self.text(x, y + 11, 171, 14, WHITE, name);
        self.switch(x + 175, y, on, act)
    }
    fn toggle(&mut self, x: i32, y: i32, name: &str, key: Opt) {
        self.flag(x, y, name, ToggleOpt(key), self.s.yes(key))
    }
    fn rule(&self, y: i32) {
        self.d.rect((250, y, 688, 1), 0, EDGE)
    }
    fn face(&self, x: i32, y: i32, w: i32, h: i32, t: &str) {
        let d = self.d;
        let s = self.s;
        d.rect(
            (x, y, w, h),
            if s.get(Edge) == 2 { 9 } else { h / 2 },
            BLACK,
        );
        if s.get(Face) < 3 {
            let width = (h * 34 / 10).min(w - 12);
            show_eyes(
                d,
                s,
                (x + (w - width) / 2, y + 3, width, h - 6),
                (0., 0.),
                1.,
            )
        } else {
            d.txt(x, y + h / 2, w, 15, true, true, WHITE, t)
        }
    }
    fn preview(&self, b: Box4, info: &Info) {
        let (x, y, w, h) = b;
        let d = self.d;
        let s = self.s;
        art_tile(d, s.get(Scene), b, 17);
        if s.notch {
            let ww = [112, 145, 165][s.get(Width)];
            let xx = [x + 19, x + w / 2 - ww / 2, x + w - 19 - ww][s.get(Anchor)];
            self.face(xx, y + 8, ww, 36, info.time)
        }
        if s.dock {
            let cx = x + w / 2;
            let by = y + h - 43;
            let gap = if s.yes(Islands) { 6 } else { 0 };
            let r = if gap > 0 { 13 } else { 3 };
            let a = self.a;
            d.rect((cx - 76, by, 152, 33), r, BLACK);
            win(d, cx - 64, by + 9, 7);
            folder(d, cx - 37, by + 8, 18);
            for i in 0..3 {
                d.rect(
                    (cx - 7 + i * 27, by + 7, 19, 19),
                    6,
                    [0x947dff, 0x62d9cf, 0xf57485][i as usize],
                );
                d.rect((cx - 1 + i * 27, by + 13, 7, 7), 4, BLACK)
            }
            if s.yes(Stats) {
                d.rect((cx - 164 - gap, by, 88, 33), r, BLACK);
                for i in 0..10 {
                    let k = [6, 10, 17, 12, 8, 16, 9, 10, 13, 6][i as usize];
                    d.rect((cx - 149 - gap + 6 * i, by + 16 - k / 2, 3, k), 1, a)
                }
            }
            if s.yes(Time) {
                d.rect((cx + 76 + gap, by, 84, 33), r, BLACK);
                d.txt(cx + 76 + gap, by + 16, 84, 12, true, true, WHITE, info.time)
            }
        }
    }
    fn shell(&mut self, m: &Info) {
        let d = self.d;
        let a = self.a;
        d.rect((0, 0, PW, PH), 0, INK);
        d.rect((0, 0, 199, PH), 0, 0x15161d);
        d.rect((198, 0, 1, PH), 0, EDGE);
        logo(d, 24, 24, a);
        self.text(66, 38, 90, 26, WHITE, "Halo");
        self.text(128, 41, 59, 12, MUTED, "2.0");
        self.text(23, 98, 164, 11, MUTED, "C U S T O M I Z E");
        for (i, page) in PAGES.iter().enumerate() {
            let y = 121 + i as i32 * 47;
            let b = (12, y, 174, 41);
            let over = self.hit(b, Tab(i));
            let sel = i == m.page;
            if sel || over {
                d.rect(b, 10, if sel { mix(INK, a, 0.16) } else { BTN })
            }
            let c = if sel {
                a
            } else if over {
                WHITE
            } else {
                0xb6b9c9
            };
            pict(d, 26, y + 12, i, c);
            d.txt(57, y + 20, 122, 14, sel, false, c, page)
        }
        d.rect((22, 520, 153, 1), 0, EDGE);
        d.rect(
            (24, 545, 8, 8),
            4,
            if m.paused { 0xffc791 } else { 0x6ee9c5 },
        );
        self.text(
            41,
            549,
            143,
            14,
            WHITE,
            if m.paused { "Paused" } else { "Halo active" },
        );
        self.text(24, 576, 150, 12, MUTED, m.mem);
        self.button(
            (20, 602, 158, 36),
            if m.paused { "Resume" } else { "Pause all" },
            Pause,
            m.paused,
        );
        self.text(21, 656, 160, 11, MUTED, "Ctrl + Alt + H   /   Show");
        self.text(
            228,
            41,
            390,
            26,
            WHITE,
            if m.page == 0 {
                "Desktop studio"
            } else {
                PAGES[m.page]
            },
        );
        self.button((740, 25, 76, 32), "Undo", Undo, false);
        self.button((824, 25, 74, 32), "Hide", Hide, false);
        self.button((906, 25, 56, 32), "Quit", Quit, false);
        d.rect((228, 630, 734, 1), 0, EDGE);
        self.text(229,653,722,13,if m.msg.is_empty(){MUTED}else{a},if !m.msg.is_empty(){m.msg}else if m.paused{"Paused. Resume to display your changes."}else{["Select a scene to apply its wallpaper and accent. Your settings save automatically.","Scenes are still images. Pick a local video for live playback.","Auto-hide changes the Windows taskbar while Halo runs. Quit restores the prior state.","Hover or click the eyes to open playback controls and the focus timer.","Play a song first, then pair a local UTF-8 LRC. Plus shows lines earlier.","Widgets ignore clicks. Choose Pinned to keep them above apps.","Windows 11 build 22621 or later. Some apps cover system materials.","Use Save to capture your current settings. Pause or resume with Ctrl + Alt + P."][m.page]});
    }
    fn gallery(&mut self, y: i32) {
        for (i, name) in NAMES.iter().enumerate() {
            let x = 229 + i as i32 * 123;
            let b = (x, y, 115, 67);
            let sel = self.s.get(Scene) == i && self.s.yes(Art);
            let hover = self.hit((x, y, 115, 94), Wall(i));
            self.d.rect(
                b,
                12,
                if sel {
                    self.a
                } else if hover {
                    WHITE
                } else {
                    EDGE
                },
            );
            art_tile(self.d, i, (x + 2, y + 2, 111, 63), 10);
            self.d.txt(
                x,
                y + 82,
                115,
                13,
                true,
                true,
                if sel { self.a } else { MUTED },
                name,
            )
        }
    }
    pub fn panel(&mut self, m: &Info) {
        let s = self.s;
        let d = self.d;
        let a = self.a;
        self.shell(m);
        match m.page {
            0 => {
                self.preview((228, 79, 734, 236), m);
                self.text(230, 343, 260, 17, WHITE, "Scenes");
                self.text(
                    694,
                    343,
                    267,
                    13,
                    MUTED,
                    if s.video {
                        "Video active   /   Scene preview"
                    } else if s.yes(Art) {
                        "Scene active on desktop"
                    } else {
                        "Preview   /   Windows wallpaper active"
                    },
                );
                self.gallery(365);
                self.card((229, 476, 733, 70));
                self.text(250, 511, 146, 15, WHITE, "Accent color");
                for (i, &color) in TONES.iter().enumerate() {
                    let x = 395 + i as i32 * 36;
                    let b = (x, 496, 30, 30);
                    let hover = self.hit(b, Accent(i));
                    if hover || s.accent == i {
                        d.rect(b, 15, WHITE);
                        d.rect((x + 2, 498, 26, 26), 13, INK)
                    }
                    d.rect((x + 4, 500, 22, 22), 11, color)
                }
                self.button((840, 494, 101, 34), "Custom…", Custom, s.accent == 12);
                self.flag(238, 575, "Anime notch", Notch, s.notch);
                self.flag(488, 575, "Floating dock", Dock, s.dock);
                self.flag(737, 575, "Motion", Motion, s.motion);
            }
            1 => {
                self.gallery(79);
                self.card((228, 186, 734, 427));
                self.text(251, 219, 320, 17, WHITE, "Wallpaper source");
                self.choices(
                    458,
                    203,
                    481,
                    &["Windows", "Scene", "Video"],
                    if s.video {
                        2
                    } else if s.yes(Art) {
                        1
                    } else {
                        0
                    },
                    |i| [Original, Wall(s.get(Scene)), Video][i],
                );
                self.button((251, 257, 153, 35), "Add video…", Browse, false);
                self.button((414, 257, 110, 35), "Next", Forward, false);
                self.button((534, 257, 115, 35), "Clear list", ClearList, false);
                self.text(
                    667,
                    274,
                    267,
                    13,
                    MUTED,
                    &format!("{} / 12    {}", s.playlist.len(), basename(&s.file)),
                );
                self.text(251, 315, 667, 13, a, m.video);
                self.rule(338);
                self.choice(353, "Video framing", Fit, &["Fill", "Fit", "Stretch"]);
                self.choice(
                    402,
                    "Rotate source",
                    Cycle,
                    &["Off", "1 min", "5 min", "15 min", "30 min"],
                );
                self.choice(451, "Video volume", Level, &["10%", "25%", "50%", "100%"]);
                self.choice(
                    500,
                    "Playback speed",
                    Speed,
                    &["0.5×", "1×", "1.25×", "1.5×"],
                );
                self.flag(250, 562, "Desktop audio", Audio, s.audio);
                self.flag(486, 562, "Pause on battery", Eco, s.eco);
                self.toggle(722, 562, "Desktop only", DeskOnly);
            }
            2 => {
                self.card((228, 78, 734, 537));
                self.text(250, 111, 188, 15, WHITE, "Windows taskbar");
                self.choices(
                    458,
                    95,
                    481,
                    &["Default", "Clear", "Tint", "Frost"],
                    s.bar,
                    Bar,
                );
                self.toggle(250, 148, "Auto-hide Windows bar", HideBar);
                self.choices(
                    498,
                    143,
                    441,
                    &["Light tint", "Soft tint", "Deep tint", "Solid tint"],
                    s.get(BarAlpha),
                    |i| Set(BarAlpha, i),
                );
                self.rule(193);
                self.flag(250, 214, "Floating dock", Dock, s.dock);
                self.toggle(486, 214, "Split islands", Islands);
                self.toggle(722, 214, "Hover zoom", Zoom);
                self.choice(260, "Icon size", Size, &["Compact", "Classic", "Large"]);
                self.choice(
                    308,
                    "Visibility",
                    Auto,
                    &["Always", "Desktop only", "Hide on maximize"],
                );
                self.choice(356, "Bottom margin", Gap, &["4 px", "12 px", "24 px"]);
                self.toggle(250, 411, "CPU and memory", Stats);
                self.toggle(486, 411, "Clock island", Time);
                self.button(
                    (722, 404, 214, 34),
                    "Windows taskbar settings",
                    WindowsBar,
                    false,
                );
                self.rule(454);
                self.text(250, 481, 190, 15, WHITE, "Pinned programs");
                self.toggle(486, 471, "Window previews", Peek);
                self.button((773, 465, 163, 33), "Pin EXE…", PickPin, false);
                for i in 0..4 {
                    let x = 250 + i % 2 * 351;
                    let y = 510 + i / 2 * 43;
                    if let Some(p) = s.pins.get(i as usize) {
                        self.text(x, y + 16, 230, 13, WHITE, basename(p));
                        self.button((x + 238, y, 90, 32), "Remove", Remove(i as usize), false)
                    } else {
                        self.text(x, y + 16, 277, 13, MUTED, "Empty slot")
                    }
                }
            }
            3 => {
                self.card((228, 78, 734, 124));
                self.face(250, 99, 256, 82, m.time);
                self.flag(547, 113, "Show notch", Notch, s.notch);
                self.button((799, 106, 137, 35), "Open notch", Screen, false);
                self.text(
                    548,
                    164,
                    389,
                    13,
                    MUTED,
                    "Ctrl + Alt + N     /     Toggle notch",
                );
                self.card((228, 217, 734, 399));
                self.choice(
                    235,
                    "Eye style",
                    Face,
                    &["Ronin", "Starlight", "Cyber", "Clock"],
                );
                self.choice(
                    282,
                    "Iris",
                    Iris,
                    &["Accent", "Ruby", "Ice", "Gold", "Iris", "Jade"],
                );
                self.choice(329, "Position", Anchor, &["Left", "Center", "Right"]);
                self.choice(376, "Width", Width, &["Mini", "Regular", "Wide"]);
                self.choice(423, "Shape", Edge, &["Pill", "Flush", "Rounded"]);
                self.choice(470, "Overlay opacity", Depth, &["75%", "90%", "100%"]);
                self.toggle(250, 529, "Cursor tracking", Follow);
                self.toggle(486, 529, "Blink", Blink);
                self.toggle(722, 529, "Open on hover", Hover);
                self.toggle(250, 574, "Media session", Media);
                self.flag(486, 574, "Motion", Motion, s.motion);
                self.flag(722, 574, "Low power", ToggleOpt(Thrift), s.yes(Thrift));
            }
            4 => {
                self.card((228, 78, 734, 212));
                self.text(250, 108, 610, 13, a, "NOW PLAYING");
                self.text(
                    250,
                    141,
                    680,
                    21,
                    WHITE,
                    if m.song.is_empty() {
                        "Waiting for a Windows media session"
                    } else {
                        m.song
                    },
                );
                self.text(
                    250,
                    178,
                    676,
                    16,
                    MUTED,
                    if m.lyric.is_empty() {
                        "No timed line at this position"
                    } else {
                        m.lyric
                    },
                );
                self.button((250, 212, 148, 36), "Load lyrics…", Lrc, true);
                self.button((410, 212, 105, 36), "Unlink", Unload, false);
                self.text(536, 231, 398, 13, MUTED, basename(&s.lyrics));
                self.text(
                    250,
                    268,
                    667,
                    12,
                    MUTED,
                    &format!(
                        "{} of 32 song pairings saved locally. Media session must be on for sync.",
                        s.book.len()
                    ),
                );
                self.card((228, 305, 734, 309));
                self.choice(
                    324,
                    "Display",
                    Lyric,
                    &["In notch", "Floating strip", "Both"],
                );
                self.choice(370, "Animation", LineFx, &["None", "Rise", "Sweep"]);
                self.choice(416, "Text size", LineSize, &["Small", "Regular", "Large"]);
                self.choice(462, "Strip position", LinePos, &["Top", "Middle", "Bottom"]);
                self.toggle(250, 519, "Show next line", NextLine);
                self.toggle(485, 519, "Media session", Media);
                self.flag(722, 519, "Motion", Motion, s.motion);
                self.text(250, 577, 207, 15, WHITE, "Timing");
                self.button((459, 559, 120, 35), "− 0.1 s", Earlier, false);
                d.txt(
                    585,
                    577,
                    217,
                    16,
                    true,
                    true,
                    a,
                    &format!("{:+.1} s", s.offset as f32 / 1000.),
                );
                self.button((810, 559, 125, 35), "+ 0.1 s", Later, false);
            }
            5 => {
                self.preview((228, 78, 734, 162), m);
                if s.yes(Widget) {
                    let x = if s.get(Place) % 2 == 0 { 242 } else { 783 };
                    let y = 88 + 35 * (s.get(Place) / 2) as i32;
                    d.rect((x, y, 162, 69), [16, 7, 0][s.get(Shape)], BLACK);
                    let stats = format!("{}%   /   {}%", m.cpu, m.ram);
                    d.txt(
                        x + 5,
                        y + 19,
                        152,
                        12,
                        true,
                        true,
                        a,
                        match s.get(Widget) {
                            2 => "CPU    /    RAM",
                            3 => "FOCUS",
                            _ => m.date,
                        },
                    );
                    d.txt(
                        x + 5,
                        y + 44,
                        152,
                        17,
                        true,
                        true,
                        WHITE,
                        match s.get(Widget) {
                            2 => &stats,
                            3 if m.timer.is_empty() => "Ready",
                            3 => m.timer,
                            _ => m.time,
                        },
                    );
                }
                self.card((228, 255, 734, 359));
                self.choice(
                    276,
                    "Desktop widget",
                    Widget,
                    &["Off", "Clock", "System", "Focus"],
                );
                self.choice(
                    324,
                    "Position",
                    Place,
                    &["Top L", "Top R", "Mid L", "Mid R", "Low L", "Low R"],
                );
                self.choice(372, "Corners", Shape, &["Round", "Soft", "Square"]);
                self.toggle(250, 431, "Pinned over apps", Pin);
                self.toggle(486, 431, "12-hour clock", Hours);
                self.toggle(722, 431, "Show seconds", Seconds);
                self.rule(475);
                self.choice(
                    493,
                    "Focus duration",
                    Timer,
                    &["5 min", "15 min", "25 min", "45 min", "60 min"],
                );
                self.button(
                    (250, 551, 208, 37),
                    if m.timer.is_empty() {
                        "Start focus"
                    } else {
                        "Stop focus"
                    },
                    StartFocus,
                    true,
                );
                self.text(
                    480,
                    569,
                    445,
                    15,
                    WHITE,
                    if m.timer.is_empty() {
                        "Timer is ready"
                    } else {
                        m.timer
                    },
                );
            }
            6 => {
                self.card((228, 78, 734, 201));
                art_tile(d, s.get(Scene), (244, 93, 702, 171), 13);
                for k in 0..2 {
                    let x = 431 + 82 * k;
                    let y = 105 + 26 * k;
                    let c = if s.yes(Border) { a } else { 0x626171 };
                    let r = [12, 15, 6, 0][s.get(Corner)];
                    d.rect((x, y, 250, 118), r, c);
                    d.rect(
                        (x + 1, y + 1, 248, 116),
                        r,
                        mix(0x212231, a, 0.05 + k as f32 * 0.08),
                    );
                    for j in 0..3 {
                        d.rect(
                            (x + 15 + j * 13, y + 13, 6, 6),
                            3,
                            if j == 0 { a } else { MUTED },
                        )
                    }
                    folder(d, x + 22, y + 58, 39);
                    self.text(x + 78, y + 73, 160, 17, WHITE, "File Explorer")
                }
                self.card((228, 294, 734, 321));
                self.text(251, 335, 195, 14, WHITE, "Apply to");
                self.choices(
                    458,
                    319,
                    481,
                    &["Off", "Explorer", "All apps"],
                    s.scope,
                    Scope,
                );
                self.choice(372, "Material", Material, &["Mica", "Acrylic", "Mica Alt"]);
                self.choice(
                    425,
                    "Window edge",
                    Border,
                    &["Default", "Accent", "No border"],
                );
                self.choice(
                    478,
                    "Corner style",
                    Corner,
                    &["Default", "Round", "Soft", "Square"],
                );
                self.text(251, 551, 658, 14, a, m.glass);
                self.text(
                    251,
                    584,
                    658,
                    13,
                    MUTED,
                    "The preview illustrates the style. Each app controls its own background.",
                );
            }
            _ => {
                self.text(229, 98, 670, 16, WHITE, "Quick setups");
                for i in 0..4 {
                    let x = 229 + 185 * i as i32;
                    let b = (x, 124, 176, 100);
                    let hi = self.hit(b, Preset(i));
                    self.d.rect(b, 13, if hi { a } else { EDGE });
                    art_tile(d, [0, 1, 4, 3][i], (x + 2, 126, 172, 96), 11);
                    d.rect((x + 9, 184, 116, 29), 9, BLACK);
                    d.txt(
                        x + 9,
                        198,
                        116,
                        14,
                        true,
                        true,
                        WHITE,
                        ["Islands", "Study", "Cinema", "Low power"][i],
                    )
                }
                self.card((228, 243, 734, 245));
                self.text(251, 272, 683, 17, WHITE, "Saved profiles");
                for i in 0..3 {
                    let y = 301 + i as i32 * 57;
                    self.text(250, y + 17, 112, 15, WHITE, &format!("Profile {}", i + 1));
                    self.text(
                        370,
                        y + 17,
                        236,
                        14,
                        MUTED,
                        if m.stored[i] {
                            "Saved on this PC"
                        } else {
                            "Empty"
                        },
                    );
                    self.button((657, y, 130, 34), "Save", Save(i), false);
                    self.button((797, y, 140, 34), "Load", Load(i), m.stored[i])
                }
                self.card((228, 505, 734, 109));
                self.toggle(250, 524, "Low power", Thrift);
                self.flag(486, 524, "Motion", Motion, s.motion);
                self.button((722, 518, 214, 34), "Restore defaults", Reset, false);
                self.text(250,580,676,13,MUTED,"Low power slows updates and disables eye tracking. Saved profiles stay on this PC.");
            }
        }
    }
}
#[cfg(test)]
mod preview;
impl View<'_> {
    pub fn pill(
        &mut self,
        w: i32,
        h: i32,
        m: &Info,
        playing: bool,
        progress: f32,
        fade: f32,
        gaze: (f32, f32),
        op: f32,
        pct: f32,
    ) {
        let d = self.d;
        let s = self.s;
        let a = self.a;
        d.rect((0, 0, w, h), 0, BLACK);
        if h < 132 {
            if s.get(Face) != 3 {
                let eh = 42.min(h - 4);
                let ew = (eh * 34 / 10).min(w - 16);
                show_eyes(d, s, ((w - ew) / 2, 2, ew, eh), gaze, op)
            } else {
                let title = if !m.timer.is_empty() {
                    m.timer
                } else if !m.song.is_empty() {
                    m.song
                } else {
                    m.time
                };
                d.txt(12, 22, w - 24, 15, true, true, WHITE, title)
            }
            if h >= 70 && !m.lyric.is_empty() && s.get(Lyric) != 1 {
                let y = 59 + (6. * (1. - fade)) as i32;
                let font = [13, 15, 17][s.get(LineSize)];
                if s.get(LineFx) == 2 && s.motion && !s.yes(Thrift) {
                    d.karaoke(w, 59, font, a, m.lyric, pct)
                } else {
                    d.txt(
                        12,
                        y,
                        w - 24,
                        font,
                        true,
                        true,
                        mix(MUTED, a, fade),
                        m.lyric,
                    )
                }
            }
            if progress > 0. {
                d.rect((17, h - 3, ((w - 34) as f32 * progress) as i32, 2), 1, a)
            }
            self.hits.push(((0, 0, w, h), Screen));
            return;
        }
        if s.get(Face) < 3 {
            show_eyes(d, s, (w / 2 - 53, 1, 106, 31), gaze, op)
        }
        d.txt(16, 18, 106, 13, true, false, a, m.time);
        d.txt(w - 81, 18, 77, 13, true, true, a, m.battery);
        d.txt(
            18,
            48,
            w - 36,
            16,
            true,
            true,
            WHITE,
            if m.song.is_empty() { m.date } else { m.song },
        );
        let sub = if !m.lyric.is_empty() && s.get(Lyric) != 1 {
            m.lyric
        } else if !m.timer.is_empty() {
            m.timer
        } else {
            "Playback & focus"
        };
        d.txt(
            16,
            71 + (4. * (1. - fade)) as i32,
            w - 32,
            14,
            true,
            true,
            mix(MUTED, a, fade),
            sub,
        );
        d.rect((18, 89, w - 36, 3), 1, BTN);
        if progress > 0. {
            d.rect((18, 89, ((w - 36) as f32 * progress) as i32, 3), 1, a)
        }
        self.button((13, 103, 52, 32), "Halo", Open, false);
        for (i, act) in [Prev, Play, Next].into_iter().enumerate() {
            let x = 73 + i as i32 * 46;
            self.button((x, 103, 40, 32), "", act, i == 1);
            let x = x + 20;
            let c = if i == 1 { INK } else { WHITE };
            if i == 1 && playing {
                for k in [-5, 2] {
                    d.rect((x + k, 113, 4, 12), 1, c)
                }
            } else {
                let dir = if i == 0 { -1 } else { 1 };
                d.poly(
                    &[(x - 5 * dir, 112), (x + 5 * dir, 119), (x - 5 * dir, 126)],
                    c,
                );
                if i != 1 {
                    d.rect((x + 6 * dir - 1, 113, 2, 12), 1, c)
                }
            }
        }
        let label = if m.timer.is_empty() {
            format!("Focus  {} min", MINS[s.get(Timer)])
        } else {
            format!("Stop   {}", m.timer)
        };
        self.button((216, 103, w - 229, 32), &label, Focus, !m.timer.is_empty());
    }
    pub fn widget(&self, m: &Info) {
        let d = self.d;
        let a = self.a;
        d.rect((0, 0, 268, 108), 0, BLACK);
        let mode = self.s.get(Widget);
        if mode == 2 {
            for (i, (label, n)) in [("CPU", m.cpu), ("RAM", m.ram)].iter().enumerate() {
                let y = 14 + i as i32 * 44;
                self.text(18, y + 8, 124, 14, WHITE, label);
                d.txt(188, y + 8, 76, 14, true, true, a, &format!("{n}%"));
                d.rect((18, y + 25, 230, 5), 2, BTN);
                d.rect((18, y + 25, *n as i32 * 230 / 100, 5), 2, a)
            }
        } else {
            let timer = mode == 3;
            self.text(18, 22, 225, 12, a, if timer { "F O C U S" } else { m.date });
            self.text(
                16,
                61,
                238,
                if m.time.len() > 8 { 32 } else { 37 },
                WHITE,
                if timer {
                    if m.timer.is_empty() {
                        "Ready"
                    } else {
                        m.timer
                    }
                } else {
                    m.time
                },
            );
            self.text(
                18,
                92,
                224,
                12,
                MUTED,
                &if timer {
                    format!("{} minute session", MINS[self.s.get(Timer)])
                } else {
                    format!("Power   ·   {}", m.battery)
                },
            )
        }
    }
    pub fn strip(&self, lyric: &str, next: &str, fade: f32, pct: f32) {
        let s = self.s;
        let d = self.d;
        let h = if s.yes(NextLine) { 96 } else { 64 };
        d.rect((0, 0, 650, h), 0, BLACK);
        let size = [18, 22, 27][s.get(LineSize)];
        if s.get(LineFx) == 2 && s.motion && !s.yes(Thrift) {
            d.karaoke(650, 32, size, self.a, lyric, pct)
        } else {
            d.txt(
                18,
                32 + (1. - fade).mul_add(9., 0.) as i32,
                614,
                size,
                true,
                true,
                mix(MUTED, self.a, fade),
                lyric,
            )
        }
        if s.yes(NextLine) {
            d.txt(18, 69, 614, 16, false, true, MUTED, next)
        }
    }
    pub fn dock(&mut self, n: usize, m: &Info) {
        let s = self.s;
        let (start, center, w, h, gap) = s.dock_dims(n);
        let d = self.d;
        let a = self.a;
        d.rect((0, 0, w, h), 0, mix(BLACK, a, 0.061));
        if start != 0 {
            let b = (0, 0, start - gap, h);
            if self.hit(b, System) {
                d.rect(b, 17, BTN)
            }
            for (i, (k, v)) in [("CPU", m.cpu), ("RAM", m.ram)].into_iter().enumerate() {
                let x = 13 + i as i32 * 63;
                d.txt(
                    x,
                    h / 2 - 6,
                    58,
                    11,
                    true,
                    false,
                    MUTED,
                    &format!("{k} {v}%"),
                );
                d.rect((x, h / 2 + 8, 52, 4), 2, BTN);
                d.rect((x, h / 2 + 8, (v.min(100) * 52 / 100) as i32, 4), 2, a)
            }
        }
        let u = h - 12;
        for j in 0..3 + n + s.pins.len() {
            let x = start + 8 + u * j as i32;
            let act = match j {
                0 => Start,
                1 => Folder,
                2 => Open,
                _ if j - 3 < s.pins.len() => Launch(j - 3),
                _ => App(j - 3 - s.pins.len()),
            };
            let hover = self.hit((x, 0, u, h), act);
            let grow = if s.yes(Zoom) {
                (m.zoom[j] * 8.).round() as i32
            } else {
                0
            };
            let size = u - 16 + grow;
            let tx = x + (u - size) / 2;
            let ty = (h - size) / 2 - 1 - grow / 2;
            if hover {
                d.rect((x + 1, 5, u - 2, h - 10), 11, mix(BTN, a, 0.18))
            }
            match j {
                0 => win(d, tx, ty, (size - 2) / 2),
                1 => folder(d, tx, ty + 2, size),
                2 => logo(d, x + u / 2 - 15, h / 2 - 16 - grow / 2, a),
                _ => {
                    d.icon(tx, ty, size, j - 3);
                    if j >= 3 + s.pins.len() {
                        d.rect((x + u / 2 - 4, h - 8, 8, 3), 1, a)
                    }
                }
            }
        }
        if s.yes(Time) {
            let x = start + center + gap;
            if self.hit((x, 0, 138, h), Open) {
                d.rect((x, 0, 138, h), 17, BTN)
            }
            d.txt(x, h / 2 - 8, 138, 14, true, true, WHITE, m.time);
            d.txt(x, h / 2 + 10, 138, 11, true, true, a, m.date)
        }
    }
}
