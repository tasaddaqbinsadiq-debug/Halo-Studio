use std::{fs, path::PathBuf};
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub options: Options,
    pub custom: u32,
    pub pins: Vec<String>,
    pub playlist: Vec<String>,
    pub book: Vec<(String, String, i64)>,
    pub accent: usize,
    pub bar: usize,
    pub dock: bool,
    pub notch: bool,
    pub video: bool,
    pub eco: bool,
    pub audio: bool,
    pub scope: usize,
    pub acrylic: bool,
    pub motion: bool,
    pub file: String,
    pub lyrics: String,
    pub song: String,
    pub offset: i64,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            options: Default::default(),
            custom: 0xad90ff,
            pins: vec![],
            playlist: vec![],
            book: vec![],
            accent: 0,
            bar: 0,
            dock: true,
            notch: true,
            video: false,
            eco: true,
            audio: false,
            scope: 0,
            acrylic: false,
            motion: true,
            file: String::new(),
            lyrics: String::new(),
            song: String::new(),
            offset: 0,
        }
    }
}
impl Settings {
    fn path() -> PathBuf {
        PathBuf::from(
            std::env::var_os("LOCALAPPDATA")
                .unwrap_or_else(|| std::env::temp_dir().into_os_string()),
        )
        .join("HaloDesktop")
        .join("studio.ini")
    }
    fn encode(&self) -> String {
        let mut out = format!(
            "{} {} {} {} {} {} {} {} {} {} {}\n{}\n{}\n{}\n",
            self.accent,
            self.bar,
            self.dock as u8,
            self.notch as u8,
            self.video as u8,
            self.eco as u8,
            self.audio as u8,
            self.scope,
            self.acrylic as u8,
            self.motion as u8,
            self.offset,
            self.file,
            self.lyrics,
            self.song.replace(['\r', '\n'], " ")
        );
        out.push_str(&format!("{}\n{}\n", self.options.encode(), self.custom));
        for pin in &self.pins {
            out.push_str(&format!("p{pin}\n"));
        }
        for vid in &self.playlist {
            out.push_str(&format!("v{vid}\n"));
        }
        for (k, path, n) in &self.book {
            out.push_str(&format!(
                "l{}\t{}\t{}\n",
                n,
                k.replace(['\n', '\r', '\t'], " "),
                path
            ));
        }
        out
    }
    fn decode(raw: &str) -> Option<Self> {
        let mut l = raw.lines();
        let v = l
            .next()?
            .split_whitespace()
            .map(str::parse::<i64>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        if v.len() != 11 {
            return None;
        }
        let mut s = Self {
            accent: v[0].clamp(0, 12) as _,
            bar: v[1].clamp(0, 3) as _,
            dock: v[2] == 1,
            notch: v[3] == 1,
            video: v[4] == 1,
            eco: v[5] == 1,
            audio: v[6] == 1,
            scope: v[7].clamp(0, 2) as _,
            acrylic: v[8] == 1,
            motion: v[9] == 1,
            offset: v[10].clamp(-30000, 30000),
            file: l.next()?.into(),
            lyrics: l.next()?.into(),
            song: l.next().unwrap_or_default().into(),
            options: if let Some(line) = l.next() {
                Options::decode(line)
            } else {
                let mut x = Options::default();
                x.0[Opt::Material as usize] = (v[8] == 1) as usize;
                x
            },
            custom: l
                .next()
                .and_then(|t| t.parse::<u32>().ok())
                .unwrap_or(0xad90ff)
                & 0xffffff,
            ..Default::default()
        };
        for line in l.take(64) {
            if let Some(path) = line.strip_prefix('p') {
                if s.pins.len() < 4 && local_exe(path) {
                    s.pins.push(path.to_owned())
                }
            }
            if let Some(path) = line.strip_prefix('v') {
                if s.playlist.len() < 12 && !path.is_empty() {
                    s.playlist.push(path.to_owned())
                }
            }
            if let Some(pair) = line.strip_prefix('l') {
                let mut a = pair.splitn(3, '\t');
                if let (Some(n), Some(k), Some(path)) = (a.next(), a.next(), a.next()) {
                    if s.book.len() < 32 {
                        s.book.push((
                            k.to_owned(),
                            path.to_owned(),
                            n.parse::<i64>().unwrap_or(0).clamp(-30000, 30000),
                        ))
                    }
                }
            }
        }
        if s.video {
            s.set(Opt::Art, 0)
        }
        if s.playlist.is_empty() && !s.file.is_empty() {
            s.playlist.push(s.file.clone())
        }
        if s.file.is_empty() {
            s.video = false
        }
        Some(s)
    }
    pub fn load() -> Self {
        fs::read_to_string(Self::path())
            .or_else(|_| fs::read_to_string(Self::path().with_file_name("options.ini")))
            .ok()
            .and_then(|t| Self::decode(&t))
            .unwrap_or_default()
    }
    pub fn save(&self) -> std::io::Result<()> {
        self.write(Self::path())
    }
}
pub type Lines = Vec<(i64, String)>;
fn timestamp(tag: &str) -> Option<i64> {
    let (m, s) = tag.split_once(':')?;
    let (sec, frac) = s.split_once('.').unwrap_or((s, ""));
    if ![m, sec, frac]
        .iter()
        .all(|f| f.bytes().all(|b| b.is_ascii_digit()))
        || frac.len() > 3
    {
        return None;
    }
    let min = m.parse::<u32>().ok()?;
    let sec = sec.parse::<u32>().ok()?;
    if sec >= 60 {
        return None;
    }
    Some(
        min as i64 * 60000
            + sec as i64 * 1000
            + frac.parse::<i64>().unwrap_or(0) * 10i64.pow(3 - frac.len() as u32),
    )
}
pub fn parse_lrc(text: &str) -> Lines {
    let mut lines = vec![];
    let mut bias = 0;
    for s in text.trim_start_matches('\u{feff}').lines() {
        let mut rest = s.trim();
        let mut tags = vec![];
        while let Some((tag, next)) = rest.strip_prefix('[').and_then(|x| x.split_once(']')) {
            if let Some(t) = timestamp(tag) {
                tags.push(t)
            } else if let Some(n) = tag.strip_prefix("offset:") {
                bias = n.trim().parse::<i32>().unwrap_or(0) as i64
            } else if !tags.is_empty() {
                break;
            }
            rest = next.trim_start();
            if tags.len() >= 64 {
                break;
            }
        }
        for t in tags {
            if lines.len() >= 20000 {
                return vec![];
            }
            lines.push((t, rest.chars().take(280).collect()))
        }
    }
    for l in &mut lines {
        l.0 -= bias
    }
    lines.sort_by_key(|l| l.0);
    lines
}
pub fn line_at(lines: &Lines, ms: i64) -> Option<usize> {
    lines.partition_point(|l| l.0 <= ms).checked_sub(1)
}
pub fn crop(vw: u32, vh: u32, w: u32, h: u32) -> [f32; 4] {
    if [vw, vh, w, h].contains(&0) {
        return [0., 0., 1., 1.];
    }
    let k = vw as f32 * h as f32 / (vh as f32 * w as f32);
    let x = (1. - 1. / k).max(0.) / 2.;
    let y = (1. - k).max(0.) / 2.;
    [x, y, 1. - x, 1. - y]
}
#[derive(Default, Clone, Copy)]
pub struct Activity {
    pub battery: bool,
    pub covered: bool,
    pub desktop: bool,
    pub full: bool,
    pub locked: bool,
    pub saver: bool,
}
impl Activity {
    pub fn video_pause(self, eco: bool) -> bool {
        self.saver || self.locked || self.full || self.covered || (self.battery && eco)
    }
    pub fn mute(self, s: &Settings) -> bool {
        !s.audio || !self.desktop || s.video_pause(self)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings() {
        let mut a = Settings::default();
        assert_eq!(Settings::decode(&a.encode()), Some(a.clone()));
        a.file = "D:\\夏 cloud.mp4".into();
        a.video = true;
        a.playlist.push(a.file.clone());
        a.song = "x".into();
        a.offset = -150;
        assert_eq!(Settings::decode(&a.encode()), Some(a));
        assert!(Settings::decode("0 1").is_none());
    }
    #[test]
    fn timed() {
        let l = parse_lrc(
            "\u{feff}[ar:Name]\n[00:02.75][00:04.001]C\n[00:01.5]B\n[00:05]\n[offset:+100]",
        );
        assert_eq!(
            l,
            [
                (1400, "B".into()),
                (2650, "C".into()),
                (3901, "C".into()),
                (4900, "".into())
            ]
        );
        assert_eq!(line_at(&l, 1399), None);
        assert_eq!(line_at(&l, 2650), Some(1));
        assert_eq!(line_at(&l, 1900), Some(0));
    }
    #[test]
    fn invalid() {
        assert!(parse_lrc("[ar:a]\n[00:99]bad\n[01:02.x]x\n[-1:00]x").is_empty())
    }
    #[test]
    fn fill() {
        assert_eq!(crop(1920, 1080, 1920, 1080), [0., 0., 1., 1.]);
        assert_eq!(crop(200, 100, 100, 100), [0.25, 0., 0.75, 1.]);
        assert_eq!(crop(100, 200, 100, 100), [0., 0.25, 1., 0.75]);
    }
    #[test]
    fn protection() {
        let mut s = Settings::default();
        s.audio = true;
        for bits in 0..64 {
            let a = Activity {
                battery: bits & 1 > 0,
                covered: bits & 2 > 0,
                desktop: bits & 4 > 0,
                full: bits & 8 > 0,
                locked: bits & 16 > 0,
                saver: bits & 32 > 0,
            };
            assert_eq!(a.video_pause(true), bits & 59 != 0);
            assert_eq!(a.video_pause(false), bits & 58 != 0);
            assert_eq!(!a.mute(&s), bits == 4)
        }
    }
}

// All intervals below are in milliseconds. During a transition a separate
// short-lived frame timer drives the notch, never the full desktop.
pub fn interval(
    s: &Settings,
    a: Activity,
    paused: bool,
    expanded: bool,
    syncing: bool,
    focus: bool,
) -> u32 {
    if paused || a.locked {
        return 3000;
    }
    if a.full || a.saver {
        return 1200;
    }
    if syncing {
        return if s.yes(Opt::Thrift) { 200 } else { 100 };
    }
    if expanded || (s.video && s.audio && !s.video_pause(a)) {
        return 250;
    }
    if s.yes(Opt::Thrift) && !focus && !s.yes(Opt::Seconds) {
        return 1800;
    }
    if focus || s.video || s.notch || s.dock {
        return 900;
    }
    2500
}
#[cfg(test)]
mod power_tests {
    use super::*;
    #[test]
    fn intervals() {
        let mut s = Settings::default();
        let mut a = Activity::default();
        assert_eq!(interval(&s, a, false, false, false, false), 900);
        assert_eq!(interval(&s, a, false, false, true, false), 100);
        assert_eq!(interval(&s, a, true, false, true, false), 3000);
        a.full = true;
        assert_eq!(interval(&s, a, false, true, true, false), 1200);
        a.full = false;
        s.notch = false;
        s.dock = false;
        assert_eq!(interval(&s, a, false, false, false, false), 2500);
        s.video = true;
        s.audio = true;
        assert_eq!(interval(&s, a, false, false, false, false), 250);
        a.battery = true;
        assert_eq!(interval(&s, a, false, false, false, false), 900);
    }
    #[test]
    fn cap_input() {
        let raw = format!("[00:01]{}", "a".repeat(5000));
        assert_eq!(parse_lrc(&raw)[0].1.len(), 280);
        let mut s = Settings::default();
        s.offset = i64::MAX;
        s.accent = usize::MAX / 4;
        let t = Settings::decode(&s.encode()).unwrap();
        assert_eq!(t.offset, 30000);
        assert_eq!(t.accent, 12);
    }
}
// Compact numeric preferences. Each entry declares its initial and largest valid value.
// Values are stored by key so future additions do not reorder old profiles.
macro_rules! options{($($key:ident:$def:literal/$max:literal),* $(,)?)=>{
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Opt{$($key,)*}
#[derive(Clone,Debug,PartialEq)]pub struct Options(Vec<usize>);
impl Default for Options{fn default()->Self{Self(vec![$($def,)*])}}
impl Options{
fn encode(&self)->String{let mut x=String::new();$(x.push_str(&format!("{}={} ",stringify!($key),self.0[Opt::$key as usize]));)*x}
fn decode(raw:&str)->Self{let mut x=Self::default();for part in raw.split_whitespace(){if let Some((name,n))=part.split_once('='){if let Ok(v)=n.parse::<usize>(){match name{$(stringify!($key)=>x.0[Opt::$key as usize]=v.min($max),)*_=>()}}}}x}
}
impl Opt{pub fn limit(self)->usize{match self{$(Self::$key=>$max,)*}}}
}}
options! {
Scene:0/5,Art:0/1,Face:0/3,Follow:1/1,Blink:1/1,Iris:1/5,Anchor:1/2,Width:1/2,Hover:1/1,Edge:0/2,Depth:2/2,
Islands:1/1,Size:1/2,Zoom:1/1,Stats:1/1,Time:1/1,Auto:0/2,Gap:1/2,BarAlpha:1/3,
Widget:0/3,Place:2/5,Pin:0/1,Hours:0/1,Seconds:0/1,Timer:2/4,Shape:0/2,
Lyric:0/2,LineSize:1/2,LineFx:1/2,LinePos:2/2,NextLine:1/1,Border:0/2,Corner:0/3,Material:0/2,
Fit:0/2,Level:1/3,Cycle:0/4,Speed:1/3,DeskOnly:0/1,Thrift:0/1,Media:1/1, HideBar:0/1, Peek:1/1,
}
pub const TONES: [u32; 12] = [
    0xb8a2ff, 0x66e6d5, 0xffb07c, 0xf97696, 0x7bb8ff, 0xead583, 0xb6ee87, 0xff87cf, 0xefeffa,
    0xff654e, 0x85e9fa, 0x888fff,
];
pub const NAMES: [&str; 6] = [
    "Moonveil",
    "Sakura",
    "Solar drift",
    "Northern sky",
    "Night drive",
    "Amber dunes",
];
pub const TINT: [usize; 6] = [0, 3, 4, 1, 7, 2];
pub const MINS: [u64; 5] = [5, 15, 25, 45, 60];
pub const CYCLE: [u64; 5] = [0, 1, 5, 15, 30];
impl Settings {
    pub fn get(&self, key: Opt) -> usize {
        self.options.0[key as usize]
    }
    pub fn yes(&self, key: Opt) -> bool {
        self.get(key) != 0
    }
    pub fn set(&mut self, key: Opt, v: usize) {
        self.options.0[key as usize] = v.min(key.limit())
    }
    pub fn color(&self) -> u32 {
        TONES.get(self.accent).copied().unwrap_or(self.custom)
    }
    pub fn highlight(&self) -> u32 {
        let c = self.color();
        if ((c >> 16) * 3 + (c >> 8 & 255) * 6 + (c & 255)) < 1050 {
            (c >> 1 & 0x7f7f7f) + 0x808080
        } else {
            c
        }
    }
    pub fn iris(&self) -> u32 {
        [
            self.color(),
            0xff374d,
            0x66eaff,
            0xffc656,
            0xbc7aff,
            0x6aff9b,
        ][self.get(Opt::Iris)]
    }
    pub fn use_scene(&mut self, i: usize) {
        self.set(Opt::Scene, i);
        self.set(Opt::Art, 1);
        self.video = false;
        self.accent = TINT[self.get(Opt::Scene)];
    }
    pub fn preset(&mut self, i: usize) {
        use Opt::*;
        self.options = Options::default();
        self.bar = 0;
        self.scope = 0;
        self.acrylic = false;
        self.notch = true;
        self.dock = true;
        self.video = false;
        self.motion = true;
        self.eco = true;
        self.audio = false;
        match i {
            0 => {
                self.use_scene(0);
                self.bar = 1;
                self.set(Iris, 1);
            }
            1 => {
                self.use_scene(1);
                self.set(Face, 1);
                self.set(Stats, 0);
                self.set(Widget, 1);
                self.set(Auto, 1);
                self.set(Shape, 1);
            }
            2 => {
                self.use_scene(4);
                self.set(Lyric, 1);
                self.set(Face, 2);
                self.set(Size, 2);
                self.set(Stats, 0);
                self.set(Auto, 2);
            }
            _ => {
                self.accent = 1;
                self.motion = false;
                self.dock = false;
                self.set(Thrift, 1);
                self.set(Media, 0);
                self.set(Follow, 0);
                self.set(Blink, 0);
            }
        }
    }
    pub fn slot(i: usize) -> PathBuf {
        Self::path().with_file_name(format!("setup-{}.ini", i + 1))
    }
    pub fn store(&self, i: usize) -> std::io::Result<()> {
        self.write(Self::slot(i))
    }
    pub fn recall(i: usize) -> Option<Self> {
        Self::decode(&fs::read_to_string(Self::slot(i)).ok()?)
    }
    fn write(&self, p: PathBuf) -> std::io::Result<()> {
        fs::create_dir_all(p.parent().unwrap())?;
        let tmp = p.with_extension("new");
        fs::write(&tmp, self.encode())?;
        fs::rename(tmp, p)
    }
    pub fn rotation(&mut self) {
        use Opt::*;
        if self.video && !self.playlist.is_empty() {
            let ix = self
                .playlist
                .iter()
                .position(|x| x == &self.file)
                .map_or(0, |i| (i + 1) % self.playlist.len());
            self.file = self.playlist[ix].clone()
        } else if self.yes(Art) {
            self.set(Scene, (self.get(Scene) + 1) % 6)
        }
    }
    pub fn remember(&mut self) {
        if !self.song.is_empty() && !self.lyrics.is_empty() {
            self.book.retain(|(k, _, _)| k != &self.song);
            self.book
                .insert(0, (self.song.clone(), self.lyrics.clone(), self.offset));
            self.book.truncate(32);
        }
    }
    pub fn dock_dims(&self, count: usize) -> (i32, i32, i32, i32, i32) {
        use Opt::*;
        let unit = [38, 46, 54][self.get(Size)];
        let h = unit + 12;
        let g = if self.yes(Islands) { 10 } else { 0 };
        let first = if self.yes(Stats) { 142 + g } else { 0 };
        let center = 16 + unit * (3 + count as i32 + self.pins.len() as i32);
        let end = if self.yes(Time) { 138 + g } else { 0 };
        (first, center, first + center + end, h, g)
    }
    pub fn video_pause(&self, a: Activity) -> bool {
        a.video_pause(self.eco) || (self.yes(Opt::DeskOnly) && !a.desktop)
    }
}

pub fn local_exe(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() > 7
        && b[0].is_ascii_alphabetic()
        && b[1] == b':'
        && b[2] == 92
        && path.to_ascii_lowercase().ends_with(".exe")
        && !path.contains(['\n', '\r', '"'])
}
pub fn basename(p: &str) -> &str {
    p.rsplit(['\\', '/']).next().unwrap_or("")
}
pub fn clock_format(t: &str, twelve: bool) -> String {
    if !twelve {
        return t.to_string();
    }
    let Some((h, rest)) = t.split_once(':') else {
        return t.to_string();
    };
    let hour = h.parse::<u16>().unwrap_or_default() % 24;
    format!(
        "{}:{} {}",
        (hour + 11) % 12 + 1,
        rest,
        if hour < 12 { "AM" } else { "PM" }
    )
}
pub fn framing(mode: usize, vw: u32, vh: u32, w: i32, h: i32) -> ([f32; 4], (i32, i32, i32, i32)) {
    let all = [0., 0., 1., 1.];
    let full = (0, 0, w, h);
    if mode == 0 {
        return (crop(vw, vh, w as _, h as _), full);
    }
    if mode == 2 || vw == 0 || vh == 0 {
        return (all, full);
    }
    let s = (w as f64 / vw as f64).min(h as f64 / vh as f64);
    let x = (w - (vw as f64 * s).round() as i32) / 2;
    let y = (h - (vh as f64 * s).round() as i32) / 2;
    (all, (x, y, w - x, h - y))
}
pub fn blink(t: u64) -> f32 {
    let pos = t % 4850;
    match pos {
        0..=79 => 1. - pos as f32 / 80.,
        80..=109 => 0.,
        110..=234 => (pos - 110) as f32 / 125.,
        _ => 1.,
    }
}
#[cfg(test)]
#[path = "checks.rs"]
mod checks;
