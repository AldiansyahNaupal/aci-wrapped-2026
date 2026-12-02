pub const TOTAL_DURATION: f32 = 127.060;

/// Exact scene start/end boundaries from beats.json snap_downbeat.
pub const S1_START: f32 = 0.000;
pub const S2_START: f32 = 7.059;
pub const S3_START: f32 = 17.067;
pub const S4_START: f32 = 27.051;
pub const S5_START: f32 = 39.056;
pub const S6_START: f32 = 49.064;
pub const S7_START: f32 = 61.068;
pub const S8_START: f32 = 73.073;
pub const S9_START: f32 = 81.061;
pub const S10_START: f32 = 91.069;
pub const S11_START: f32 = 101.053;
pub const S12_START: f32 = 117.075;

/// Full downbeats_detik from beats.json (every 4 beats, 117.5 BPM).
pub const DOWNBEATS: [f32; 64] = [
    1.068, 3.065, 5.062, 7.059, 9.056, 11.076, 13.073, 15.070,
    17.067, 19.064, 21.060, 23.057, 25.054, 27.051, 29.048, 31.068,
    33.065, 35.062, 37.059, 39.056, 41.053, 43.073, 45.070, 47.067,
    49.064, 51.061, 53.058, 55.055, 57.051, 59.072, 61.068, 63.065,
    65.062, 67.059, 69.079, 71.076, 73.073, 75.070, 77.067, 79.064,
    81.061, 83.058, 85.055, 87.052, 89.072, 91.069, 93.066, 95.062,
    97.059, 99.056, 101.053, 103.073, 105.070, 107.067, 109.064, 111.061,
    113.081, 115.078, 117.075, 119.072, 121.069, 123.066, 125.063, 127.060,
];

/// Beat pulse in 0.0..1.0 decaying sharply after each downbeat/half-beat.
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
        // Subtle half-downbeat (~1.0s) pulse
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

/// Returns 0.0..1.0 shockwave progress over 1.45s after `hit_at` for interactive hex shader ripple.
pub fn impact_wave(local_t: f32, hit_at: f32) -> f32 {
    let dt = local_t - hit_at;
    if dt <= 0.0 || dt >= 1.45 {
        0.0
    } else {
        dt / 1.45
    }
}
