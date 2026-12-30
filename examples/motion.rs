#![allow(dead_code)]
// Render to a raw RGB stream. Example FFmpeg commands are in START-HERE.txt.
#[path = "../src/art.rs"]
mod art;
#[path = "../src/model.rs"]
mod model;
use art::{blend, Raster};
use std::{
    f32::consts::TAU,
    io::{BufWriter, Write},
};
fn draw(p: &mut Raster, x: i32, y: i32, c: u32, t: f32) {
    if x >= 0 && x < p.w && y >= 0 && y < p.h {
        let k = (y * p.w + x) as usize;
        p.pixels[k] = blend(p.pixels[k], c, t)
    }
}
fn stars(pic: &mut Raster, clock: f32) {
    let w = pic.w as f32;
    let h = pic.h as f32;
    for j in 0..78 {
        let x = ((j * 137 + 23) % 997) as f32 / 997. * w;
        let y = ((j * 51 + 14) % 235) as f32 / 600. * h;
        if (x - w * 0.71).hypot(y - h * 0.35) < h * 0.15 {
            continue;
        }
        let t = clock * TAU * (2 + j % 4) as f32 + j as f32;
        let bright = (0.5 + 0.47 * t.sin()).powi(2);
        for k in -4i32..=4 {
            for a in -4i32..=4 {
                let f = (1. - ((k * k + a * a) as f32 / 16.).sqrt()).max(0.);
                draw(pic, x as i32 + k, y as i32 + a, 0xf0f6ff, bright * f * f);
            }
        }
    }
    for j in 0..4 {
        let t = (clock + j as f32 * 0.27) % 1. * 8.;
        if t > 1. {
            continue;
        }
        for k in 0..280 {
            let life = k as f32 / 280.;
            let tx = ([0.64, 0.36, 0.87, 0.48][j] - t * 0.19 + life * 0.09) * w;
            let ty = ((0.025 + 0.026 * j as f32) + t * 0.21 - life * 0.102) * h;
            let bright = (t * 3.141593).sin() * (1. - life).powi(2);
            for (a, br) in [(-1, 0.07), (0, 0.65), (1, 0.14)] {
                draw(pic, tx as i32, ty as i32 + a, 0xfef4ff, bright * br);
            }
        }
    }
}
fn main() {
    let show = std::env::args().nth(1).as_deref() == Some("eyes");
    let (w, h, frames) = if show {
        (1080, 540, 180)
    } else {
        (1920, 1080, 288)
    };
    let mut bg = Raster::render(0, w, h);
    if show {
        for i in 0..3 {
            let y = 38 + i * 166;
            for j in 0..132 {
                for k in 0..510 {
                    let dx = (k as f32 - 255.).abs() - 189.;
                    let dy = j as f32 - 66.;
                    if dx.max(0.).hypot(dy) < 66. {
                        draw(&mut bg, 285 + k, y + j, 0x08090f, 1.)
                    }
                }
            }
        }
    }
    let mut frame = Raster {
        w,
        h,
        pixels: bg.pixels.clone(),
    };
    let mut out = BufWriter::new(std::io::stdout().lock());
    let mut buf = vec![0; (w * h * 3) as usize];
    for n in 0..frames {
        let time = n as f32 / frames as f32;
        let phi = TAU * time;
        frame.pixels.copy_from_slice(&bg.pixels);
        if !show {
            stars(&mut frame, time);
        }
        if show {
            let gaze = ((phi * 2.).sin().tanh(), (phi * 3.).cos() * 0.72);
            for i in 0..3 {
                let t = (n * 1000 / 30 + i * 1370 + 600) % 6000;
                let e = art::eyes(
                    392,
                    112,
                    i,
                    [0xff374d, 0xba8cff, 0x63e6ff][i],
                    0x08090f,
                    gaze,
                    model::blink(t as u64),
                );
                for row in 0..112 {
                    let idx = (48 + 166 * i + row) * 1080 + 344;
                    frame.pixels[idx..idx + 392]
                        .copy_from_slice(&e.pixels[row * 392..row * 392 + 392]);
                }
            }
        } else {
            for y in 795..h {
                let depth = (y - 795) as f32 / 285.;
                let oscillate = (phi * 3. + y as f32 * 0.154).sin() * (1. + depth * 4.)
                    + (phi * 2. + y as f32 * 0.76).sin() * 2.4;
                let dx = oscillate.floor() as i32;
                let f = oscillate.fract().rem_euclid(1.);
                let brightness = (0.51 + 0.49 * (phi * 2. + y as f32 * 0.39).sin()).powi(3);
                for x in 8..w - 8 {
                    let at = (y * w + x) as usize;
                    let src = (at as i32 + dx) as usize;
                    let base = bg.pixels[at];
                    if base == 0x090c22 {
                        continue;
                    }
                    let c = blend(bg.pixels[src], bg.pixels[src + 1], f);
                    let glint = (1. - (x as f32 - 1360.).abs() / 255.).max(0.).powi(2);
                    frame.pixels[at] = blend(c, 0xffeadb, glint * brightness * (1. - depth) * 0.25);
                }
            }
        }
        for (c, b) in frame.pixels.iter().zip(buf.chunks_exact_mut(3)) {
            b.copy_from_slice(&c.to_be_bytes()[1..])
        }
        out.write_all(&buf).unwrap()
    }
}
