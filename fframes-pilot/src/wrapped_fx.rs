use fframes::{FFramesContext, FontQuery, Frame, Svgr};
use std::fmt::Write;

pub const FONT_FAMILY: &str = "Poppins";

// Saturated Spotify Wrapped Palette (zero consecutive scenes share a dominant color)
pub const INK: &str = "#121212";
pub const VELVET: &str = "#141414";
pub const WHITE: &str = "#FFFFFF";
pub const COBALT: &str = "#1D6BFF";
pub const CORAL: &str = "#FF4D2E";
pub const ACID_GREEN: &str = "#1ED760";
pub const VIOLET: &str = "#8B3DFF";
pub const MARIGOLD: &str = "#FFB800";
pub const CYAN: &str = "#00B8D9";
pub const MAGENTA: &str = "#FF2E63";
pub const TANGERINE: &str = "#FF6B2B";
pub const YELLOW: &str = "#FFE600";
pub const PINK: &str = "#FF5C8D";
pub const ACI_ORANGE: &str = "#E65C00";
pub const ACI_BROWN: &str = "#7A3000";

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

pub fn ease_out_quint(t: f32) -> f32 {
    let u = 1.0 - clamp01(t);
    1.0 - u * u * u * u * u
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

/// Dramatic count-up: rapid rise to ~85%, then dramatic slow-down on final digits + punchy landing pop.
/// Returns (value, velocity 0..1, scale_pop 1.0..1.18).
pub fn dramatic_count_val(t: f32, start: f32, dur: f32, target: u32) -> (u32, f32, f32) {
    if t < start {
        return (0, 0.0, 1.0);
    }
    let p = window(t, start, dur);
    if p < 1.0 {
        let e = ease_out_quint(p);
        let val = (target as f32 * e).round() as u32;
        let vel = (1.0 - p).powi(2);
        (val, vel, 1.0)
    } else {
        let land_p = window(t, start + dur, 0.28);
        let pop = 1.0 + 0.14 * (1.0 - land_p) * (land_p * std::f32::consts::PI).sin();
        (target, 0.0, pop)
    }
}

/// Hexagon polygon points string centered at (cx, cy) with radius `r`.
pub fn hex_points_str(cx: f32, cy: f32, r: f32, pointy_top: bool) -> String {
    let mut s = String::with_capacity(96);
    let offset = if pointy_top { -90.0_f32 } else { 0.0_f32 };
    for i in 0..6 {
        let ang = (offset + i as f32 * 60.0).to_radians();
        let x = cx + r * ang.cos();
        let y = cy + r * ang.sin();
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{x:.1},{y:.1}");
    }
    s
}

/// Company logo-aci.png fused into a signature Hexagon Emblem lockup with animated hex rings.
pub fn aci_hex_emblem<'a>(
    ctx: &FFramesContext<'a, '_>,
    cx: f32,
    cy: f32,
    r: f32,
    t: f32,
    orbit_rings: bool,
) -> Svgr<'a> {
    let outer_pts = hex_points_str(cx, cy, r, true);
    let shadow_pts = hex_points_str(cx + 14.0, cy + 14.0, r, true);
    let inner_r = r * 0.88;
    let inner_pts = hex_points_str(cx, cy, inner_r, true);

    let ring1_pts = hex_points_str(cx, cy, r * 1.15, true);
    let ring2_pts = hex_points_str(cx, cy, r * 1.28, false);
    let rot1 = (t * 8.0) % 360.0;
    let rot2 = (-t * 5.0) % 360.0;

    let clip_id = format!("aci-hex-clip-{:.0}-{:.0}", cx, cy);
    let img_node = if let Some(img) = ctx.get_image("logo-aci.png") {
        let iw = inner_r * 2.1;
        let ih = inner_r * 1.45;
        let ix = cx - iw * 0.5;
        let iy = cy - ih * 0.5;
        fframes::svgr!(
            <image href={img.href()} x={ix} y={iy} width={iw} height={ih} preserveAspectRatio="xMidYMid slice" clip-path={format!("url(#{clip_id})")} />
        )
    } else {
        Svgr::empty()
    };

    let rings = if orbit_rings {
        Some(fframes::svgr!(
            <g>
                <g transform={format!("translate({cx:.1} {cy:.1}) rotate({rot1:.2}) translate(-{cx:.1} -{cy:.1})")}>
                    <polygon points={ring1_pts} fill="none" stroke={YELLOW} stroke-width="4.5" stroke-dasharray="18 14" stroke-opacity="0.85" />
                </g>
                <g transform={format!("translate({cx:.1} {cy:.1}) rotate({rot2:.2}) translate(-{cx:.1} -{cy:.1})")}>
                    <polygon points={ring2_pts} fill="none" stroke={WHITE} stroke-width="3" stroke-dasharray="10 18" stroke-opacity="0.55" />
                </g>
            </g>
        ))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            <defs>
                <clipPath id={clip_id}>
                    <polygon points={inner_pts.clone()} />
                </clipPath>
            </defs>
            {rings.unwrap_or_default()}
            <polygon points={shadow_pts} fill={INK} />
            <polygon points={outer_pts} fill={WHITE} stroke={INK} stroke-width="6" stroke-linejoin="round" />
            <polygon points={inner_pts.clone()} fill={WHITE} />
            {img_node}
            <polygon points={inner_pts} fill="none" stroke={ACI_ORANGE} stroke-width="6" stroke-linejoin="round" />
        </g>
    )
}

/// Real company photo clipped inside a die-cut Hexagon Frame with white cutout border & hard shadow.
pub fn hex_photo_frame<'a>(
    ctx: &FFramesContext<'a, '_>,
    img_name: &str,
    clip_id: &str,
    cx: f32,
    cy: f32,
    r: f32,
    border_col: &'a str,
    scale_pop: f32,
) -> Svgr<'a> {
    let outer_pts = hex_points_str(cx, cy, r, true);
    let shadow_pts = hex_points_str(cx + 12.0, cy + 12.0, r, true);
    let inner_r = r * 0.90;
    let inner_pts = hex_points_str(cx, cy, inner_r, true);

    let img_node = if let Some(img) = ctx.get_image(img_name) {
        let size = inner_r * 2.15;
        let ix = cx - size * 0.5;
        let iy = cy - size * 0.5;
        fframes::svgr!(
            <image href={img.href()} x={ix} y={iy} width={size} height={size} preserveAspectRatio="xMidYMid slice" clip-path={format!("url(#{clip_id})")} />
        )
    } else {
        fframes::svgr!(<polygon points={inner_pts.clone()} fill={ACI_BROWN} />)
    };

    let tf = format!("translate({cx:.1} {cy:.1}) scale({scale_pop:.4}) translate(-{cx:.1} -{cy:.1})");
    fframes::svgr!(
        <g transform={tf}>
            <defs>
                <clipPath id={clip_id.to_string()}>
                    <polygon points={inner_pts.clone()} />
                </clipPath>
            </defs>
            <polygon points={shadow_pts} fill={INK} />
            <polygon points={outer_pts} fill={border_col} stroke={INK} stroke-width="5" stroke-linejoin="round" />
            {img_node}
            <polygon points={inner_pts} fill="none" stroke={INK} stroke-width="4.5" stroke-linejoin="round" />
        </g>
    )
}

pub fn sticker_slap_tf(t: f32, start: f32, dur: f32, cx: f32, cy: f32, rest_deg: f32) -> String {
    let p = window(t, start, dur);
    let b = back_out(p, 1.9);
    let s = 1.42 - 0.42 * b;
    let rot = rest_deg + (-9.0) * (1.0 - b) + (t * 1.9).sin() * 0.45;
    let sx = s * (0.86 + 0.14 * b);
    format!("translate({cx:.1} {cy:.1}) rotate({rot:.2}) scale({sx:.4} {s:.4}) translate(-{cx:.1} -{cy:.1})")
}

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
            <rect x={x + 10.0} y={y + 10.0} width={w} height={h} rx="18" fill={INK} />
            <rect x={x} y={y} width={w} height={h} rx="18" fill={bg} stroke={WHITE} stroke-width="9" />
            <rect x={x + 3.0} y={y + 3.0} width={(w - 6.0).max(2.0)} height={(h - 6.0).max(2.0)} rx="15" fill="none" stroke={INK} stroke-width="4" />
            <text x={tx} y={ty} font-family={FONT_FAMILY} font-size={font_size} font-weight="900" fill={fg}>
                {label}
            </text>
        </g>
    );
    (w, h, svgr)
}

pub fn velocity_slam_text<'a>(
    text: &str,
    x: f32,
    y: f32,
    font_size: usize,
    anchor: &'a str,
    fg: &'a str,
    shadow_col: &'a str,
    echo_col: &'a str,
    vel: f32,
) -> Svgr<'a> {
    let mut nodes = Vec::with_capacity(5);
    if vel > 0.02 {
        for i in (1..=3).rev() {
            let dy = -vel * 22.0 * i as f32;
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
        <text x={x + 13.0} y={y + 13.0} text-anchor={anchor} font-family={FONT_FAMILY} font-size={font_size} font-weight="900" fill={shadow_col}>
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
        ya = y - 16.0
    );
    fframes::svgr!(
        <path d={d} fill="none" stroke={col} stroke-width="10" stroke-linecap="round" stroke-dasharray={format!("{len:.1}")} stroke-dashoffset={format!("{dash_off:.1}")} />
    )
}

pub fn header_strip<'a>(step_label: &'a str, fg: &'a str, hex_col: &'a str) -> Svgr<'a> {
    let mini_hex = hex_points_str(112.0, 76.0, 16.0, true);
    fframes::svgr!(
        <g>
            <polygon points={mini_hex} fill={hex_col} stroke={fg} stroke-width="3" />
            <text x="142" y="86" font-family={FONT_FAMILY} font-size="26" font-weight="900" fill={fg} opacity="0.92">
                "ACI Wrapped 2026"
            </text>
            <text x="1824" y="86" text-anchor="end" font-family={FONT_FAMILY} font-size="26" font-weight="700" fill={fg} opacity="0.88">
                {step_label}
            </text>
        </g>
    )
}

/// Pure geometric hexagon & diamond confetti for Closing celebration (NO emoticons).
pub fn hex_confetti_burst<'a>(t: f32, start: f32) -> Svgr<'a> {
    let dt = t - start;
    if dt < 0.0 || dt > 4.5 {
        return Svgr::empty();
    }
    let colors = [YELLOW, CORAL, ACID_GREEN, COBALT, WHITE, PINK];
    let mut nodes = Vec::new();
    for i in 0..26 {
        let ang = (i as f32 / 26.0) * std::f32::consts::TAU + (i % 3) as f32 * 0.14;
        let speed = 260.0 + (i % 5) as f32 * 130.0;
        let drag = (1.0 - (-dt * 1.8).exp()) / 1.8;
        let x = 960.0 + ang.cos() * speed * drag;
        let y = 420.0 + ang.sin() * speed * drag + 140.0 * dt * dt;
        let op = (1.0 - dt / 4.2).clamp(0.0, 1.0);
        if op <= 0.02 || y > 1120.0 {
            continue;
        }
        let r = 10.0 + (i % 4) as f32 * 5.0;
        let pts = hex_points_str(x, y, r, i % 2 == 0);
        let col = colors[i % colors.len()];
        nodes.push(fframes::svgr!(
            <polygon points={pts} fill={col} stroke={INK} stroke-width="2.5" opacity={op} />
        ));
    }
    fframes::svgr!(<g>{nodes}</g>)
}
