//! The app icon (a shaded cube), drawn in code so no image files are needed.

fn inside(p: (f32, f32), poly: &[(f32, f32)]) -> bool {
    let mut c = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[j]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            c = !c;
        }
        j = i;
    }
    c
}

/// RGBA pixels of a square icon of the given size.
pub fn rgba(size: u32) -> Vec<u8> {
    let s = size as f32;
    let mut out = vec![0u8; (size * size * 4) as usize];
    // rounded light background
    let r = s * 0.22;
    let c = (s * 0.5, s * 0.5);
    let k = s * 0.34; // cube half-width
    let top = [(c.0, c.1 - k * 1.0), (c.0 + k, c.1 - k * 0.5), (c.0, c.1), (c.0 - k, c.1 - k * 0.5)];
    let left = [(c.0 - k, c.1 - k * 0.5), (c.0, c.1), (c.0, c.1 + k * 1.1), (c.0 - k, c.1 + k * 0.6)];
    let right = [(c.0, c.1), (c.0 + k, c.1 - k * 0.5), (c.0 + k, c.1 + k * 0.6), (c.0, c.1 + k * 1.1)];
    for y in 0..size {
        for x in 0..size {
            let mut acc = [0f32; 4];
            // 4x supersampling for smooth edges
            for sy in 0..2 {
                for sx in 0..2 {
                    let p = (x as f32 + 0.25 + sx as f32 * 0.5, y as f32 + 0.25 + sy as f32 * 0.5);
                    let dx = (p.0 - s * 0.5).abs() - (s * 0.5 - r - s * 0.04);
                    let dy = (p.1 - s * 0.5).abs() - (s * 0.5 - r - s * 0.04);
                    let d = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
                    if d > r {
                        continue;
                    }
                    let col = if inside(p, &top) {
                        [120.0, 185.0, 250.0]
                    } else if inside(p, &left) {
                        [38.0, 120.0, 220.0]
                    } else if inside(p, &right) {
                        [22.0, 82.0, 170.0]
                    } else {
                        let t = p.1 / s;
                        [250.0 - 20.0 * t, 251.0 - 16.0 * t, 253.0 - 10.0 * t]
                    };
                    acc[0] += col[0];
                    acc[1] += col[1];
                    acc[2] += col[2];
                    acc[3] += 255.0;
                }
            }
            let i = ((y * size + x) * 4) as usize;
            let n = (acc[3] / 255.0).max(1.0);
            out[i] = (acc[0] / n) as u8;
            out[i + 1] = (acc[1] / n) as u8;
            out[i + 2] = (acc[2] / n) as u8;
            out[i + 3] = (acc[3] / 4.0) as u8;
        }
    }
    out
}
