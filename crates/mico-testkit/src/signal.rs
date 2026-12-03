//! Test signals and their analysis.

pub const RATE: f32 = 48_000.0;

pub fn db(x: f32) -> f32 {
    if x <= 0.0 {
        f32::NEG_INFINITY
    } else {
        20.0 * x.log10()
    }
}

pub fn from_db(d: f32) -> f32 {
    10f32.powf(d / 20.0)
}

pub fn sine(freq: f32, dbfs: f32, frames: usize) -> Vec<f32> {
    let a = from_db(dbfs);
    (0..frames)
        .map(|i| (std::f32::consts::TAU * freq * i as f32 / RATE).sin() * a)
        .collect()
}

pub fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, s| m.max(s.abs()))
}

pub fn rms(x: &[f32]) -> f32 {
    if x.is_empty() {
        return 0.0;
    }
    ((x.iter().map(|s| (*s as f64).powi(2)).sum::<f64>()) / x.len() as f64).sqrt() as f32
}

/// Amplitude (peak) of the `freq` component, estimated with the Goertzel algorithm.
pub fn tone_amplitude(x: &[f32], freq: f32) -> f32 {
    if x.is_empty() {
        return 0.0;
    }
    let w = std::f64::consts::TAU * freq as f64 / RATE as f64;
    let coeff = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0f64, 0.0f64);
    for &v in x {
        let s0 = v as f64 + coeff * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    let power = s1 * s1 + s2 * s2 - coeff * s1 * s2;
    (2.0 * power.max(0.0).sqrt() / x.len() as f64) as f32
}

/// Level of a tone in dBFS (peak).
pub fn tone_db(x: &[f32], freq: f32) -> f32 {
    db(tone_amplitude(x, freq))
}

/// Counts 10 ms windows where the signal deviates from a pure tone at `freq` by more than
/// `tolerance` (dropouts, clicks, repeated blocks all show up as large residuals).
pub fn glitches(x: &[f32], freq: f32, tolerance: f32) -> usize {
    let n = 480;
    let w = std::f64::consts::TAU * freq as f64 / RATE as f64;
    let mut bad = 0;
    for (k, win) in x.chunks_exact(n).enumerate() {
        let t0 = k * n;
        // least squares fit of a*sin + b*cos + c
        let mut m = [[0.0f64; 3]; 3];
        let mut v = [0.0f64; 3];
        for (i, &y) in win.iter().enumerate() {
            let p = w * (t0 + i) as f64;
            let basis = [p.sin(), p.cos(), 1.0];
            for r in 0..3 {
                v[r] += basis[r] * y as f64;
                for c in 0..3 {
                    m[r][c] += basis[r] * basis[c];
                }
            }
        }
        let Some(coef) = solve3(m, v) else { continue };
        let worst = win
            .iter()
            .enumerate()
            .map(|(i, &y)| {
                let p = w * (t0 + i) as f64;
                (y as f64 - (coef[0] * p.sin() + coef[1] * p.cos() + coef[2])).abs()
            })
            .fold(0.0f64, f64::max);
        if worst > tolerance as f64 {
            bad += 1;
        }
    }
    bad
}

#[allow(clippy::needless_range_loop)]
fn solve3(mut m: [[f64; 3]; 3], mut v: [f64; 3]) -> Option<[f64; 3]> {
    for i in 0..3 {
        let p = (i..3).max_by(|&a, &b| m[a][i].abs().total_cmp(&m[b][i].abs()))?;
        if m[p][i].abs() < 1e-12 {
            return None;
        }
        m.swap(i, p);
        v.swap(i, p);
        for r in 0..3 {
            if r != i {
                let f = m[r][i] / m[i][i];
                for c in 0..3 {
                    m[r][c] -= f * m[i][c];
                }
                v[r] -= f * v[i];
            }
        }
    }
    Some([v[0] / m[0][0], v[1] / m[1][1], v[2] / m[2][2]])
}

/// First and last frame where the `freq` tone is louder than `threshold_db`, in 10 ms steps.
pub fn tone_span(x: &[f32], freq: f32, threshold_db: f32) -> Option<(usize, usize)> {
    let n = 480;
    let on: Vec<usize> = x
        .chunks_exact(n)
        .enumerate()
        .filter(|(_, w)| tone_db(w, freq) > threshold_db)
        .map(|(i, _)| i * n)
        .collect();
    Some((*on.first()?, *on.last()? + n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goertzel_measures_tone_level() {
        let x = sine(1000.0, -12.0, 48_000);
        assert!((tone_db(&x, 1000.0) + 12.0).abs() < 0.1);
        assert!(tone_db(&x, 3000.0) < -60.0);
    }

    #[test]
    fn glitch_detector_finds_dropouts() {
        let mut x = sine(1000.0, -12.0, 48_000);
        assert_eq!(glitches(&x, 1000.0, 0.01), 0);
        for s in &mut x[10_000..10_100] {
            *s = 0.0;
        }
        assert!(glitches(&x, 1000.0, 0.01) >= 1);
    }

    #[test]
    fn tone_span_finds_burst() {
        let mut x = vec![0.0f32; 48_000];
        let b = sine(3000.0, -6.0, 9600);
        x[24_000..33_600].copy_from_slice(&b);
        let (a, e) = tone_span(&x, 3000.0, -40.0).unwrap();
        assert!((a as i64 - 24_000).abs() <= 480 && (e as i64 - 33_600).abs() <= 480);
    }
}
