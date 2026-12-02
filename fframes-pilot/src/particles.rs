use fframes::Svgr;
use crate::palette::{
    BLUE, CORAL, GREEN, INK, PAPER, PINK, YELLOW, ease_in_out_sine, ease_in_quad, ease_out_quad,
};

#[derive(Clone, Copy)]
pub enum EmojiKind {
    Drop,
    Bubble,
    Sparkle,
    Fresh,
    Cup,
    Yum,
    Heart,
    Thumb,
    Calendar,
    Clock,
    Hyped,
    Laugh,
    Chat,
}

const EMOJI_SIZES: [f32; 24] = [
    44.0, 68.0, 52.0, 82.0, 38.0, 62.0, 76.0, 48.0, 58.0, 84.0, 42.0, 72.0, 46.0, 64.0, 54.0,
    78.0, 40.0, 66.0, 50.0, 80.0, 44.0, 70.0, 56.0, 74.0,
];
const EMOJI_DX: [f32; 24] = [
    -260.0, 210.0, -140.0, 290.0, -320.0, 120.0, -190.0, 250.0, -90.0, 170.0, -280.0, 310.0,
    -160.0, 140.0, -230.0, 260.0, -110.0, 200.0, -300.0, 150.0, -180.0, 270.0, -130.0, 220.0,
];
const EMOJI_TOP_Y: [f32; 24] = [
    240.0, 160.0, 310.0, 130.0, 280.0, 190.0, 350.0, 140.0, 260.0, 170.0, 320.0, 150.0, 220.0,
    180.0, 290.0, 120.0, 250.0, 200.0, 330.0, 160.0, 270.0, 140.0, 300.0, 175.0,
];
const EMOJI_DURS: [f32; 24] = [
    1.85, 2.25, 1.65, 2.40, 1.95, 2.15, 1.75, 2.30, 2.05, 2.45, 1.70, 2.20, 1.90, 2.35, 1.80,
    2.10, 1.95, 2.28, 1.68, 2.38, 2.02, 2.18, 1.88, 2.32,
];
const EMOJI_SWAYS: [f32; 24] = [
    36.0, -44.0, 28.0, -52.0, 40.0, -34.0, 48.0, -30.0, 38.0, -46.0, 32.0, -42.0, 35.0, -48.0,
    30.0, -40.0, 44.0, -36.0, 50.0, -32.0, 38.0, -44.0, 34.0, -42.0,
];
const STREAM_DELAYS: [f32; 6] = [0.12, 0.64, 1.48, 2.04, 2.86, 3.35];

fn render_emoji_glyph<'a>(kind: EmojiKind) -> Svgr<'a> {
    match kind {
        EmojiKind::Drop => fframes::svgr!(
            <g>
                <path fill={PAPER} stroke={INK} stroke-width="5" stroke-linejoin="round" d="M32 6 C32 6 12 28 12 42 A20 20 0 0 0 52 42 C52 28 32 6 32 6 Z" />
                <path fill="none" stroke={BLUE} stroke-width="5" stroke-linecap="round" d="M23 40 A9 9 0 0 0 32 49" />
            </g>
        ),
        EmojiKind::Bubble => fframes::svgr!(
            <g>
                <circle cx="32" cy="32" r="24" fill={GREEN} stroke={INK} stroke-width="5" />
                <path fill="none" stroke={PAPER} stroke-width="5" stroke-linecap="round" d="M20 24 A14 14 0 0 1 34 16" />
                <circle cx="44" cy="42" r="4" fill={PAPER} />
            </g>
        ),
        EmojiKind::Sparkle => fframes::svgr!(
            <path fill={YELLOW} stroke={INK} stroke-width="5" stroke-linejoin="round" d="M32 4 L39 25 L60 32 L39 39 L32 60 L25 39 L4 32 L25 25 Z" />
        ),
        EmojiKind::Fresh => fframes::svgr!(
            <g>
                <circle cx="32" cy="32" r="25" fill={YELLOW} stroke={INK} stroke-width="5" />
                <circle cx="23" cy="27" r="3.5" fill={INK} />
                <circle cx="41" cy="27" r="3.5" fill={INK} />
                <path fill="none" stroke={INK} stroke-width="5" stroke-linecap="round" d="M21 38 Q32 48 43 38" />
                <path fill={PAPER} stroke={INK} stroke-width="3" d="M51 12 C51 12 45 20 45 24 A6 6 0 0 0 57 24 C57 20 51 12 51 12 Z" />
            </g>
        ),
        EmojiKind::Cup => fframes::svgr!(
            <g>
                <path fill="none" stroke={PAPER} stroke-width="5" d="M46 28 H54 A6 6 0 0 1 54 40 H46" />
                <path fill={YELLOW} stroke={PAPER} stroke-width="4" stroke-linejoin="round" d="M12 22 H46 V42 A14 14 0 0 1 32 56 H26 A14 14 0 0 1 12 42 Z" />
                <path fill="none" stroke={CORAL} stroke-width="4" stroke-linecap="round" d="M22 15 Q19 10 24 6 M34 15 Q31 10 36 6" />
            </g>
        ),
        EmojiKind::Yum => fframes::svgr!(
            <g>
                <circle cx="32" cy="32" r="25" fill={YELLOW} stroke={PAPER} stroke-width="4" />
                <path fill="none" stroke={INK} stroke-width="4.5" stroke-linecap="round" d="M18 26 Q23 21 28 26 M36 26 Q41 21 46 26" />
                <path fill="none" stroke={INK} stroke-width="5" stroke-linecap="round" d="M20 37 Q32 46 44 37" />
                <path fill={PINK} stroke={INK} stroke-width="4" d="M28 41 V49 A5 5 0 0 0 38 49 V40 Z" />
            </g>
        ),
        EmojiKind::Heart => fframes::svgr!(
            <path fill={PINK} stroke={INK} stroke-width="5" stroke-linejoin="round" d="M32 54 L10 32 A13 13 0 0 1 32 18 A13 13 0 0 1 54 32 Z" />
        ),
        EmojiKind::Thumb => fframes::svgr!(
            <g>
                <rect x="8" y="28" width="13" height="26" rx="4" fill={BLUE} stroke={INK} stroke-width="4.5" />
                <path fill={YELLOW} stroke={INK} stroke-width="4.5" stroke-linejoin="round" d="M21 30 L31 10 A5 5 0 0 1 40 13 L37 26 H51 A6 6 0 0 1 57 33 L52 50 A6 6 0 0 1 46 54 H21 Z" />
            </g>
        ),
        EmojiKind::Calendar => fframes::svgr!(
            <g>
                <rect x="10" y="14" width="44" height="42" rx="7" fill={PAPER} stroke={INK} stroke-width="4.5" />
                <rect x="10" y="14" width="44" height="14" rx="5" fill={CORAL} stroke={INK} stroke-width="4.5" />
                <circle cx="22" cy="39" r="3.5" fill={INK} />
                <circle cx="32" cy="39" r="3.5" fill={INK} />
                <circle cx="42" cy="39" r="3.5" fill={INK} />
            </g>
        ),
        EmojiKind::Clock => fframes::svgr!(
            <g>
                <circle cx="32" cy="32" r="24" fill={PAPER} stroke={INK} stroke-width="5" />
                <line x1="32" y1="32" x2="32" y2="17" stroke={INK} stroke-width="5" stroke-linecap="round" />
                <line x1="32" y1="32" x2="44" y2="36" stroke={CORAL} stroke-width="4.5" stroke-linecap="round" />
            </g>
        ),
        EmojiKind::Hyped => fframes::svgr!(
            <g>
                <circle cx="32" cy="32" r="25" fill={YELLOW} stroke={INK} stroke-width="5" />
                <polygon fill={CORAL} stroke={INK} stroke-width="2" points="22,19 24,24 29,24 25,27 26,32 22,29 18,32 19,27 15,24 20,24" />
                <polygon fill={CORAL} stroke={INK} stroke-width="2" points="42,19 44,24 49,24 45,27 46,32 42,29 38,32 39,27 35,24 40,24" />
                <path fill={PAPER} stroke={INK} stroke-width="4" d="M20 38 H44 A12 12 0 0 1 20 38 Z" />
            </g>
        ),
        EmojiKind::Laugh => fframes::svgr!(
            <g>
                <circle cx="32" cy="32" r="25" fill={YELLOW} stroke={INK} stroke-width="5" />
                <path fill="none" stroke={INK} stroke-width="4.5" stroke-linecap="round" d="M17 24 L27 27 L17 30 M47 24 L37 27 L47 30" />
                <path fill={PAPER} stroke={INK} stroke-width="4" d="M19 36 H45 A13 13 0 0 1 19 36 Z" />
                <path fill={BLUE} stroke={INK} stroke-width="3" d="M12 28 C6 33 6 40 12 40 C16 40 16 33 12 28 Z M52 28 C58 33 58 40 52 40 C48 40 48 33 52 28 Z" />
            </g>
        ),
        EmojiKind::Chat => fframes::svgr!(
            <g>
                <path fill={PAPER} stroke={INK} stroke-width="5" stroke-linejoin="round" d="M10 14 H54 A4 4 0 0 1 58 18 V42 A4 4 0 0 1 54 46 H26 L14 56 V46 H10 A4 4 0 0 1 6 42 V18 A4 4 0 0 1 10 14 Z" />
                <circle cx="22" cy="30" r="3.5" fill={INK} />
                <circle cx="32" cy="30" r="3.5" fill={INK} />
                <circle cx="42" cy="30" r="3.5" fill={INK} />
            </g>
        ),
    }
}

fn render_particle_batch<'a>(
    t: f32,
    start_at: f32,
    types: &[EmojiKind],
    count: usize,
    origins: &[f32],
    is_stream: bool,
) -> Vec<Svgr<'a>> {
    let mut out = Vec::new();
    for i in 0..count {
        let delay = if is_stream {
            STREAM_DELAYS[i % STREAM_DELAYS.len()]
        } else {
            (i % 5) as f32 * 0.055 + (i / 5) as f32 * 0.04
        };
        let dur = if is_stream {
            2.6 + (i % 3) as f32 * 0.35
        } else {
            EMOJI_DURS[i % EMOJI_DURS.len()]
        };
        let t0 = start_at + delay;
        let elapsed = t - t0;
        if elapsed < 0.0 || elapsed > dur {
            continue;
        }
        let p = elapsed / dur;
        let p_pos = ease_out_quad(p);

        let origin_x = origins[i % origins.length_or_one()];
        let dx = if is_stream {
            if i % 2 == 0 { 45.0 } else { -45.0 }
        } else {
            EMOJI_DX[i % EMOJI_DX.len()]
        };
        let target_y = if is_stream {
            90.0 + (i % 3) as f32 * 70.0
        } else {
            EMOJI_TOP_Y[i % EMOJI_TOP_Y.len()]
        };

        let sway = EMOJI_SWAYS[i % EMOJI_SWAYS.len()];
        let sway_x = if p < 0.48 {
            sway * ease_in_out_sine(p / 0.48)
        } else {
            let q = (p - 0.48) / 0.52;
            sway + (-sway * 0.7 - sway) * ease_in_out_sine(q)
        };

        let x = origin_x + dx * p_pos + sway_x;
        let y = 1120.0 + (target_y - 1120.0) * p_pos;

        let (opacity, scale_outer) = if p < 0.65 {
            (1.0_f32, 0.72 + (1.05 - 0.72) * p_pos)
        } else {
            let fp = (p - 0.65) / 0.35;
            (1.0 - ease_in_quad(fp), 1.05 + (1.24 - 1.05) * fp)
        };

        if opacity <= 0.01 {
            continue;
        }

        let size = EMOJI_SIZES[i % EMOJI_SIZES.len()];
        let base_s = size / 64.0 * scale_outer;

        let inner_tf = match i % 3 {
            0 => {
                let rot = -24.0 + 62.0 * ease_in_out_sine(p);
                format!("rotate({rot:.2} 32 32)")
            }
            1 => {
                // 2D-simulated 360deg Y-spin via cos(theta)
                let cos_a = (2.0 * std::f32::consts::PI * p).cos();
                let sx = if cos_a.abs() < 0.06 { 0.06_f32.copysign(cos_a) } else { cos_a };
                format!("translate(32 32) scale({sx:.4} 1) translate(-32 -32)")
            }
            _ => {
                // 3-segment yoyo pulse 1.0 -> 1.2
                let phase = (p / 0.35).min(3.0);
                let seg = phase.floor() as i32;
                let frac = phase - seg as f32;
                let u = if seg % 2 == 0 { frac } else { 1.0 - frac };
                let s = 1.0 + 0.2 * ease_in_out_sine(u);
                format!("translate(32 32) scale({s:.4}) translate(-32 -32)")
            }
        };

        let outer_tf = format!("translate({x:.1} {y:.1}) scale({base_s:.4}) translate(-32 -32)");
        let kind = types[i % types.len()];
        let glyph = render_emoji_glyph(kind);

        out.push(fframes::svgr!(
            <g transform={outer_tf} opacity={opacity}>
                <g transform={inner_tf}>
                    {glyph}
                </g>
            </g>
        ));
    }
    out
}

trait LenExt {
    fn length_or_one(&self) -> usize;
}
impl LenExt for [f32] {
    fn length_or_one(&self) -> usize {
        self.len().max(1)
    }
}

pub fn render_stage_particles<'a>(
    t: f32,
    stream_types: &[EmojiKind],
    burst_types: &[EmojiKind],
    burst_count: usize,
    burst_at: f32,
    burst_origins: &[f32],
    stream_origins: &[f32],
) -> Svgr<'a> {
    let mut nodes = render_particle_batch(t, 0.0, stream_types, 6, stream_origins, true);
    nodes.extend(render_particle_batch(
        t,
        burst_at,
        burst_types,
        burst_count,
        burst_origins,
        false,
    ));
    fframes::svgr!(<g>{nodes}</g>)
}
