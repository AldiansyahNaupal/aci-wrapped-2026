pub const TOTAL_DURATION: f32 = 134.0;

/// 15 scene start timestamps (134.0s = 2m 14s).
pub const S1_OPENING: f32 = 0.0;
pub const S2_KARYAWAN: f32 = 7.0;
pub const S3_BARU: f32 = 16.0;
pub const S4_GENERASI: f32 = 25.0;
pub const S5_LOYALITAS: f32 = 35.0;
pub const S6_PENSIUN: f32 = 44.0;
pub const S7_TRAINING: f32 = 53.0;
pub const S8_SISTEM: f32 = 63.0;
pub const S9_MENU: f32 = 73.0;
pub const S10_JUMAT: f32 = 81.0;
pub const S11A_CNY: f32 = 90.0;
pub const S11B_HBH: f32 = 96.0;
pub const S11C_FEST: f32 = 102.0;
pub const S12_TYDK: f32 = 108.0;
pub const S13_CLOSING: f32 = 126.0;

pub const SCENE_BOUNDARIES: [f32; 14] = [
    S2_KARYAWAN,
    S3_BARU,
    S4_GENERASI,
    S5_LOYALITAS,
    S6_PENSIUN,
    S7_TRAINING,
    S8_SISTEM,
    S9_MENU,
    S10_JUMAT,
    S11A_CNY,
    S11B_HBH,
    S11C_FEST,
    S12_TYDK,
    S13_CLOSING,
];

/// Downbeats from beats.json (117.5 BPM) covering 0..134s.
pub const DOWNBEATS: [f32; 66] = [
    1.068, 3.065, 5.062, 7.059, 9.056, 11.076, 13.073, 15.070,
    17.067, 19.064, 21.060, 23.057, 25.054, 27.051, 29.048, 31.068,
    33.065, 35.062, 37.059, 39.056, 41.053, 43.073, 45.070, 47.067,
    49.064, 51.061, 53.058, 55.055, 57.051, 59.072, 61.068, 63.065,
    65.062, 67.059, 69.079, 71.076, 73.073, 75.070, 77.067, 79.064,
    81.061, 83.058, 85.055, 87.052, 89.072, 91.069, 93.066, 95.062,
    97.059, 99.056, 101.053, 103.073, 105.070, 107.067, 109.064, 111.061,
    113.081, 115.078, 117.075, 119.072, 121.069, 123.066, 125.063, 127.060,
    129.060, 131.060,
];

pub fn beat_pulse(t: f32) -> f32 {
    let mut best = 0.0_f32;
    for &b in &DOWNBEATS {
        let dt = t - b;
        if dt >= 0.0 && dt < 0.45 {
            let p = (-dt * 9.5).exp();
            if p > best {
                best = p;
            }
        }
        let dt2 = t - (b + 1.0);
        if dt2 >= 0.0 && dt2 < 0.35 {
            let p = (-dt2 * 12.0).exp() * 0.55;
            if p > best {
                best = p;
            }
        }
    }
    best
}

pub fn impact_wave(local_t: f32, hit_at: f32) -> f32 {
    let dt = local_t - hit_at;
    if dt <= 0.0 || dt >= 1.45 {
        0.0
    } else {
        dt / 1.45
    }
}
