//! Rust renderer for the V2 recipe format. Indices are feedback intensity, not pixel colors.
use serde_json::Value;
use std::f32::consts::TAU;
pub const W: usize = 384;
pub const H: usize = 216;
const N: usize = W * H;
pub struct Preset {
    pub name: String,
    pub spectrum: bool,
    recipe: Value,
    colors: [[u8; 4]; 256],
}
fn rgb(x: &Value) -> [u8; 4] {
    let mut c = (x.as_u64().unwrap_or(0) as u32).to_le_bytes();
    c[3] = 255;
    c
}
pub fn presets(private: Option<&str>) -> Vec<Preset> {
    let v: Value = serde_json::from_str(include_str!("../visualizer/v2.json")).unwrap();
    let p = private
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .unwrap_or(Value::Null);
    let plasma: Value = serde_json::from_str(include_str!("../visualizer/plasma.json")).unwrap();
    let spec: Value = serde_json::from_str(include_str!("../visualizer/spectrum.json")).unwrap();
    let mut out = Vec::new();
    for (src, spectrum) in [
        (&plasma, false),
        (&spec, true),
        (&v["builtin"], false),
        (&v["extras"], false),
        (&v["unused"], false),
        (&v["styles"], true),
        (&p["battery"], false),
        (&p["barswaves"], true),
    ] {
        for r in src.as_array().into_iter().flatten().take(96) {
            let Some(name) = r["title"].as_str() else {
                continue;
            };
            let mut colors = [[0, 0, 0, 255]; 256];
            if spectrum {
                let a = rgb(&r["c1"]);
                let b = if r["c2"].is_null() { a } else { rgb(&r["c2"]) };
                for (i, c) in colors.iter_mut().enumerate() {
                    for j in 0..3 {
                        c[j] = ((a[j] as usize * (255 - i) + b[j] as usize * i) / 255) as u8;
                    }
                }
                colors[0] = rgb(&r["bg"]);
            } else {
                let s = r["palette"].as_str().unwrap_or("");
                if s.len() != 2048 || !s.is_ascii() {
                    continue;
                }
                for (i, c) in colors.iter_mut().enumerate() {
                    for j in 0..3 {
                        let a = i * 8 + j * 2;
                        c[j] = u8::from_str_radix(&s[a..a + 2], 16).unwrap_or_default();
                    }
                }
            }
            out.push(Preset {
                name: name.chars().take(64).collect(),
                spectrum,
                recipe: r.clone(),
                colors,
            });
        }
    }
    out
}
pub fn hash(name: &str) -> u32 {
    name.bytes()
        .fold(2166136261, |h, x| (h ^ x as u32).wrapping_mul(16777619))
}
pub fn pick(seed: u32, section: u64, n: usize) -> usize {
    let mut keys: Vec<usize> = (0..n).collect();
    let mut x = seed;
    for i in (1..n).rev() {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        keys.swap(i, x as usize % (i + 1));
    }
    keys[section as usize % n]
}
pub struct Engine {
    pix: Vec<u8>,
    tmp: Vec<u8>,
    map: Vec<usize>,
    bins: [f32; 64],
    peaks: [f32; 64],
    wave: [f32; 512],
    pub rgba: Vec<u8>,
    fade: Vec<u8>,
    left: f32,
    last: String,
    amp: f32,
}
fn class(x: &Value) -> &str {
    x["class"].as_str().unwrap_or("")
}
fn arg(x: &Value, k: usize) -> f32 {
    x["dbl"][k].as_f64().unwrap_or(0.).clamp(-1024., 1024.) as f32
}
impl Engine {
    pub fn new() -> Self {
        Self {
            pix: vec![0; N],
            tmp: vec![0; N],
            map: vec![0; N],
            bins: [0.; 64],
            peaks: [0.; 64],
            wave: [0.; 512],
            rgba: vec![0; 4 * N],
            fade: vec![0; 4 * N],
            left: 0.,
            last: String::new(),
            amp: 0.,
        }
    }
    fn analyze(&mut self, pcm: &[i16], rate: u32) {
        if pcm.len() < 512 {
            return;
        }
        let x = &pcm[pcm.len() - 512..];
        let mut power = 0.;
        for (i, &v) in x.iter().enumerate() {
            self.wave[i] = v as f32 / 32768.;
            power += self.wave[i] * self.wave[i];
        }
        self.amp = (power / 512.).sqrt().min(0.5) * 2.;
        for i in 0..64 {
            let freq = 55. * 200f32.powf(i as f32 / 64.);
            let coef = 2. * (TAU * (freq / rate.max(8000) as f32).min(0.49)).cos();
            let (mut a, mut b) = (0., 0.);
            for (j, &s) in self.wave.iter().enumerate() {
                let w = 1. - (j as f32 / 256. - 1.).abs();
                let t = s * w + coef * a - b;
                b = a;
                a = t;
            }
            let energy = (a * a + b * b - coef * a * b).max(0.).sqrt();
            let level = ((energy * 1.7).ln_1p() * 0.25).min(1.);
            self.bins[i] = level.max(self.bins[i] * 0.83);
            self.peaks[i] = self.bins[i].max(self.peaks[i] - 0.014);
        }
    }
    fn warp(&mut self, r: &Value) {
        let c = class(r);
        let a = arg(r, 0);
        let b = arg(r, 1);
        for (i, slot) in self.map.iter_mut().enumerate() {
            let (x, y) = ((i % W) as f32 - 192., (i / W) as f32 - 108.);
            let l = x.hypot(y) / 110.;
            let (u, v) = match c {
                "CKaleidoShift" => {
                    let d = TAU / a.clamp(3., 16.);
                    let z = (y.atan2(x) + b + d / 2.).rem_euclid(d) - d / 2.;
                    let k = l * 108.;
                    (z.cos() * k, z.sin().abs() * k)
                }
                "CZoomShift" => (x * (1. - a) - b * y, y * (1. - a) + b * x),
                "CSinShimmerShift" => (x * 0.986 + a * (y * b).sin(), y * 0.99 + a * (x * b).cos()),
                "CStarburstShift" => (x * (0.98 + 0.016 * (y * 0.1).sin()), y * 0.98),
                "CTileShift" => (
                    (x * 1.04 + 192.).rem_euclid(384.) - 192.,
                    (y * 1.04 + 108.).rem_euclid(216.) - 108.,
                ),
                "CLinearShift" => (x - 2., y + 1.),
                "CStretchShift" => (x * (1. - a), y * (1. - b)),
                "CTrigShift" => (
                    x * 0.98 + 3. * (y * 0.065).sin(),
                    y * 0.99 + 2. * (x * 0.05).cos(),
                ),
                "CTrigStretchShift" => (
                    x * (0.97 + 0.028 * (y * 0.05).sin()),
                    y * 0.965 + (x * 0.04).sin(),
                ),
                "CEdgeFalloffShift" => (x * (0.95 + l * 0.04), y * (0.95 + l * 0.04)),
                "CThingusShift" => (
                    x * 0.982 - y * 0.024,
                    y * 0.984 + x * 0.024 + (x * 0.07).cos(),
                ),
                "CRingSpinShift" | "CSwirlShift" | "CTwirlocity" | "CShiitake" => {
                    let z = match c {
                        "CRingSpinShift" => 0.04 * (l * 11.).sin(),
                        "CSwirlShift" => 0.075 / (l + 0.6),
                        "CTwirlocity" => 0.055 * l,
                        _ => 0.05 * (l * 3.).cos(),
                    };
                    (x * 0.98 - y * z, y * 0.98 + x * z)
                }
                _ => (x * 0.98, y * 0.98),
            };
            let (u, v) = ((192. + u).round() as isize, (108. + v).round() as isize);
            *slot = if (0..384).contains(&u) && (0..216).contains(&v) {
                v as usize * W + u as usize
            } else {
                0
            };
        }
    }
    fn dot(&mut self, x: f32, y: f32, k: u8) {
        let (x, y) = (x as i32, y as i32);
        if (1..383).contains(&x) && (1..215).contains(&y) {
            let i = y as usize * W + x as usize;
            self.pix[i] = self.pix[i].max(k);
            for j in [i - 1, i + 1, i - W, i + W] {
                self.pix[j] = self.pix[j].max(k / 2);
            }
        }
    }
    fn line(&mut self, a: (f32, f32), b: (f32, f32), k: u8) {
        let n = (a.0 - b.0).abs().max((a.1 - b.1).abs()).clamp(1., 400.) as usize;
        for i in 0..=n {
            let f = i as f32 / n as f32;
            self.dot(a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f, k);
        }
    }
    fn draw(&mut self, d: &Value, t: f32) {
        let c = class(d);
        let a = arg(d, 0);
        let amp = self.amp;
        match c {
            "CWireCube" => {
                let mut points = [(0., 0.); 8];
                let z = t * (0.5 + arg(d, 2) * 9.);
                let (s, r) = z.sin_cos();
                for (i, p) in points.iter_mut().enumerate() {
                    let v = |b: usize| if i & b != 0 { 1. } else { -1. };
                    let x = r * v(1) - s * v(4);
                    let h = s * v(1) + r * v(4);
                    let y = v(2) * (t * 0.76).cos() + h * (t * 0.76).sin();
                    *p = (192. + x * (48. + amp * 30.), 108. + y * (38. + amp * 20.));
                }
                for i in 0..8 {
                    for b in [1, 2, 4] {
                        if i & b == 0 {
                            self.line(points[i], points[i ^ b], 236);
                        }
                    }
                }
            }
            "CDotPlane" => {
                for j in 0..19 {
                    for i in 0..48 {
                        let h =
                            self.bins[i] * 42. + (i as f32 * 0.3 + t + j as f32 * 0.25).sin() * 12.;
                        self.dot(
                            192. + (i as f32 - 24.) * (4. + j as f32 * 0.34),
                            64. + j as f32 * 7. - h,
                            220,
                        );
                    }
                }
            }
            "CStarTunnel" | "CGalaxy" => {
                for i in 0..a.clamp(120., 400.) as usize {
                    let f = (i as f32 * 0.618034 + t * (0.14 + amp * 0.03)).fract();
                    let r = f * f * 217.;
                    let z = if c == "CGalaxy" {
                        TAU * (i % 3) as f32 / 3. + r * 0.042 + t * 0.6 + i as f32 * 0.001
                    } else {
                        i as f32 * 7.917 + t * 0.07
                    };
                    self.dot(
                        192. + r * z.cos(),
                        108. + r * z.sin() * 0.72,
                        (f * 193. + 60.) as u8,
                    );
                }
            }
            "CWaveEdge" | "CSpectrumEdge" | "CEdgeTrace" | "CEdgeGradiant" | "CCosEdgeGradiant" => {
                for i in 0..W {
                    let y = match c {
                        "CWaveEdge" => self.wave[i].abs() * 82.,
                        "CSpectrumEdge" => self.bins[i / 6] * 68.,
                        "CEdgeTrace" => 8. + 22. * (i as f32 * 0.06 + t).sin().abs(),
                        _ => 4.,
                    };
                    let k = if c.contains("Gradiant") {
                        (135. + 115. * (t + i as f32 * 0.024).cos()) as u8
                    } else {
                        216
                    };
                    self.dot(i as f32, 2. + y, k);
                    self.dot((W - i) as f32, 214. - y, k);
                }
            }
            _ => {
                let loops = if c == "CAtomOrbits" {
                    a.clamp(2., 6.) as usize
                } else {
                    1
                };
                for j in 0..loops {
                    let mut old = None;
                    let phi = j as f32 * TAU / loops as f32 + t * 0.3;
                    for i in 0..=512 {
                        let z = i as f32 * TAU / 512.;
                        let v = self.wave[i % 512];
                        let e = self.bins[(i / 8) % 64];
                        let r = match c {
                            "CKaleidoWave" => {
                                42. + (z * a + t * 1.4).cos() * (16. + 20. * amp) + e * 21.
                            }
                            "CCogRing" => 62. + (z * a + t * 3.).sin().signum() * 7. + e * 20.,
                            "CJDar" => 30. + e * 78.,
                            _ => 46. + arg(d, 2).abs().min(1.) * 35. + v * 45. + amp * 8.,
                        };
                        let (x, y) = match c {
                            "CAtomOrbits" => {
                                let u = (80. + amp * 34.) * z.cos();
                                let w = (24. + v * 15.) * z.sin();
                                (u * phi.cos() - w * phi.sin(), u * phi.sin() + w * phi.cos())
                            }
                            "CForkBolt" => (
                                i as f32 * 0.75 - 192.,
                                (z * 2. + t * 5.).cos() * 28. + v * 96. + (z * 31.).sin() * e * 15.,
                            ),
                            "CJiggyScribble" => (
                                (z * 3. + t * 0.6).sin() * (82. + v * 52.),
                                (z * 2. + t).cos() * (52. + v * 28.),
                            ),
                            _ => (r * (z + t * 0.26).cos(), r * (z + t * 0.26).sin()),
                        };
                        let point = (192. + x, 108. + y);
                        if let Some(o) = old {
                            self.line(o, point, (171. + e * 82.) as u8);
                        }
                        old = Some(point);
                    }
                }
            }
        }
    }
    fn bars(&mut self, s: &Value, t: f32) {
        let mode = s["mode"].as_u64().unwrap_or(0);
        if s["trail"].as_i64().unwrap_or(0) == 0 {
            self.pix.fill(0);
        } else {
            let fade = s["fade"].as_u64().unwrap_or(25) as u8;
            for k in &mut self.pix {
                *k = k.saturating_sub(fade);
            }
        }
        if mode >= 3 {
            let mut old = (0., 108.);
            for x in 0..W {
                let y = 108. + self.wave[x] * 126. + (t + x as f32 * 0.025).sin() * 4.;
                if mode == 3 {
                    self.line(old, (x as f32, y), 240);
                } else {
                    self.dot(x as f32, y, 240);
                }
                old = (x as f32, y);
            }
        } else {
            let show_peaks = s["showPeaks"].as_bool() == Some(true);
            let n = [20, 50, 192][mode as usize];
            let gap = (s["gap"].as_u64().unwrap_or(0) as usize / 2).min(W / n - 1);
            for i in 0..n {
                let b = i * 64 / n;
                let h = (self.bins[b] * 183.) as usize;
                let y = 198 - (self.peaks[b] * 183.) as usize;
                for x in i * W / n..(i + 1) * W / n - gap {
                    for j in 0..h {
                        self.pix[(199 - j) * W + x] = (1 + j * 254 / 183) as u8;
                    }
                    if show_peaks {
                        self.pix[y * W + x] = 255;
                    }
                }
            }
        }
    }
    pub fn render(&mut self, p: &Preset, t: f32, pcm: &[i16], rate: u32) {
        self.analyze(pcm, rate);
        if self.last != p.name {
            if !self.last.is_empty() {
                self.fade.copy_from_slice(&self.rgba);
                self.left = 1.;
            }
            self.pix.fill(0);
            self.last = p.name.clone();
            if !p.spectrum {
                self.warp(&p.recipe["current"]);
            }
        }
        if p.spectrum {
            self.bars(&p.recipe["set"], t);
        } else {
            for d in p.recipe["pre"].as_array().into_iter().flatten().take(8) {
                self.draw(d, t);
            }
            for (i, k) in self.tmp.iter_mut().enumerate() {
                let j = self.map[i];
                let src = self.pix[j] as u16;
                *k = if j > W && j < N - W - 1 {
                    ((src * 5
                        + self.pix[j - 1] as u16
                        + self.pix[j + 1] as u16
                        + self.pix[j + W] as u16)
                        / 8) as u8
                } else {
                    src as u8
                };
                *k = k.saturating_sub(3);
            }
            std::mem::swap(&mut self.pix, &mut self.tmp);
            for d in p.recipe["post"].as_array().into_iter().flatten().take(8) {
                self.draw(d, t);
            }
        }
        for (i, c) in self.rgba.chunks_exact_mut(4).enumerate() {
            c.copy_from_slice(&p.colors[self.pix[i] as usize]);
        }
        if self.left > 0. {
            for (x, y) in self.rgba.iter_mut().zip(self.fade.iter()) {
                *x = (*x as f32 * (1. - self.left) + *y as f32 * self.left) as u8;
            }
            self.left = (self.left - 0.075).max(0.);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_recipes_draw() {
        let a = presets(None);
        assert_eq!(a.len(), 41);
        let pcm: Vec<_> = (0..512)
            .map(|i| ((i as f32 * 0.154).sin() * 22000.) as i16)
            .collect();
        for p in a {
            let mut g = Engine::new();
            g.render(&p, 2., &pcm, 44100);
            assert!(
                g.rgba.chunks_exact(4).any(|c| c != &g.rgba[..4]),
                "{}",
                p.name
            );
        }
    }
    #[test]
    fn repeatable() {
        let n = 41;
        let mut order: Vec<_> = (0..n as u64)
            .map(|i| pick(hash("CD-ROM Lounge"), i, n))
            .collect();
        assert_eq!(order[3], pick(hash("CD-ROM Lounge"), 3, n));
        order.sort();
        order.dedup();
        assert_eq!(order.len(), n);
    }
}
