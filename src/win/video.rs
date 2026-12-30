use super::*;
use windows::{
    core::{implement, Interface, Result, BSTR},
    Win32::{Media::MediaFoundation::*, System::Com::*},
};

// Load only on first video. Media Foundation is optional on Windows N.
type Init = unsafe extern "system" fn(u32, u32) -> windows_core::HRESULT;
type Attr = unsafe extern "system" fn(*mut *mut std::ffi::c_void, u32) -> windows_core::HRESULT;
type Stop = unsafe extern "system" fn() -> windows_core::HRESULT;
struct MediaPlatform {
    module: HMODULE,
    create: Attr,
    stop: Stop,
}
impl MediaPlatform {
    unsafe fn start() -> Option<Self> {
        let module = LoadLibraryExW(
            wide("mfplat.dll").as_ptr(),
            null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        if module.is_null() {
            return None;
        }
        let loaded = (|| {
            let init: Init =
                std::mem::transmute(GetProcAddress(module, c"MFStartup".as_ptr() as _)?);
            let create: Attr =
                std::mem::transmute(GetProcAddress(module, c"MFCreateAttributes".as_ptr() as _)?);
            let stop: Stop =
                std::mem::transmute(GetProcAddress(module, c"MFShutdown".as_ptr() as _)?);
            init(MF_VERSION, 0).ok().ok()?;
            Some(Self {
                module,
                create,
                stop,
            })
        })();
        if loaded.is_none() {
            FreeLibrary(module);
        }
        loaded
    }
    unsafe fn attributes(&self) -> Result<IMFAttributes> {
        let mut raw = null_mut();
        (self.create)(&mut raw, 2).ok()?;
        if raw.is_null() {
            return Err(windows_core::Error::from(
                windows::Win32::Foundation::E_POINTER,
            ));
        }
        Ok(IMFAttributes::from_raw(raw))
    }
}
impl Drop for MediaPlatform {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.stop)();
            FreeLibrary(self.module);
        }
    }
}

#[implement(IMFMediaEngineNotify)]
struct Callback {
    panel: usize,
    window: usize,
}
impl IMFMediaEngineNotify_Impl for Callback_Impl {
    fn EventNotify(&self, event: u32, _: usize, _: u32) -> Result<()> {
        if matches!(event, 5 | 10 | 13 | 1000 | 1014) {
            unsafe {
                PostMessageW(self.panel as _, VIDEO_EVT, event as _, self.window as _);
            }
        }
        Ok(())
    }
}
unsafe fn attach(picture: bool) -> Option<HWND> {
    let prog = shell::find("Progman");
    if prog.is_null() {
        return None;
    }
    // Ask Explorer for its wallpaper host. Never use the icon window as a fallback.
    let mut result = 0;
    for p in [0, 1] {
        SendMessageTimeoutW(prog, 0x052c, 13, p, SMTO_ABORTIFHUNG, 600, &mut result);
    }
    let def = wide("SHELLDLL_DefView");
    let worker = wide("WorkerW");
    let view = FindWindowExW(prog, null_mut(), def.as_ptr(), null());
    let raised =
        !view.is_null() && !FindWindowExW(prog, null_mut(), worker.as_ptr(), null()).is_null();
    let mut parent = if raised { prog } else { null_mut() };
    if !raised {
        let mut h = null_mut();
        loop {
            h = FindWindowExW(null_mut(), h, null(), null());
            if h.is_null() {
                break;
            }
            if !FindWindowExW(h, null_mut(), def.as_ptr(), null()).is_null() {
                parent = FindWindowExW(null_mut(), h, worker.as_ptr(), null());
                if !parent.is_null() {
                    break;
                }
            }
        }
    }
    if parent.is_null() {
        return None;
    }
    let mut pt = POINT { x: 0, y: 0 };
    ScreenToClient(parent, &mut pt);
    let h = CreateWindowExW(
        if raised { WS_EX_LAYERED } else { 0 } | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
        wide(if picture { "HaloBackdropV2" } else { "Static" }).as_ptr(),
        null(),
        WS_CHILD | WS_CLIPSIBLINGS,
        pt.x,
        pt.y,
        GetSystemMetrics(0),
        GetSystemMetrics(1),
        parent,
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if h.is_null() {
        return None;
    }
    if raised {
        SetLayeredWindowAttributes(h, 0, 255, LWA_ALPHA);
        SetWindowPos(
            h,
            view,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
    Some(h)
}
pub struct Video {
    pub h: HWND,
    engine: IMFMediaEngine,
    _platform: MediaPlatform,
    paused: bool,
    muted: bool,
    pub ready: bool,
    options: Option<(usize, usize, usize)>,
    pub limited: bool,
    pub start: Instant,
}
unsafe fn engine(
    h: HWND,
    panel: HWND,
    path: &str,
    platform: &MediaPlatform,
) -> Result<IMFMediaEngine> {
    let factory: IMFMediaEngineClassFactory =
        CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
    let a = platform.attributes()?;
    let cb: IMFMediaEngineNotify = Callback {
        panel: panel as _,
        window: h as _,
    }
    .into();
    a.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &cb)?;
    a.SetUINT64(&MF_MEDIA_ENGINE_PLAYBACK_HWND, h as u64)?;
    let mut uri = vec![0u16; 65536];
    let mut n = uri.len() as u32;
    windows_core::HRESULT(UrlCreateFromPathW(
        wide(path).as_ptr(),
        uri.as_mut_ptr(),
        &mut n,
        0,
    ))
    .ok()?;
    let url = BSTR::from_wide(&uri[..n as usize])?;
    let e = factory.CreateInstance(0, &a)?;
    let setup = || -> Result<()> {
        e.SetMuted(true)?;
        e.SetLoop(true)?;
        e.SetAutoPlay(false)?;
        e.SetSource(&url)?;
        e.Load()?;
        Ok(())
    };
    if let Err(err) = setup() {
        let _ = e.Shutdown();
        return Err(err);
    }
    Ok(e)
}
impl Video {
    pub unsafe fn start(panel: HWND, file: &str) -> Option<Self> {
        if !std::path::Path::new(file).is_file() {
            return None;
        }
        let platform = MediaPlatform::start()?;
        let h = attach(false)?;
        if let Ok(e) = engine(h, panel, file, &platform) {
            Some(Self {
                h,
                engine: e,
                _platform: platform,
                paused: true,
                muted: true,
                ready: false,
                options: None,
                limited: false,
                start: Instant::now(),
            })
        } else {
            DestroyWindow(h);
            None
        }
    }
    pub unsafe fn fit(&mut self, s: &Settings) -> bool {
        let Ok(ex) = self.engine.cast::<IMFMediaEngineEx>() else {
            return false;
        };
        let (w, h) = (GetSystemMetrics(0), GetSystemMetrics(1));
        let (mut vw, mut vh) = (0, 0);
        if self
            .engine
            .GetNativeVideoSize(Some(&mut vw), Some(&mut vh))
            .is_err()
            || vw == 0
            || vh == 0
        {
            return false;
        }
        let (uv, rect) = framing(s.get(Opt::Fit), vw, vh, w, h);
        let [left, top, right, bottom] = uv;
        let src = MFVideoNormalizedRect {
            left,
            top,
            right,
            bottom,
        };
        let dst = windows::Win32::Foundation::RECT {
            left: rect.0,
            top: rect.1,
            right: rect.2,
            bottom: rect.3,
        };
        if ex.UpdateVideoStream(Some(&src), Some(&dst), None).is_err() {
            return false;
        }
        self.limited = self
            .engine
            .SetPlaybackRate([0.5, 1., 1.25, 1.5][s.get(Opt::Speed)])
            .is_err();
        self.options = Some((s.get(Opt::Fit), s.get(Opt::Speed), s.get(Opt::Level)));
        self.ready = true;
        ShowWindow(self.h, SW_SHOWNOACTIVATE);
        true
    }
    pub unsafe fn update(&mut self, a: Activity, s: &Settings) -> bool {
        if IsWindow(self.h) == 0
            || (!self.ready && !self.paused && self.start.elapsed().as_secs() > 18)
        {
            return false;
        }
        let key = (s.get(Opt::Fit), s.get(Opt::Speed), s.get(Opt::Level));
        if self.options != Some(key) {
            let _ = self.engine.SetVolume([0.10, 0.25, 0.50, 1.][key.2]);
            if self.ready && !self.fit(s) {
                return false;
            }
        }
        let mute = a.mute(s);
        if mute != self.muted {
            if self.engine.SetMuted(mute).is_err() {
                return false;
            }
            self.muted = mute
        }
        let pause = s.video_pause(a);
        if pause != self.paused {
            if !pause {
                self.start = Instant::now()
            }
            if (if pause {
                self.engine.Pause()
            } else {
                self.engine.Play()
            })
            .is_err()
            {
                return false;
            }
            self.paused = pause
        }
        true
    }
}
impl Drop for Video {
    fn drop(&mut self) {
        unsafe {
            let _ = self.engine.Shutdown();
            DestroyWindow(self.h);
        }
    }
}
pub struct SceneWindow {
    pub h: HWND,
    pub id: usize,
}
impl SceneWindow {
    pub unsafe fn new(id: usize) -> Option<Self> {
        let h = attach(true)?;
        SetWindowLongPtrW(h, GWLP_USERDATA, id as _);
        ShowWindow(h, SW_SHOWNOACTIVATE);
        redraw(h);
        Some(Self { h, id })
    }
}
impl Drop for SceneWindow {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.h);
        }
    }
}
pub unsafe extern "system" fn scene_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_ERASEBKGND {
        return 1;
    }
    if msg != WM_PAINT {
        return DefWindowProcW(h, msg, w, l);
    }
    let mut ps = zeroed();
    let dc = BeginPaint(h, &mut ps);
    let mut r = zeroed();
    GetClientRect(h, &mut r);
    if r.right > 0 && r.bottom > 0 {
        let id = (GetWindowLongPtrW(h, GWLP_USERDATA) as usize).min(5);
        let f = (2240. / r.right as f32)
            .min(1440. / r.bottom as f32)
            .min(1.);
        let img = crate::art::Raster::render(
            id,
            (r.right as f32 * f).max(1.) as i32,
            (r.bottom as f32 * f).max(1.) as i32,
        );
        let p = paint::Paint {
            dc,
            k: 1.,
            apps: &[],
            pins: &[],
        };
        p.image((0, 0, r.right, r.bottom), 0, &img);
    }
    EndPaint(h, &ps);
    0
}
