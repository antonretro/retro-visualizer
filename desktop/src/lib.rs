mod patterns;
use patterns::*;
struct Render {
    g: Engine,
    p: Vec<Preset>,
    pcm: [i16; 512],
    idx: usize,
    samples: u64,
    frame: u64,
    rate: u32,
    pixels: Vec<u8>,
    ok: bool,
    manual: Option<usize>,
    last: usize,
}
#[no_mangle]
pub extern "C" fn anton_new(rate: u32) -> *mut std::ffi::c_void {
    std::panic::catch_unwind(|| {
        let custom = std::env::var_os("RETRO_THEME_FILE")
            .map(std::path::PathBuf::from)
            .or_else(|| Some(std::env::current_exe().ok()?.parent()?.join("themes.json")))
            .filter(|f| {
                f.metadata()
                    .map_or(false, |m| m.is_file() && m.len() <= 2_000_000)
            })
            .and_then(|f| std::fs::read_to_string(f).ok());
        let p = presets(custom.as_deref());
        if p.is_empty() || rate == 0 {
            return std::ptr::null_mut();
        }
        Box::into_raw(Box::new(Render {
            g: Engine::new(),
            p,
            pcm: [0; 512],
            idx: 0,
            samples: 0,
            frame: 0,
            rate,
            pixels: vec![0; W * H * 4],
            ok: true,
            manual: None,
            last: 0,
        })) as _
    })
    .unwrap_or(std::ptr::null_mut())
}
#[no_mangle]
pub unsafe extern "C" fn anton_free(ptr: *mut std::ffi::c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut Render))
    }
}
#[no_mangle]
pub unsafe extern "C" fn anton_audio(
    ptr: *mut std::ffi::c_void,
    x: *const f32,
    n: usize,
    channels: u32,
) -> i32 {
    if ptr.is_null() || x.is_null() || channels == 0 || n > 1 << 25 {
        return 0;
    }
    let r = &mut *(ptr as *mut Render);
    if !r.ok {
        return 0;
    }
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        for v in std::slice::from_raw_parts(x, n).chunks_exact(channels as usize) {
            r.pcm[r.idx] = (v.iter().sum::<f32>() * (32767. / channels as f32)) as i16;
            r.idx = (r.idx + 1) & 511;
            r.samples += 1;
        }
        let frame = r.samples * 30 / r.rate as u64;
        if frame == r.frame {
            return 0;
        }
        r.frame = frame;
        let mut pcm = r.pcm;
        pcm.rotate_left(r.idx);
        let t = r.samples as f32 / r.rate as f32;
        let pat = r
            .manual
            .unwrap_or_else(|| (frame as usize / 540 * 13 + 1) % r.p.len());
        r.last = pat;
        r.g.render(&r.p[pat], t, &pcm, r.rate);
        let k = if frame < 540 {
            1.
        } else {
            ((frame % 540 + 1) as f32 / 14.).min(1.)
        };
        for (src, dst) in r.g.rgba.chunks_exact(4).zip(r.pixels.chunks_exact_mut(4)) {
            for i in 0..3 {
                dst[i] = (dst[i] as f32 * (1. - k) + src[2 - i] as f32 * k) as u8;
            }
            dst[3] = 255;
        }
        1
    }))
    .unwrap_or_else(|_| {
        r.ok = false;
        0
    })
}
#[no_mangle]
pub unsafe extern "C" fn anton_pixels(ptr: *mut std::ffi::c_void) -> *const u8 {
    (&*(ptr as *mut Render)).pixels.as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn anton_step(ptr: *mut std::ffi::c_void, dir: i32) {
    let r = &mut *(ptr as *mut Render);
    r.manual = match dir {
        0 => None,
        2 => Some(r.p.len() - 1),
        _ => Some((r.last as i32 + dir).rem_euclid(r.p.len() as i32) as usize),
    };
}
#[no_mangle]
pub unsafe extern "C" fn anton_name(ptr: *mut std::ffi::c_void, out: *mut u16) {
    let r = &*(ptr as *mut Render);
    let s = format!(
        "{}    /    {}",
        r.p[r.last].name,
        if r.manual.is_some() { "Hold" } else { "Auto" }
    );
    for (i, c) in s.encode_utf16().take(155).chain(Some(0)).enumerate() {
        *out.add(i) = c;
    }
}
