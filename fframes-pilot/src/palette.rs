use fframes::{FontQuery, Frame, Svgr, FFramesContext};

// Strictly the 8 color tokens from index.html
pub const INK: &str = "#191414";
pub const PAPER: &str = "#FFFFFF";
pub const CORAL: &str = "#FF6437";
pub const VIOLET: &str = "#A056FF";
pub const YELLOW: &str = "#FFC864";
pub const BLUE: &str = "#2D9CDB";
pub const PINK: &str = "#EB5C8E";
pub const GREEN: &str = "#1ED760";

pub const FONT_FAMILY: &str = "Poppins";

pub fn clamp01(t: f32) -> f32 {
    t.clamp(0.0, 1.0)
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
    let u = clamp01(t);
    0.5 * (1.0 - (std::f32::consts::PI * u).cos())
}

/// GSAP-like back.out(s) overshoot easing (s = 1.6..2.2).
pub fn back_out(t: f32, s: f32) -> f32 {
    let u = clamp01(t) - 1.0;
    1.0 + u * u * ((s + 1.0) * u + s)
}

/// Progress in [0.0, 1.0] for [start, start + dur].
pub fn window(t: f32, start: f32, dur: f32) -> f32 {
    if dur <= 0.0 {
        return if t >= start { 1.0 } else { 0.0 };
    }
    clamp01((t - start) / dur)
}

/// Format integer with Indonesian thousands separator `.` (e.g. 2003 -> "2.003").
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

/// Neo-brutalist pill/badge with solid offset hard shadow (no feDropShadow).
pub fn neo_pill<'a>(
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
    border_col: &'a str,
    border_w: f32,
    shadow_col: &'a str,
    shadow_off: f32,
) -> Svgr<'a> {
    let query = FontQuery {
        family: FONT_FAMILY,
        size: font_size,
        weight: 900,
        ..Default::default()
    };
    let text_w = frame.text_width(ctx, query, text).unwrap_or(text.len() * font_size * 6 / 10) as f32;
    let w = (text_w + pad_x * 2.0).max(2.0);
    let h = (font_size as f32 * 1.15 + pad_y * 2.0).max(2.0);
    let text_y = y + h * 0.5 + font_size as f32 * 0.35;
    let sx = x + shadow_off;
    let sy = y + shadow_off;
    let tx = x + pad_x;

    fframes::svgr!(
        <g>
            <rect x={sx} y={sy} width={w} height={h} fill={shadow_col} />
            <rect x={x} y={y} width={w} height={h} fill={bg} stroke={border_col} stroke-width={border_w} />
            <text x={tx} y={text_y} font-family={FONT_FAMILY} font-size={font_size} font-weight="900" fill={fg}>
                {text}
            </text>
        </g>
    )
}

/// Top-left "THINGS YOU DIDN'T KNOW" tag matching .s11-tag.
pub fn stage_tag<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    bg: &'a str,
    fg: &'a str,
    border_col: &'a str,
    shadow_col: &'a str,
) -> Svgr<'a> {
    neo_pill(
        frame,
        ctx,
        "THINGS YOU DIDN'T KNOW",
        96.0,
        64.0,
        32,
        26.0,
        10.0,
        bg,
        fg,
        border_col,
        5.0,
        shadow_col,
        7.0,
    )
}
