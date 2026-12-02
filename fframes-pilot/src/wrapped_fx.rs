use fframes::{FFramesContext, FontQuery, Frame, Svgr};

pub const FONT_FAMILY: &str = "Poppins";

// Saturated Wrapped Poster Palette
pub const INK: &str = "#121212";
pub const WHITE: &str = "#FFFFFF";
pub const COBALT: &str = "#1D6BFF";
pub const MARIGOLD: &str = "#FFB800";
pub const ACID_GREEN: &str = "#1ED760";
pub const MAGENTA_CORAL: &str = "#FF2E63";
pub const YELLOW: &str = "#FFE600";
pub const CORAL: &str = "#FF4D2E";
pub const VIOLET: &str = "#9B51E0";
pub const PINK: &str = "#FF5C8D";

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
        if dt >= 0.0 && dt < 0.38 {
            let p = (-dt * 12.0).exp();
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

pub fn ease_out_quad(t: f32) -> f32 {
    let u = 1.0 - clamp01(t);
    1.0 - u * u
}

pub fn ease_in_quad(t: f32) -> f32 {
    let u = clamp01(t);
    u * u
}

pub fn ease_in_out_sine(t: f32) -> f32 {
    0.5 * (1.0 - (std::f32::consts::PI * clamp01(t)).cos())
}

pub fn back_out(t: f32, s: f32) -> f32 {
    let u = clamp01(t) - 1.0;
    1.0 + u * u * ((s + 1.0) * u + s)
}

pub fn format_id(n: u32) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + 4);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(b as char);
    }
    out
}

pub fn measure_w<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    text: &'a str,
    size: usize,
    weight: u16,
) -> f32 {
    let q = FontQuery {
        family: FONT_FAMILY,
        size,
        weight,
        ..Default::default()
    };
    frame
        .text_width(ctx, q, text)
        .unwrap_or(text.len() * size * 6 / 10) as f32
}

pub fn fit_font_size<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    text: &'a str,
    start_size: usize,
    min_size: usize,
    weight: u16,
    max_w: f32,
) -> usize {
    let mut s = start_size;
    while s > min_size && measure_w(frame, ctx, text, s, weight) > max_w {
        s -= 1;
    }
    s
}

/// 3D sticker slap transform: foreshortened Y-tilt & overshoot scale settling to `rest_deg`.
pub fn sticker_slap_tf(t: f32, start: f32, dur: f32, cx: f32, cy: f32, rest_deg: f32) -> String {
    let p = window(t, start, dur);
    let b = back_out(p, 2.0);
    let s = 1.45 - 0.45 * b;
    let rot = rest_deg + (-10.0) * (1.0 - b) + (t * 2.1).sin() * 0.6;
    let sx = s * (0.85 + 0.15 * b);
    let sy = s;
    format!("translate({cx:.1} {cy:.1}) rotate({rot:.2}) scale({sx:.4} {sy:.4}) translate(-{cx:.1} -{cy:.1})")
}

/// Die-cut paper cutout sticker: thick white cutout border + hard offset shadow + sentence-case Poppins.
pub fn cutout_sticker<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    text: &'a str,
    x: f32,
    y: f32,
    font_size: usize,
    pad_x: f32,
    pad_y: f32,
    bg: &'a str,
    fg: &'a str,
) -> (f32, f32, Svgr<'a>) {
    let tw = measure_w(frame, ctx, text, font_size, 900);
    let w = (tw + pad_x * 2.0).max(2.0);
    let h = (font_size as f32 * 1.18 + pad_y * 2.0).max(2.0);
    let tx = x + pad_x;
    let ty = y + h * 0.5 + font_size as f32 * 0.34;
    let label = text.to_string();
    let svgr = fframes::svgr!(
        <g>
            <rect x={x + 11.0} y={y + 11.0} width={w} height={h} rx="18" fill={INK} />
            <rect x={x} y={y} width={w} height={h} rx="18" fill={bg} stroke={WHITE} stroke-width="10" />
            <rect x={x + 3.0} y={y + 3.0} width={(w - 6.0).max(2.0)} height={(h - 6.0).max(2.0)} rx="15" fill="none" stroke={INK} stroke-width="4" />
            <text x={tx} y={ty} font-family={FONT_FAMILY} font-size={font_size} font-weight="900" fill={fg}>
                {label}
            </text>
        </g>
    );
    (w, h, svgr)
}

/// Velocity motion-blur ghost echoes behind hero text while slamming in.
pub fn velocity_slam_text<'a>(
    text: &str,
    x: f32,
    y: f32,
    font_size: usize,
    anchor: &'a str,
    fg: &'a str,
    shadow_col: &'a str,
    echo_col: &'a str,
    vel: f32, // 0.0 when settled, >0 while moving
) -> Svgr<'a> {
    let mut nodes = Vec::with_capacity(5);
    if vel > 0.02 {
        for i in (1..=3).rev() {
            let dy = -vel * 24.0 * i as f32;
            let op = (0.28 / i as f32) * vel.min(1.0);
            let lbl = text.to_string();
            nodes.push(fframes::svgr!(
                <text x={x} y={y + dy} text-anchor={anchor} font-family={FONT_FAMILY} font-size={font_size} font-weight="900" fill={echo_col} opacity={op}>
                    {lbl}
                </text>
            ));
        }
    }
    let sh_lbl = text.to_string();
    let fg_lbl = text.to_string();
    nodes.push(fframes::svgr!(
        <text x={x + 14.0} y={y + 14.0} text-anchor={anchor} font-family={FONT_FAMILY} font-size={font_size} font-weight="900" fill={shadow_col}>
            {sh_lbl}
        </text>
    ));
    nodes.push(fframes::svgr!(
        <text x={x} y={y} text-anchor={anchor} font-family={FONT_FAMILY} font-size={font_size} font-weight="900" fill={fg}>
            {fg_lbl}
        </text>
    ));
    fframes::svgr!(<g>{nodes}</g>)
}

/// Hand-drawn organic squiggle underline drawn on with stroke-dasharray.
pub fn doodle_squiggle<'a>(x: f32, y: f32, w: f32, col: &'a str, p: f32) -> Svgr<'a> {
    if p <= 0.01 {
        return Svgr::empty();
    }
    let e = ease_out_cubic(p);
    let len = w * 1.35;
    let dash_off = len * (1.0 - e);
    let x1 = x + w * 0.25;
    let x2 = x + w * 0.50;
    let x3 = x + w * 0.75;
    let x4 = x + w;
    let d = format!(
        "M{x:.1} {y:.1} Q{a:.1} {ya:.1} {x1:.1} {y:.1} T{x2:.1} {y:.1} T{x3:.1} {y:.1} T{x4:.1} {y:.1}",
        a = x + w * 0.125,
        ya = y - 18.0
    );
    fframes::svgr!(
        <path d={d} fill="none" stroke={col} stroke-width="11" stroke-linecap="round" stroke-dasharray={format!("{len:.1}")} stroke-dashoffset={format!("{dash_off:.1}")} />
    )
}

#[derive(Clone, Copy)]
pub enum BurstIcon {
    Drop,
    Sparkle,
    Cup,
    Heart,
    Thumb,
    Clock,
    Laugh,
    Chat,
}

fn render_cutout_icon<'a>(kind: BurstIcon) -> Svgr<'a> {
    match kind {
        BurstIcon::Drop => fframes::svgr!(
            <g>
                <path fill={WHITE} stroke={WHITE} stroke-width="12" stroke-linejoin="round" d="M32 6 C32 6 12 28 12 42 A20 20 0 0 0 52 42 C52 28 32 6 32 6 Z" />
                <path fill={WHITE} stroke={INK} stroke-width="4.5" stroke-linejoin="round" d="M32 6 C32 6 12 28 12 42 A20 20 0 0 0 52 42 C52 28 32 6 32 6 Z" />
                <path fill="none" stroke={COBALT} stroke-width="5" stroke-linecap="round" d="M23 40 A9 9 0 0 0 32 49" />
            </g>
        ),
        BurstIcon::Sparkle => fframes::svgr!(
            <g>
                <path fill={YELLOW} stroke={WHITE} stroke-width="12" stroke-linejoin="round" d="M32 4 L39 25 L60 32 L39 39 L32 60 L25 39 L4 32 L25 25 Z" />
                <path fill={YELLOW} stroke={INK} stroke-width="4.5" stroke-linejoin="round" d="M32 4 L39 25 L60 32 L39 39 L32 60 L25 39 L4 32 L25 25 Z" />
            </g>
        ),
        BurstIcon::Cup => fframes::svgr!(
            <g>
                <path fill={CORAL} stroke={WHITE} stroke-width="12" stroke-linejoin="round" d="M12 22 H46 V42 A14 14 0 0 1 32 56 H26 A14 14 0 0 1 12 42 Z" />
                <path fill="none" stroke={INK} stroke-width="5" d="M46 28 H54 A6 6 0 0 1 54 40 H46" />
                <path fill={CORAL} stroke={INK} stroke-width="4.5" stroke-linejoin="round" d="M12 22 H46 V42 A14 14 0 0 1 32 56 H26 A14 14 0 0 1 12 42 Z" />
            </g>
        ),
        BurstIcon::Heart => fframes::svgr!(
            <g>
                <path fill={PINK} stroke={WHITE} stroke-width="12" stroke-linejoin="round" d="M32 54 L10 32 A13 13 0 0 1 32 18 A13 13 0 0 1 54 32 Z" />
                <path fill={PINK} stroke={INK} stroke-width="4.5" stroke-linejoin="round" d="M32 54 L10 32 A13 13 0 0 1 32 18 A13 13 0 0 1 54 32 Z" />
            </g>
        ),
        BurstIcon::Thumb => fframes::svgr!(
            <g>
                <path fill={YELLOW} stroke={WHITE} stroke-width="12" stroke-linejoin="round" d="M21 30 L31 10 A5 5 0 0 1 40 13 L37 26 H51 A6 6 0 0 1 57 33 L52 50 A6 6 0 0 1 46 54 H21 Z" />
                <rect x="8" y="28" width="13" height="26" rx="4" fill={COBALT} stroke={INK} stroke-width="4.5" />
                <path fill={YELLOW} stroke={INK} stroke-width="4.5" stroke-linejoin="round" d="M21 30 L31 10 A5 5 0 0 1 40 13 L37 26 H51 A6 6 0 0 1 57 33 L52 50 A6 6 0 0 1 46 54 H21 Z" />
            </g>
        ),
        BurstIcon::Clock => fframes::svgr!(
            <g>
                <circle cx="32" cy="32" r="24" fill={WHITE} stroke={WHITE} stroke-width="10" />
                <circle cx="32" cy="32" r="24" fill={WHITE} stroke={INK} stroke-width="4.5" />
                <line x1="32" y1="32" x2="32" y2="17" stroke={INK} stroke-width="5" stroke-linecap="round" />
                <line x1="32" y1="32" x2="44" y2="36" stroke={CORAL} stroke-width="4.5" stroke-linecap="round" />
            </g>
        ),
        BurstIcon::Laugh => fframes::svgr!(
            <g>
                <circle cx="32" cy="32" r="25" fill={YELLOW} stroke={WHITE} stroke-width="10" />
                <circle cx="32" cy="32" r="25" fill={YELLOW} stroke={INK} stroke-width="4.5" />
                <path fill="none" stroke={INK} stroke-width="4.5" stroke-linecap="round" d="M17 24 L27 27 L17 30 M47 24 L37 27 L47 30" />
                <path fill={WHITE} stroke={INK} stroke-width="4" d="M19 36 H45 A13 13 0 0 1 19 36 Z" />
            </g>
        ),
        BurstIcon::Chat => fframes::svgr!(
            <g>
                <path fill={WHITE} stroke={WHITE} stroke-width="11" stroke-linejoin="round" d="M10 14 H54 A4 4 0 0 1 58 18 V42 A4 4 0 0 1 54 46 H26 L14 56 V46 H10 A4 4 0 0 1 6 42 V18 A4 4 0 0 1 10 14 Z" />
                <path fill={WHITE} stroke={INK} stroke-width="4.5" stroke-linejoin="round" d="M10 14 H54 A4 4 0 0 1 58 18 V42 A4 4 0 0 1 54 46 H26 L14 56 V46 H10 A4 4 0 0 1 6 42 V18 A4 4 0 0 1 10 14 Z" />
                <circle cx="22" cy="30" r="3.5" fill={INK} />
                <circle cx="32" cy="30" r="3.5" fill={INK} />
                <circle cx="42" cy="30" r="3.5" fill={INK} />
            </g>
        ),
    }
}

const BURST_DX: [f32; 16] = [-280.0, 220.0, -140.0, 290.0, -320.0, 120.0, -190.0, 250.0, -90.0, 170.0, -260.0, 310.0, -160.0, 140.0, -230.0, 260.0];
const BURST_TOP_Y: [f32; 16] = [210.0, 150.0, 290.0, 130.0, 260.0, 180.0, 330.0, 140.0, 240.0, 165.0, 300.0, 145.0, 200.0, 175.0, 275.0, 125.0];
const BURST_SIZES: [f32; 16] = [56.0, 74.0, 50.0, 82.0, 44.0, 66.0, 78.0, 54.0, 62.0, 84.0, 48.0, 72.0, 52.0, 68.0, 58.0, 76.0];
const BURST_SWAYS: [f32; 16] = [36.0, -44.0, 28.0, -52.0, 40.0, -34.0, 48.0, -30.0, 38.0, -46.0, 32.0, -42.0, 35.0, -48.0, 30.0, -40.0];

/// Celebration burst triggered ONLY when a hero number lands on the beat.
pub fn render_celebration_burst<'a>(
    t: f32,
    burst_at: f32,
    icons: &[BurstIcon],
    origins: &[f32],
    count: usize,
) -> Svgr<'a> {
    let mut out = Vec::new();
    for i in 0..count {
        let delay = (i % 5) as f32 * 0.045 + (i / 5) as f32 * 0.035;
        let dur = 1.65 + (i % 4) as f32 * 0.18;
        let elapsed = t - (burst_at + delay);
        if elapsed < 0.0 || elapsed > dur {
            continue;
        }
        let p = elapsed / dur;
        let pos_p = ease_out_quad(p);
        let origin_x = origins[i % origins.len()];
        let dx = BURST_DX[i % BURST_DX.len()];
        let top_y = BURST_TOP_Y[i % BURST_TOP_Y.len()];
        let sway = BURST_SWAYS[i % BURST_SWAYS.len()];
        let sway_x = sway * ease_in_out_sine((p * 1.4).min(1.0));

        let x = origin_x + dx * pos_p + sway_x;
        let y = 1130.0 + (top_y - 1130.0) * pos_p;

        let (op, sc) = if p < 0.62 {
            (1.0_f32, 0.72 + 0.34 * pos_p)
        } else {
            let fp = (p - 0.62) / 0.38;
            (1.0 - ease_in_quad(fp), 1.06 + 0.18 * fp)
        };
        if op <= 0.01 {
            continue;
        }
        let size = BURST_SIZES[i % BURST_SIZES.len()];
        let s = size / 64.0 * sc;
        let rot = -22.0 + 54.0 * ease_in_out_sine(p);
        let tf = format!("translate({x:.1} {y:.1}) rotate({rot:.1}) scale({s:.4}) translate(-32 -32)");
        let glyph = render_cutout_icon(icons[i % icons.len()]);
        out.push(fframes::svgr!(<g transform={tf} opacity={op}>{glyph}</g>));
    }
    fframes::svgr!(<g>{out}</g>)
}
