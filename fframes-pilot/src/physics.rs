use fframes::Svgr;
use crate::camera3d::{Camera3D, Vec3};

/// Real beat timestamps from beats.json (101.053..117.075 shifted to 0..16s).
const BEATS_REL: [f32; 33] = [
    0.000, 0.511, 0.999, 1.510, 2.020, 2.508, 3.019, 3.506,
    4.017, 4.505, 5.016, 5.503, 6.014, 6.525, 7.013, 7.500,
    8.011, 8.522, 9.010, 9.497, 10.008, 10.519, 11.007, 11.517,
    12.028, 12.516, 13.027, 13.514, 14.025, 14.536, 15.047, 15.534,
    16.022,
];

pub fn beat_pulse(t: f32) -> f32 {
    let mut best = 0.0_f32;
    for &b in &BEATS_REL {
        let dt = t - b;
        if dt >= 0.0 && dt < 0.40 {
            let p = (-dt * 11.0).exp();
            if p > best {
                best = p;
            }
        }
    }
    best
}

pub fn clamp01(t: f32) -> f32 {
    t.clamp(0.0, 1.0)
}

pub fn window(t: f32, start: f32, dur: f32) -> f32 {
    if dur <= 0.0 {
        return if t >= start { 1.0 } else { 0.0 };
    }
    clamp01((t - start) / dur)
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - clamp01(t);
    1.0 - u * u * u
}

pub fn back_out(t: f32, s: f32) -> f32 {
    let u = clamp01(t) - 1.0;
    1.0 + u * u * ((s + 1.0) * u + s)
}

/// Real parabolic gravity + damped elastic bounce height in meters.
/// Drops from `drop_h` at elapsed=0, hits y=0, bounces with `restitution`.
pub fn gravity_bounce_y(elapsed: f32, drop_h: f32, g: f32, restitution: f32) -> f32 {
    if elapsed <= 0.0 {
        return drop_h;
    }
    let t_hit0 = (2.0 * drop_h / g).sqrt();
    if elapsed < t_hit0 {
        return (drop_h - 0.5 * g * elapsed * elapsed).max(0.0);
    }
    let mut t_rem = elapsed - t_hit0;
    let mut v = g * t_hit0 * restitution;
    for _ in 0..4 {
        let air_time = 2.0 * v / g;
        if air_time < 0.03 {
            return 0.0;
        }
        if t_rem < air_time {
            return (v * t_rem - 0.5 * g * t_rem * t_rem).max(0.0);
        }
        t_rem -= air_time;
        v *= restitution;
    }
    0.0
}

fn hash_f(i: usize, salt: usize) -> f32 {
    let n = ((i.wrapping_mul(374761393)).wrapping_add(salt.wrapping_mul(668265263))) as u32;
    let m = (n ^ (n >> 13)).wrapping_mul(1274126177);
    let r = m ^ (m >> 16);
    (r & 0xFFFF) as f32 / 65535.0
}

/// 3D world-space physics particles (buoyancy orbs, sparks, motes) + velocity motion-blur streaks.
pub fn render_physics_particles<'a>(
    cam: &Camera3D,
    t: f32,
    stage_f: f32,
    transit_speed: f32,
) -> Svgr<'a> {
    let mut nodes: Vec<Svgr<'a>> = Vec::new();

    // Station 1: Buoyant cyan/emerald orbs rising in 3D space around X=0
    let a0 = (1.0 - (stage_f - 0.0).abs()).clamp(0.0, 1.0);
    if a0 > 0.02 {
        for i in 0..22 {
            let speed = 0.7 + hash_f(i, 1) * 0.9;
            let phase = (t * speed * 0.28 + hash_f(i, 2)).fract();
            let px = -5.8 + hash_f(i, 3) * 11.6 + (t * 1.3 + i as f32).sin() * 0.28;
            let py = 0.1 + phase * 5.2;
            let pz = -2.2 + hash_f(i, 4) * 4.4;
            if let (Some((sx, sy, _)), Some(ps)) = (cam.project(Vec3::new(px, py, pz)), cam.pixel_scale_at(Vec3::new(px, py, pz))) {
                let r = ((0.035 + hash_f(i, 5) * 0.055) * ps).clamp(2.5, 22.0);
                let op = (1.0 - (phase - 0.5).abs() * 2.0).clamp(0.0, 1.0) * 0.65 * a0;
                let col = if i % 3 == 0 { "#64F5C8" } else { "#4CE0FF" };
                nodes.push(fframes::svgr!(
                    <g opacity={op}>
                        <circle cx={sx} cy={sy} r={r * 1.9} fill={col} fill-opacity="0.22" />
                        <circle cx={sx} cy={sy} r={r} fill={col} stroke="#FFFFFF" stroke-width="1.2" stroke-opacity="0.7" />
                    </g>
                ));
            }
        }
    }

    // Station 2: Golden roasting embers + gravity-arc sparks around X=26
    let a1 = (1.0 - (stage_f - 1.0).abs()).clamp(0.0, 1.0);
    if a1 > 0.02 {
        for i in 0..24 {
            let speed = 0.55 + hash_f(i, 11) * 0.75;
            let phase = (t * speed * 0.30 + hash_f(i, 12)).fract();
            let px = 20.5 + hash_f(i, 13) * 11.0 + (t * 1.8 + i as f32 * 0.7).sin() * 0.35;
            let py = 0.2 + phase * 4.8;
            let pz = -2.0 + hash_f(i, 14) * 4.2;
            if let (Some((sx, sy, _)), Some(ps)) = (cam.project(Vec3::new(px, py, pz)), cam.pixel_scale_at(Vec3::new(px, py, pz))) {
                let r = ((0.028 + hash_f(i, 15) * 0.045) * ps).clamp(2.0, 16.0);
                let op = (1.0 - phase) * 0.78 * a1;
                let col = if i % 2 == 0 { "#FFC864" } else { "#FF8E4D" };
                nodes.push(fframes::svgr!(
                    <g opacity={op}>
                        <circle cx={sx} cy={sy} r={r * 2.0} fill={col} fill-opacity="0.25" />
                        <circle cx={sx} cy={sy} r={r} fill="#FFF2CC" />
                    </g>
                ));
            }
        }
    }

    // Station 3: Ascending luminous data motes around X=52
    let a2 = (1.0 - (stage_f - 2.0).abs()).clamp(0.0, 1.0);
    if a2 > 0.02 {
        for i in 0..22 {
            let phase = (t * (0.25 + hash_f(i, 21) * 0.25) + hash_f(i, 22)).fract();
            let px = 45.5 + hash_f(i, 23) * 13.0;
            let py = 0.2 + phase * 5.2;
            let pz = -2.0 + hash_f(i, 24) * 4.0;
            if let (Some((sx, sy, _)), Some(ps)) = (cam.project(Vec3::new(px, py, pz)), cam.pixel_scale_at(Vec3::new(px, py, pz))) {
                let len = ((0.18 + hash_f(i, 25) * 0.25) * ps).clamp(8.0, 52.0);
                let op = (1.0 - (phase - 0.5).abs() * 2.0).clamp(0.0, 1.0) * 0.60 * a2;
                let col = match i % 3 {
                    0 => "#1ED760",
                    1 => "#FFC864",
                    _ => "#A056FF",
                };
                nodes.push(fframes::svgr!(
                    <line x1={sx} y1={sy} x2={sx} y2={sy + len} stroke={col} stroke-width="2.5" stroke-linecap="round" opacity={op} />
                ));
            }
        }
    }

    // Station 4: Radial impact burst at 12.85s + floating warm embers around X=78
    let a3 = (1.0 - (stage_f - 3.0).abs()).clamp(0.0, 1.0);
    if a3 > 0.02 {
        // Radial burst when "." lands at t = 12.85s
        let bt = t - 12.85;
        if bt >= 0.0 && bt < 1.6 {
            let drag = (1.0 - (-bt * 3.2).exp()) / 3.2;
            let op = (1.0 - bt / 1.6).powi(2) * a3;
            for i in 0..24 {
                let ang = (i as f32 / 24.0) * std::f32::consts::TAU + hash_f(i, 31) * 0.2;
                let v0 = 3.2 + hash_f(i, 32) * 4.2;
                let px = 78.0 + 2.4 + ang.cos() * v0 * drag;
                let py = 2.0 + ang.sin() * v0 * drag - 0.9 * bt * bt;
                let pz = 0.2 + (hash_f(i, 33) - 0.5) * 1.2;
                if let Some((sx, sy, _)) = cam.project(Vec3::new(px, py, pz)) {
                    let r = 3.5 + hash_f(i, 34) * 5.0;
                    let col = if i % 2 == 0 { "#FFC864" } else { "#FFFFFF" };
                    nodes.push(fframes::svgr!(
                        <circle cx={sx} cy={sy} r={r} fill={col} opacity={op} />
                    ));
                }
            }
        }
        // Ambient floating embers
        for i in 0..20 {
            let phase = (t * (0.18 + hash_f(i, 41) * 0.20) + hash_f(i, 42)).fract();
            let px = 71.5 + hash_f(i, 43) * 13.0 + (t * 1.1 + i as f32).sin() * 0.3;
            let py = 0.2 + phase * 4.8;
            let pz = -1.8 + hash_f(i, 44) * 3.8;
            if let Some((sx, sy, _)) = cam.project(Vec3::new(px, py, pz)) {
                let r = 2.5 + hash_f(i, 45) * 4.0;
                let op = (1.0 - (phase - 0.5).abs() * 2.0).clamp(0.0, 1.0) * 0.65 * a3;
                nodes.push(fframes::svgr!(
                    <circle cx={sx} cy={sy} r={r} fill="#FFC864" opacity={op} />
                ));
            }
        }
    }

    // Motion-blur velocity light streaks during camera swoops
    if transit_speed > 0.04 {
        for i in 0..18 {
            let y = 90.0 + hash_f(i, 51) * 900.0;
            let x = (hash_f(i, 52) * 1920.0 + t * 1400.0 * (1.0 + hash_f(i, 53))).rem_euclid(2200.0) - 240.0;
            let len = (140.0 + hash_f(i, 54) * 340.0) * transit_speed;
            let op = (0.18 + hash_f(i, 55) * 0.30) * transit_speed;
            nodes.push(fframes::svgr!(
                <line x1={x} y1={y} x2={x + len} y2={y} stroke="#FFFFFF" stroke-width="2.2" stroke-linecap="round" opacity={op} />
            ));
        }
    }

    fframes::svgr!(<g>{nodes}</g>)
}
