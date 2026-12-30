use super::*;
pub struct Paint<'a> {
    pub dc: HDC,
    pub k: f32,
    pub apps: &'a [(HWND, HICON)],
    pub pins: &'a [HICON],
}
fn col(c: u32) -> u32 {
    (c & 255) << 16 | c & 0xff00 | c >> 16
}
impl Paint<'_> {
    fn px(&self, i: i32) -> i32 {
        (i as f32 * self.k).round() as i32
    }
    fn points(&self, pts: &[(i32, i32)]) -> Vec<POINT> {
        pts.iter()
            .map(|&(x, y)| POINT {
                x: self.px(x),
                y: self.px(y),
            })
            .collect()
    }
}
impl Canvas for Paint<'_> {
    fn image(&self, (x, y, w, h): Box4, r: i32, im: &crate::art::Raster) {
        unsafe {
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = im.w;
            info.bmiHeader.biHeight = -im.h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let (l, t, right, bt) = (self.px(x), self.px(y), self.px(x + w), self.px(y + h));
            let save = SaveDC(self.dc);
            if r > 0 {
                let range =
                    CreateRoundRectRgn(l, t, right + 1, bt + 1, self.px(r * 2), self.px(r * 2));
                ExtSelectClipRgn(self.dc, range, RGN_AND);
                DeleteObject(range);
            }
            SetStretchBltMode(self.dc, HALFTONE);
            SetBrushOrgEx(self.dc, 0, 0, null_mut());
            StretchDIBits(
                self.dc,
                l,
                t,
                right - l,
                bt - t,
                0,
                0,
                im.w,
                im.h,
                im.pixels.as_ptr() as _,
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            RestoreDC(self.dc, save);
        }
    }
    fn karaoke(&self, w: i32, y: i32, size: i32, a: u32, s: &str, pct: f32) {
        unsafe {
            self.txt(16, y, w - 32, size, true, true, MUTED, s);
            let dc = self.dc;
            let save = SaveDC(dc);
            let font = CreateFontW(
                -self.px(size),
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                wide("Segoe UI").as_ptr(),
            );
            SelectObject(dc, font);
            let t = wide(s);
            let mut extent: SIZE = zeroed();
            GetTextExtentPoint32W(dc, t.as_ptr(), t.len() as i32 - 1, &mut extent);
            let width = extent.cx.min(self.px(w - 32));
            let end = (self.px(w) - width) / 2 + (pct * width as f32) as i32;
            IntersectClipRect(dc, 0, 0, end, self.px(y + size));
            self.txt(16, y, w - 32, size, true, true, a, s);
            RestoreDC(dc, save);
            DeleteObject(font);
        }
    }

    fn rect(&self, (x, y, w, h): Box4, r: i32, c: u32) {
        unsafe {
            let d = self.dc;
            let brush = GetStockObject(DC_BRUSH);
            let old = SelectObject(d, brush);
            let pen = SelectObject(d, GetStockObject(NULL_PEN));
            SetDCBrushColor(d, col(c));
            let l = self.px(x);
            let t = self.px(y);
            let right = self.px(x + w);
            let bottom = self.px(y + h);
            if r == 0 {
                FillRect(
                    d,
                    &RECT {
                        left: l,
                        top: t,
                        right,
                        bottom,
                    },
                    brush,
                );
            } else {
                RoundRect(
                    d,
                    l,
                    t,
                    right + 1,
                    bottom + 1,
                    self.px(r * 2),
                    self.px(r * 2),
                );
            }
            SelectObject(d, old);
            SelectObject(d, pen);
        }
    }
    fn txt(&self, x: i32, y: i32, w: i32, size: i32, bold: bool, center: bool, c: u32, s: &str) {
        unsafe {
            let f = CreateFontW(
                -self.px(size),
                0,
                0,
                0,
                if bold { 600 } else { 400 },
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                wide("Segoe UI").as_ptr(),
            );
            let d = self.dc;
            let old = SelectObject(d, f);
            SetBkMode(d, TRANSPARENT as i32);
            SetTextColor(d, col(c));
            let mut r = RECT {
                left: self.px(x),
                top: self.px(y - size),
                right: self.px(x + w),
                bottom: self.px(y + size),
            };
            DrawTextW(
                d,
                wide(s).as_ptr(),
                -1,
                &mut r,
                DT_SINGLELINE
                    | DT_VCENTER
                    | DT_NOPREFIX
                    | DT_END_ELLIPSIS
                    | if center { DT_CENTER } else { 0 },
            );
            SelectObject(d, old);
            DeleteObject(f);
        }
    }
    fn poly(&self, pts: &[(i32, i32)], c: u32) {
        unsafe {
            let brush = SelectObject(self.dc, GetStockObject(DC_BRUSH));
            let pen = SelectObject(self.dc, GetStockObject(NULL_PEN));
            SetDCBrushColor(self.dc, col(c));
            Polygon(self.dc, self.points(pts).as_ptr(), pts.len() as i32);
            SelectObject(self.dc, pen);
            SelectObject(self.dc, brush);
        }
    }
    fn line(&self, pts: &[(i32, i32)], weight: i32, c: u32) {
        unsafe {
            let p = CreatePen(PS_SOLID, self.px(weight), col(c));
            let old = SelectObject(self.dc, p);
            Polyline(self.dc, self.points(pts).as_ptr(), pts.len() as i32);
            SelectObject(self.dc, old);
            DeleteObject(p);
        }
    }
    fn icon(&self, x: i32, y: i32, size: i32, idx: usize) {
        unsafe {
            if let Some(ic) = if idx < self.pins.len() {
                Some(self.pins[idx])
            } else {
                self.apps.get(idx - self.pins.len()).map(|p| p.1)
            } {
                DrawIconEx(
                    self.dc,
                    self.px(x),
                    self.px(y),
                    ic,
                    self.px(size),
                    self.px(size),
                    0,
                    null_mut(),
                    DI_NORMAL,
                );
            }
        }
    }
}
pub unsafe fn buffer(h: HWND, draw: impl FnOnce(HDC)) {
    let mut ps = zeroed();
    let dc = BeginPaint(h, &mut ps);
    let mut r = zeroed();
    GetClientRect(h, &mut r);
    let back = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, r.right, r.bottom);
    if !bmp.is_null() && !back.is_null() {
        let old = SelectObject(back, bmp);
        draw(back);
        BitBlt(dc, 0, 0, r.right, r.bottom, back, 0, 0, SRCCOPY);
        SelectObject(back, old);
    } else {
        draw(dc)
    }
    DeleteObject(bmp);
    DeleteDC(back);
    EndPaint(h, &ps);
}
