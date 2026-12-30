use super::*;
use std::cell::RefCell;
#[derive(Default)]
struct Svg(RefCell<String>);
impl Svg {
    fn add(&self, s: String) {
        self.0.borrow_mut().push_str(&s)
    }
}
impl Canvas for Svg {
    fn image(&self, (x, y, w, h): Box4, r: i32, im: &art::Raster) {
        if let Ok(dir) = std::env::var("HALO_PREVIEW") {
            use std::sync::atomic::{AtomicU32, Ordering};
            static INDEX: AtomicU32 = AtomicU32::new(0);
            let i = INDEX.fetch_add(1, Ordering::SeqCst);
            let mut bytes = format!("P6\n{} {}\n255\n", im.w, im.h).into_bytes();
            for c in &im.pixels {
                bytes.extend_from_slice(&c.to_be_bytes()[1..])
            }
            std::fs::write(format!("{dir}/{i}.ppm"), bytes).unwrap();
            self.add(format!("<clipPath id='c{i}'><rect x='{x}' y='{y}' width='{w}' height='{h}' rx='{r}'/></clipPath><image x='{x}' y='{y}' width='{w}' height='{h}' preserveAspectRatio='none' clip-path='url(#c{i})' xlink:href='{i}.png'/>"));
        }
    }
    fn rect(&self, (x, y, w, h): Box4, r: i32, c: u32) {
        self.add(format!(
            "<rect x='{x}' y='{y}' width='{w}' height='{h}' rx='{r}' fill='#{c:06x}'/>\n"
        ))
    }
    fn txt(&self, x: i32, y: i32, w: i32, size: i32, bold: bool, center: bool, c: u32, s: &str) {
        let x = if center { x + w / 2 } else { x };
        let y = y + size * 34 / 100;
        self.add(format!("<text x='{x}' y='{y}' fill='#{c:06x}' font-size='{size}' font-weight='{}' text-anchor='{}'>{}</text>",if bold{600}else{400},if center{"middle"}else{"start"},s.replace('&',"&amp;").replace('<',"&lt;")))
    }
    fn poly(&self, pts: &[(i32, i32)], c: u32) {
        self.add(format!(
            "<polygon fill='#{c:06x}' points='{}'/>",
            points(pts)
        ))
    }
    fn line(&self, pts: &[(i32, i32)], weight: i32, c: u32) {
        self.add(format!(
            "<polyline stroke='#{c:06x}' stroke-width='{weight}' fill='none' points='{}'/>",
            points(pts)
        ))
    }
}
fn points(p: &[(i32, i32)]) -> String {
    p.iter().map(|(x, y)| format!("{},{} ", x, y)).collect()
}
fn check(v: &View, w: i32, h: i32) {
    for (i, (b, a)) in v.hits.iter().enumerate() {
        assert!(
            b.0 >= 0 && b.0 + b.2 <= w && b.1 >= 0 && b.1 + b.3 <= h,
            "{a:?}"
        );
        for (q, o) in &v.hits[i + 1..] {
            assert!(
                b.0 >= q.0 + q.2 || q.0 >= b.0 + b.2 || b.1 >= q.1 + q.3 || q.1 >= b.1 + b.3,
                "{a:?} and {o:?} overlap"
            )
        }
    }
}
#[test]
fn render() {
    let d = Svg::default();
    let mut s = Settings::default();
    s.preset(0);
    for page in 0..8 {
        let mut v = View::new(&d, None, &s);
        let m = Info {
            page,
            mem: "Live memory usage",
            time: "09:41",
            date: "Thu, 31 Dec",
            video: "Moonveil   ·   Scene",
            glass: "Compatible window preview",
            ..Default::default()
        };
        v.panel(&m);
        check(&v, PW, PH);
        let body = d.0.take();
        if let Ok(dir) = std::env::var("HALO_PREVIEW") {
            std::fs::write(format!("{dir}/page{page}.svg"),format!("<svg xmlns='http://www.w3.org/2000/svg' xmlns:xlink='http://www.w3.org/1999/xlink' width='990' height='678' font-family='Open Sans'>{body}</svg>")).unwrap()
        }
    }
}
#[test]
fn dock_layout() {
    let mut s = Settings::default();
    let d = Svg::default();
    for i in 0..24 {
        s.set(Size, i % 3);
        s.set(Islands, (i / 3) % 2);
        s.set(Stats, (i / 6) % 2);
        s.set(Time, i / 12);
        let (_, _, w, h, _) = s.dock_dims(6);
        let mut v = View::new(&d, None, &s);
        v.dock(6, &Info::default());
        check(&v, w, h);
    }
}
