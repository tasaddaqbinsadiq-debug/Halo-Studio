// Original procedural backdrops. Render once per size and theme, never on a frame timer.
use std::cell::RefCell;
pub const STOPS: [[u32; 6]; 6] = [
    [0x100e30, 0x544095, 0xf69acd, 0x61488c, 0x261e54, 0x090c22],
    [0x351637, 0xee647d, 0xffd49a, 0xc45070, 0x582242, 0x170e25],
    [0x03071a, 0x123561, 0x99cfff, 0x285181, 0x0c2042, 0x030913],
    [0x03192d, 0x136374, 0x7ff3d4, 0x246370, 0x072737, 0x02101d],
    [0x130734, 0x7a298f, 0xff7374, 0x7c2ca2, 0x230d52, 0x0b0723],
    [0x452344, 0xf48049, 0xffdf95, 0xcc643f, 0x803336, 0x28152a],
];
pub fn blend(a: u32, b: u32, t: f32) -> u32 {
    let t = (t.clamp(0., 1.) * 256.) as u32;
    let s = 256 - t;
    ((((a & 0xff00ff) * s + (b & 0xff00ff) * t) >> 8) & 0xff00ff)
        | ((((a & 0xff00) * s + (b & 0xff00) * t) >> 8) & 0xff00)
}
fn hash(x: i32, y: i32) -> f32 {
    let a = (x as u32)
        .wrapping_mul(0x45d9f3b)
        .wrapping_add((y as u32).wrapping_mul(0x119de1f3));
    let b = (a ^ (a >> 16)).wrapping_mul(0x45d9f3b);
    ((b ^ (b >> 16)) & 65535) as f32 / 65535.
}
fn noise(x: f32, seed: i32) -> f32 {
    let i = x.floor() as i32;
    let f = x - i as f32;
    hash(i, seed) * (1. - f) + hash(i + 1, seed) * f
}
fn ridge(x: f32, j: i32) -> f32 {
    let f = x * 6. + j as f32 * 13.;
    let mut y = 0.;
    for (k, a) in [0.5, 0.24, 0.13, 0.07, 0.03, 0.02, 0.01].iter().enumerate() {
        y += noise(f * (1 << k) as f32, j + 35 + k as i32) * a
    }
    y
}
pub struct Raster {
    pub w: i32,
    pub h: i32,
    pub pixels: Vec<u32>,
}
impl Raster {
    fn point(&mut self, x: i32, y: i32, c: u32, t: f32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let p = &mut self.pixels[(y * self.w + x) as usize];
            *p = blend(*p, c, t)
        }
    }
    fn stroke(&mut self, x: f32, y: f32, x2: f32, y2: f32, th: f32, c: u32, t: f32) {
        let n = ((x2 - x).abs().max((y2 - y).abs()).ceil() as i32).max(1);
        let r = th * 0.5;
        for j in 0..=n {
            let k = j as f32 / n as f32;
            let a = x + (x2 - x) * k;
            let b = y + (y2 - y) * k;
            for i in (a - r).floor() as i32..=(a + r).ceil() as i32 {
                for m in (b - r).floor() as i32..=(b + r).ceil() as i32 {
                    let dist = ((a - i as f32).powi(2) + (b - m as f32).powi(2)).sqrt();
                    if dist < r + 0.6 {
                        self.point(i, m, c, (r + 0.6 - dist).min(1.) * t)
                    }
                }
            }
        }
    }
    pub fn render(id: usize, w: i32, h: i32) -> Self {
        let mut map = Self {
            w,
            h,
            pixels: vec![0; (w * h) as usize],
        };
        let [top, mid, gold, far, low, base] = STOPS[id];
        let (wf, hf) = (w as f32, h as f32);
        let scale = wf.min(hf * 2.15);
        let cx = wf * [0.709, 0.675, 0.65, 0.69, 0.705, 0.695][id];
        let cy = hf * [0.347, 0.43, 0.33, 0.31, 0.40, 0.387][id];
        let rad = scale * [0.068, 0.102, 0.118, 0.035, 0.103, 0.066][id];
        let sun = [0xfff6ec, 0xfff5ce, 0xe2f7ff, 0xe5ffff, 0xffdb78, 0xfff3ad][id];
        let lake = [0.735, 0.746, 0.76, 0.73, 0.723, 1.1][id];
        let mut peaks = vec![[0f32; 6]; w as usize];
        for i in 0..w {
            let u = i as f32 / wf;
            for k in 0..6 {
                let jag = if id == 5 {
                    0.11 * (u * 14. + k as f32 * 2.6).sin() + 0.03 * (u * 28. + k as f32).cos()
                } else {
                    (ridge(u, k + id as i32 * 10) - 0.5) * 0.23
                };
                let mut y = 0.47 + 0.064 * k as f32 + jag;
                if id == 4 {
                    y = 0.48 + 0.075 * k as f32 + hash((u * 62.) as i32, k) * 0.13
                }
                if id == 5 {
                    y += 0.028 * k as f32
                }
                if id == 1 && k == 0 {
                    y = 0.305 + 0.89 * (u - 0.39).abs() + 0.045 * ridge(u * 1.6, 19)
                }
                if k >= 2 && id != 5 && id != 4 {
                    y += 0.135 - 0.43 * (u - 0.58).abs()
                }
                peaks[i as usize][k as usize] = y;
            }
        }
        for y in 0..h {
            let v = y as f32 / hf;
            let t = (v / lake).clamp(0., 1.);
            let sky = if t < 0.54 {
                blend(top, mid, (t / 0.54).powf(1.4))
            } else {
                blend(mid, gold, ((t - 0.54) / 0.46).powf(0.9))
            };
            let rowhash = hash(y, 26);
            for x in 0..w {
                let u = x as f32 / wf;
                let dx = (x as f32 - cx) / rad;
                let dy = (y as f32 - cy) / rad;
                let d2 = dx * dx + dy * dy;
                let mut c = sky;
                if v >= lake {
                    let a = (v - lake) / (1. - lake);
                    if id == 4 {
                        let q = 1. / (a + 0.12);
                        let rows = (q * 2.).fract();
                        let lines = ((u - 0.5) * q * 8.).abs().fract();
                        c = blend(
                            0x100633,
                            0xc753ff,
                            if rows < 0.025 * q || lines < 0.021 {
                                0.22 + 0.48 * a
                            } else {
                                0.38 * (1. - a).powi(5)
                            },
                        );
                    } else {
                        let shift =
                            (rowhash - 0.5) * (0.014 + a * 0.10) + (hash(x / 18, y) - 0.5) * 0.015;
                        let sample = ((u + shift) * wf).clamp(0., wf - 1.) as i32;
                        let ry = ((lake - a * 0.48) * hf - 1.).max(0.) as i32;
                        let refl = map.pixels[(ry * w + sample) as usize];
                        c = blend(refl, base, 0.43 + 0.52 * a);
                        let glint =
                            1. - ((u - cx / wf + shift * 1.8).abs() / (0.065 + 0.1 * a)).min(1.);
                        c = blend(c, sun, glint * glint * (0.2 + 0.64 * rowhash) * (1. - a));
                        if hash(x / (3 + (a * 16.) as i32), y) > 0.91 {
                            c = blend(c, mid, 0.28 * (1. - a))
                        }
                    }
                } else {
                    let glow = 1. / (1. + d2 * 0.7);
                    c = blend(c, sun, glow * 0.53);
                    if id == 3 {
                        let curtain = (u * 9. + 1.9).sin() * 0.13 + 0.27 + 0.04 * (u * 19.).sin();
                        let g = v - curtain;
                        let amp = (1. - (g * if g > 0. { 20. } else { 4. }).abs()).max(0.);
                        c = blend(
                            c,
                            if u < 0.48 { 0x79ecff } else { 0x5affbb },
                            amp * (0.37 + noise(u * 150., 310) * 0.21 + noise(u * 15., 4) * 0.34),
                        );
                    }
                    let grain = hash(x, y);
                    if grain > 0.9982 && v < 0.54 && id != 5 {
                        c = blend(c, 0xfffafa, 0.6 * (1. - v * 1.5))
                    }
                    if id == 2 {
                        let ring = (d2.sqrt() - 1.).abs();
                        c = blend(c, 0xc9f7ff, 0.013 / (0.007 + ring));
                        if d2 < 1. {
                            c = blend(0x060921, 0x419cff, 0.28 * d2.powi(5))
                        }
                        let band = (dx * dx + ((dy + 0.24 * dx - 0.1) * 6.).powi(2)).sqrt();
                        if band > 1.24 && band < 2.72 && (d2 > 1. || dy + 0.24 * dx > 0.1) {
                            c = blend(
                                c,
                                0xbae4ff,
                                (0.4 + 0.18 * (band * 61.).cos()) * (2.72 - band) / 1.5,
                            )
                        }
                    } else if d2 <= 1.
                        && (id != 4 || dy < 0.0 || (dy * 11.).fract() < 0.87 - dy * 0.39)
                    {
                        c = blend(
                            sun,
                            if id == 4 { 0xff5185 } else { gold },
                            (dy + 1.) * if id == 4 { 0.5 } else { 0.14 } + grain * 0.025,
                        )
                    }
                    for k in 0..6 {
                        let peak = peaks[x as usize][k];
                        if v < peak {
                            continue;
                        }
                        let height = if id == 5 { 0.38 } else { 0.17 };
                        let depth = ((v - peak) / height).min(1.);
                        let shade = if k < 3 {
                            blend(far, low, k as f32 / 3.)
                        } else {
                            blend(low, base, (k as f32 - 3.) / 2.)
                        };
                        c = blend(
                            shade,
                            if id == 5 { base } else { gold },
                            depth * if id == 5 { 0.7 } else { 0.15 },
                        );
                        if id == 1 && k == 0 && v < 0.38 + noise(u * 120., 8) * 0.048 {
                            c = blend(c, 0xffe4e0, 0.70)
                        }
                        if id == 4 && x % 5 < 2 && y % 6 < 3 && hash(x / 5, y / 6) > 0.64 {
                            c = blend(c, sun, 0.54)
                        }
                    }
                }
                let shade = ((u - 0.65).abs() * 0.5).powi(2) + hash(x, y) * 0.033;
                map.pixels[(y * w + x) as usize] = blend(c, base, shade)
            }
        }
        for j in 0..(wf / 19.) as i32 {
            let x = wf * hash(j, 13);
            let y = hf * hash(j, 14) * 0.405;
            let r = 0.0015 * scale + hash(j, 0) * 1.1;
            if (x - cx).powi(2) + (y - cy).powi(2) > rad * rad {
                map.stroke(x - r, y, x + r, y, 0.7, sun, 0.55);
                map.stroke(x, y - r, x, y + r, 0.6, sun, 0.6)
            }
        }
        if id == 0 || id == 3 {
            for i in 0..3 {
                let x = wf * (0.21 + 0.128 * i as f32);
                let y = hf * (0.22 + 0.058 * i as f32);
                for k in 0..18 {
                    let t = k as f32 / 18.;
                    let dx = scale * 0.061;
                    map.stroke(
                        x + dx * t,
                        y - dx * 0.51 * t,
                        x + dx * (t + 0.056),
                        y - dx * 0.51 * (t + 0.056),
                        0.85,
                        sun,
                        (1. - t) * 0.65,
                    )
                }
            }
        }
        if id == 1 {
            let a = wf * 0.70;
            let b = hf * 0.747;
            let s = hf * 0.20;
            for t in [-1., 1.] {
                map.stroke(
                    a + t * s * 0.37,
                    b,
                    a + t * s * 0.30,
                    b - s,
                    s * 0.055,
                    base,
                    1.,
                );
                map.stroke(
                    a,
                    b - s * 0.93,
                    a + t * s * 0.56,
                    b - s * 0.96,
                    s * 0.056,
                    base,
                    1.,
                );
                map.stroke(
                    a + t * s * 0.56,
                    b - s * 0.96,
                    a + t * s * 0.7,
                    b - s * 1.02,
                    s * 0.054,
                    base,
                    1.,
                );
            }
            map.stroke(
                a - s * 0.48,
                b - s * 0.76,
                a + s * 0.48,
                b - s * 0.76,
                s * 0.04,
                base,
                1.,
            );
            map.stroke(a, b - s * 0.76, a, b - s * 0.93, s * 0.04, base, 1.);
            for j in 0..60 {
                let x = hash(j, 111) * wf;
                let y = hash(j, 32) * hf;
                map.stroke(x, y, x + hf * 0.007, y - 1., 1., 0xffc0d6, 0.7)
            }
        }
        if [0, 1, 2, 3].contains(&id) {
            for i in 0..w {
                let u = i as f32 / wf;
                let k = 0.81 + 0.55 * u.min(1. - u) + ridge(u * 1.2, 36) * 0.10;
                for y in (k * hf) as i32..h {
                    map.point(i, y, base, 1.)
                }
                if i % ((wf / 220.) as i32).max(2) == 0 {
                    let th = hf * (0.04 + 0.17 * hash(i, 241)) * (1. - u.min(1. - u) * 3.2).max(0.);
                    for j in 0..th as i32 {
                        let f = j as f32 / th;
                        let r = (th * (0.115 + 0.048 * hash(j, i)) * f) as i32;
                        for a in -r..=r {
                            map.point(i + a, (k * hf - th) as i32 + j, base, 1.)
                        }
                    }
                }
            }
        }
        map
    }
}
thread_local! {static IMAGES:RefCell<Vec<(usize,Raster)>>=const{RefCell::new(Vec::new())};}
pub fn free() {
    IMAGES.with(|v| v.borrow_mut().clear())
}
pub fn cached(id: usize, w: i32, h: i32, draw: impl FnOnce(&Raster)) {
    IMAGES.with(|cell| {
        let mut v = cell.borrow_mut();
        if let Some((_, r)) = v.iter().find(|(i, r)| *i == id && r.w == w && r.h == h) {
            draw(r);
            return;
        }
        if v.len() >= 10 {
            v.remove(0);
        }
        let r = Raster::render(id, w, h);
        draw(&r);
        v.push((id, r));
    })
}
// Paired mirrored lids, masked irises, catchlights and brows.
// Gaze direction stays screen-relative, including on the mirrored eye.
pub fn eyes(
    w: i32,
    h: i32,
    face: usize,
    tone: u32,
    bg: u32,
    gaze: (f32, f32),
    open: f32,
) -> Raster {
    let mut m = Raster {
        w,
        h,
        pixels: vec![bg; (w * h) as usize],
    };
    for j in 0..h {
        for i in 0..w {
            let mut total = [0u32; 3];
            for a in 0..2 {
                for b in 0..2 {
                    let px = (i as f32 + 0.25 + 0.5 * a as f32) / w as f32 * 2. - 1.;
                    let sign = px.signum();
                    let x = (px.abs() - 0.504) / 0.36;
                    let y = ((j as f32 + 0.25 + 0.5 * b as f32) / h as f32 - 0.54) * 3.65;
                    let mut c = bg;
                    let space = (1. - x * x).max(0.);
                    let fold = match face {
                        0 => -0.36 * x,
                        1 => 0.03 * x,
                        _ => -0.155 * x,
                    };
                    let top =
                        fold - (if face == 1 { 0.79 } else { 0.48 }) * space.powf(0.57) * open;
                    let bottom =
                        fold + (if face == 1 { 0.87 } else { 0.56 }) * space.powf(0.80) * open;
                    let dy = y - gaze.1 * 0.175 + (if face == 0 { 0.07 } else { 0. });
                    let dx =
                        (x + 0.105 - gaze.0 * 0.22 * sign) * if face == 1 { 1.84 } else { 2.25 };
                    let r = (dx * dx + dy * dy).sqrt();
                    if x.abs() < 1.30 {
                        let glow = ((y - fold).abs() + 0.3).powi(2) + x * x * 0.32;
                        c = blend(c, tone, (0.047 / glow - 0.03).clamp(0., 0.23));
                        if y >= top && y <= bottom && x.abs() < 1. && open > 0.03 {
                            c = if face == 2 {
                                blend(bg, tone, 0.23)
                            } else {
                                blend(0xf3f7ff, tone, 0.09)
                            };
                            if r < 0.79 {
                                let az = dy.atan2(dx);
                                let noise = 0.055 * (az * 19.).sin() + 0.06 * (az * 43.).sin();
                                c = blend(bg, tone, 0.64 + dy * 0.64 + noise);
                                if r > 0.68 {
                                    c = blend(tone, bg, 0.72)
                                }
                                if (r - 0.57).abs() < 0.035 {
                                    c = blend(tone, 0xffffff, 0.36)
                                }
                                if face == 0 && r < 0.56 && (3. * az + 1.6 * r).cos() > 0.84 {
                                    c = blend(bg, tone, 0.2)
                                }
                                if (if face == 2 {
                                    dx.abs() * 2.7 + dy.abs()
                                } else {
                                    r
                                }) < if face == 2 { 0.48 } else { 0.27 }
                                {
                                    c = bg
                                }
                                if (dx + sign * 0.28).powi(2) + (dy + 0.25).powi(2) < 0.022
                                    || (dx - sign * 0.29).powi(2) + (dy - 0.31).powi(2) < 0.005
                                {
                                    c = 0xffffff
                                }
                                if face == 1
                                    && (dy.abs() + dx.abs() * 0.72 < 0.17
                                        || dy.abs() * 0.55 + dx.abs() < 0.15)
                                {
                                    c = 0xfff4d1
                                }
                            }
                            if y - top < 0.155 {
                                c = blend(c, bg, 0.35)
                            }
                        }
                        if x.abs() < 1.0 && (y - top).abs() < 0.065 {
                            c = if face == 2 || open < 0.28 { tone } else { bg }
                        }
                        if x.abs() < 0.99 && (y - bottom - 0.045).abs() < 0.028 {
                            c = blend(tone, 0xffffff, 0.44)
                        }
                        if (x - 0.02).abs() < 1.12 && (y - top + 0.146).abs() < 0.055 {
                            c = blend(tone, 0xffffff, 0.35)
                        }
                        if x > 0.71
                            && x < 1.29
                            && (y - top + 0.125 + (x - 0.73) * 0.59).abs() < (1.30 - x) * 0.19
                        {
                            c = tone
                        }
                        if face != 1
                            && x > -0.93
                            && x < 0.97
                            && (y + 1.04 + 0.47 * x + 0.13 * (1. - x * x)).abs() < 0.057
                        {
                            c = blend(tone, bg, 0.23)
                        }
                        if face == 2
                            && (x - 0.55).abs() < 0.55
                            && (y - 0.81 + 0.36 * x).abs() < 0.05
                        {
                            c = tone
                        }
                    }
                    for (k, entry) in total.iter_mut().enumerate() {
                        *entry += (c >> (8 * k)) & 255
                    }
                }
            }
            m.pixels[(j * w + i) as usize] =
                (total[0] / 4) | ((total[1] / 4) << 8) | ((total[2] / 4) << 16);
        }
    }
    m
}
