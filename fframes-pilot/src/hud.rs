use fframes::{FFramesContext, FontQuery, Frame, Svgr};

pub const FONT_FAMILY: &str = "Poppins";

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

/// Frosted dark-glass card with luminous hairline rim & corner ticks (no neo-brutalist black borders).
pub fn glass_card<'a>(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rx: f32,
    rim_col: &'a str,
    opacity: f32,
) -> Svgr<'a> {
    let cw = w.max(2.0);
    let ch = h.max(2.0);
    let tick = 14.0_f32.min(cw * 0.25).min(ch * 0.25);
    let x2 = x + cw;
    let y2 = y + ch;
    fframes::svgr!(
        <g opacity={opacity}>
            <rect x={x} y={y + 6.0} width={cw} height={ch} rx={rx} fill="#040812" fill-opacity="0.45" />
            <rect x={x} y={y} width={cw} height={ch} rx={rx} fill="#0A101E" fill-opacity="0.62" stroke={rim_col} stroke-width="1.6" stroke-opacity="0.68" />
            <path d={format!("M{x} {yt} V{y} H{xt}", yt = y + tick, xt = x + tick)} fill="none" stroke={rim_col} stroke-width="3" stroke-linecap="round" />
            <path d={format!("M{x2} {yb} V{y2} H{xb}", yb = y2 - tick, xb = x2 - tick)} fill="none" stroke={rim_col} stroke-width="3" stroke-linecap="round" />
        </g>
    )
}

/// Multi-layer 3D depth-extruded SVG typography reacting to camera parallax offset `(dx, dy)`.
pub fn extruded_text_3d<'a>(
    text: &str,
    x: f32,
    y: f32,
    font_size: usize,
    anchor: &'a str,
    front_col: &'a str,
    mid_col: &'a str,
    deep_col: &'a str,
    dx: f32,
    dy: f32,
    layers: usize,
    opacity: f32,
) -> Svgr<'a> {
    if opacity <= 0.01 {
        return Svgr::empty();
    }
    let dx = dx.clamp(-9.0, 9.0);
    let dy = dy.clamp(-9.0, 9.0);
    let mut out = Vec::with_capacity(layers + 2);
    for i in (1..=layers).rev() {
        let lx = x + dx * i as f32;
        let ly = y + dy * i as f32;
        let col = if i > layers / 2 { deep_col } else { mid_col };
        let op = opacity * (0.42 + 0.50 * (1.0 - i as f32 / (layers as f32 + 1.0)));
        let label = text.to_string();
        out.push(fframes::svgr!(
            <text x={lx} y={ly} text-anchor={anchor} font-family={FONT_FAMILY} font-size={font_size} font-weight="900" fill={col} fill-opacity={op}>
                {label}
            </text>
        ));
    }
    let front_label = text.to_string();
    out.push(fframes::svgr!(
        <text x={x} y={y} text-anchor={anchor} font-family={FONT_FAMILY} font-size={font_size} font-weight="900" fill={front_col} stroke="#FFFFFF" stroke-width="2" stroke-opacity={0.30 * opacity} opacity={opacity}>
            {front_label}
        </text>
    ));
    fframes::svgr!(<g>{out}</g>)
}

/// Measure text width safely via fframes FontQuery.
pub fn measure_w<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, text: &'a str, size: usize, weight: u16) -> f32 {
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

/// Fit text size down until it fits within `max_w`.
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
