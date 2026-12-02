use fframes::{Duration, FFramesContext, FontQuery, Frame, Scene, Svgr};
use crate::motifs::{MotifKind, render_motif};
use crate::palette::{
    BLUE, CORAL, FONT_FAMILY, GREEN, INK, PAPER, PINK, VIOLET, YELLOW, back_out,
    ease_in_out_sine, ease_out_cubic, format_id, neo_pill, stage_tag, window,
};
use crate::particles::{EmojiKind, render_stage_particles};

fn camera_push_transform(t: f32, start: f32, dur: f32) -> String {
    let p = window(t, start, dur);
    let ease = 1.0 - (1.0 - p) * (1.0 - p);
    let s = 1.0 + 0.035 * ease;
    format!("translate(960 540) scale({s:.5}) translate(-960 -540)")
}

// ============================================================================
// STAGE 1: GALON (0.0s -> 4.0s, bg BLUE #2D9CDB)
// ============================================================================
#[derive(Debug)]
pub struct GalonScene;

impl Scene for GalonScene {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(4.0)
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let cam_tf = camera_push_transform(t, 0.15, 1.4);
        let motif = render_motif(MotifKind::Galon, t);
        let particles = render_stage_particles(
            t,
            &[EmojiKind::Drop, EmojiKind::Bubble, EmojiKind::Fresh, EmojiKind::Sparkle],
            &[EmojiKind::Drop, EmojiKind::Bubble, EmojiKind::Sparkle, EmojiKind::Fresh],
            16,
            1.35,
            &[240.0, 960.0, 1620.0],
            &[85.0, 1785.0, 145.0, 1715.0, 105.0, 1755.0],
        );
        let tag = stage_tag(&mut frame, ctx, PAPER, INK, INK, INK);
        let fact_lbl = neo_pill(&mut frame, ctx, "GALON HABIS", 648.0, 290.0, 40, 30.0, 12.0, YELLOW, INK, INK, 6.0, INK, 8.0);

        // Galon water fill (linear 0.15s..1.35s, never height 0)
        let fill_p = window(t, 0.15, 1.2);
        let water_y = 556.0 - 436.0 * fill_p;
        let water_h = (436.0 * fill_p).max(1.0);
        let galon_count = (593.0 * fill_p).round() as u32;
        let galon_str = galon_count.to_string();

        // 6 rising bubbles inside galon clip
        let bubble_specs: [(f32, f32, f32, &str); 6] = [
            (95.0, 490.0, 16.0, PAPER),
            (155.0, 520.0, 22.0, YELLOW),
            (220.0, 480.0, 14.0, PAPER),
            (130.0, 430.0, 12.0, PAPER),
            (200.0, 410.0, 18.0, YELLOW),
            (245.0, 460.0, 11.0, PAPER),
        ];
        let bubbles: Vec<Svgr<'a>> = bubble_specs
            .iter()
            .enumerate()
            .map(|(idx, &(bx, by, br, fill))| {
                let bt = (t - idx as f32 * 0.12).max(0.0);
                let cycle = (bt / 1.9).fract();
                let dy = 40.0 - 360.0 * cycle;
                let cy = by + dy;
                fframes::svgr!(<circle cx={bx} cy={cy} r={br} fill={fill} stroke={INK} stroke-width="4" />)
            })
            .collect();

        // Conversion pill "= 11.267 LITER" popping in at 1.45s..1.75s
        let conv_p = window(t, 1.45, 0.30);
        let conv_node = if t >= 1.45 {
            let s = 1.45 - 0.45 * back_out(conv_p, 2.0);
            let dy = 20.0 * (1.0 - back_out(conv_p, 2.0));
            let pill = neo_pill(
                &mut frame,
                ctx,
                "= 11.267 LITER",
                648.0,
                645.0,
                56,
                36.0,
                18.0,
                PAPER,
                INK,
                INK,
                7.0,
                INK,
                10.0,
            );
            let tf = format!("translate(850 {cy:.1}) scale({s:.4}) translate(-850 -690)", cy = 690.0 + dy);
            Some(fframes::svgr!(<g transform={tf}>{pill}</g>))
        } else {
            None
        };

        // Mini galon sticker popping in at 1.68s..2.03s
        let mini_node = if t >= 1.68 {
            let mp = window(t, 1.68, 0.35);
            let b = back_out(mp, 2.2);
            let s = 1.6 - 0.6 * b;
            let rot = -18.0 + 10.0 * b;
            let cos_y = ((-36.0 + 36.0 * b) * std::f32::consts::PI / 180.0).cos();
            let sx = s * cos_y;
            let tf = format!("translate(1700 320) rotate({rot:.2}) scale({sx:.4} {s:.4}) translate(-90 -100)");
            Some(fframes::svgr!(
                <g transform={tf}>
                    <rect x="32" y="26" width="140" height="172" rx="28" fill={INK} />
                    <rect x="20" y="14" width="140" height="172" rx="28" fill={YELLOW} stroke={PAPER} stroke-width="12" />
                    <rect x="68" y="34" width="44" height="20" rx="6" fill={CORAL} stroke={INK} stroke-width="6" />
                    <path fill={BLUE} stroke={INK} stroke-width="7" stroke-linejoin="round" d="M62 54 H118 L132 82 V154 A12 12 0 0 1 120 166 H60 A12 12 0 0 1 48 154 V82 Z" />
                    <path fill="none" stroke={PAPER} stroke-width="7" stroke-linecap="round" d="M66 108 Q90 96 114 108 M66 132 Q90 120 114 132" />
                </g>
            ))
        } else {
            None
        };

        // Galon SVG scaled to 480x860 at (96, 155)
        let galon_path = "M90 110 H250 L296 196 V518 A30 30 0 0 1 266 548 H74 A30 30 0 0 1 44 518 V196 Z";
        let galon_scale_x = 480.0 / 340.0;
        let galon_scale_y = 860.0 / 580.0;
        let galon_tf = format!("translate(96 155) scale({galon_scale_x:.4} {galon_scale_y:.4})");
        let galon_shadow_tf = format!("translate(112 171) scale({galon_scale_x:.4} {galon_scale_y:.4})");

        fframes::svgr!(
            <g>
                <rect x="0" y="0" width="1920" height="1080" fill={BLUE} />
                {motif}
                {particles}
                <g transform={cam_tf}>
                    {tag}
                    // Hard shadow under galon
                    <g transform={galon_shadow_tf}>
                        <rect x="120" y="24" width="100" height="50" rx="10" fill={INK} />
                        <path fill={INK} d={galon_path} />
                    </g>
                    // Main galon
                    <g transform={galon_tf}>
                        <defs>
                            <clipPath id="s11-galon-clip">
                                <path d={galon_path} />
                            </clipPath>
                        </defs>
                        <rect x="120" y="24" width="100" height="50" rx="10" fill={CORAL} stroke={INK} stroke-width="10" />
                        <path fill={PAPER} stroke={INK} stroke-width="12" stroke-linejoin="round" d={galon_path} />
                        <g clip-path="url(#s11-galon-clip)">
                            <rect x="36" y={water_y} width="268" height={water_h} fill={GREEN} />
                            {bubbles}
                        </g>
                        <path fill="none" stroke={INK} stroke-width="12" stroke-linejoin="round" d={galon_path} />
                    </g>
                    {fact_lbl}
                    <text x="648" y="600" font-family={FONT_FAMILY} font-size="230" font-weight="900" fill={INK}>
                        {galon_str}
                    </text>
                    {conv_node.unwrap_or_default()}
                    {mini_node.unwrap_or_default()}
                </g>
            </g>
        )
    }
}

// ============================================================================
// STAGE 2: KOPI (4.0s -> 8.0s, bg INK #191414, accent YELLOW #FFC864)
// ============================================================================
#[derive(Debug)]
pub struct KopiScene;

impl Scene for KopiScene {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(4.0)
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let cam_tf = camera_push_transform(t, 0.10, 1.8);
        let motif = render_motif(MotifKind::Kopi, t);
        let particles = render_stage_particles(
            t,
            &[EmojiKind::Cup, EmojiKind::Heart, EmojiKind::Yum, EmojiKind::Sparkle],
            &[EmojiKind::Cup, EmojiKind::Yum, EmojiKind::Heart, EmojiKind::Sparkle],
            16,
            1.30,
            &[280.0, 960.0, 1640.0],
            &[90.0, 1790.0, 150.0, 1720.0, 110.0, 1760.0],
        );
        let tag = stage_tag(&mut frame, ctx, YELLOW, INK, PAPER, CORAL);
        let fact_lbl = neo_pill(&mut frame, ctx, "KOPI HABIS", 988.0, 310.0, 40, 30.0, 12.0, CORAL, INK, PAPER, 6.0, YELLOW, 8.0);

        // 5 animated steam paths above the cup grid (starts at x=186, y=280)
        let steam_xs = [70.0_f32, 190.0, 310.0, 430.0, 550.0];
        let steams: Vec<Svgr<'a>> = steam_xs
            .iter()
            .enumerate()
            .map(|(idx, &sx)| {
                let st = (t - (0.4 + idx as f32 * 0.12)).max(0.0);
                let phase = st / 0.85;
                let seg = phase.floor() as i32;
                let frac = phase - seg as f32;
                let u = if seg % 2 == 0 { ease_in_out_sine(frac) } else { 1.0 - ease_in_out_sine(frac) };
                let dy = 14.0 - 32.0 * u;
                let op = 0.95 - 0.60 * u;
                let col = if idx % 2 == 0 { YELLOW } else { PAPER };
                let d = format!("M{sx} 68 Q{} 40 {} 12", sx - 18.0, sx + 4.0);
                let tf = format!("translate(186 {y:.1})", y = 275.0 + dy);
                fframes::svgr!(
                    <g transform={tf} opacity={op}>
                        <path fill="none" stroke={col} stroke-width="9" stroke-linecap="round" d={d} />
                    </g>
                )
            })
            .collect();

        // 23 coffee cups in an 8-column grid (left box starts x=96, y=365, cup 84x84, gap 18)
        let cups: Vec<Svgr<'a>> = (0..23)
            .map(|idx| {
                let col = (idx % 8) as f32;
                let row = (idx / 8) as f32;
                let gx = 96.0 + col * 102.0;
                let gy = 370.0 + row * 102.0;
                let bt = 0.08 + idx as f32 * 0.05;
                let start_rot = if idx % 2 == 0 { -14.0 } else { 14.0 };
                let p = window(t, bt, 0.30);
                let b = back_out(p, 1.6);
                let dy = if t < bt { -640.0 } else { -640.0 * (1.0 - b) };
                let s = if t < bt { 1.32 } else { 1.32 - 0.32 * b };
                let rot = if t < bt { start_rot } else { start_rot * (1.0 - b) };
                let cup_scale = 84.0 / 64.0 * s;
                let tf = format!(
                    "translate({cx:.1} {cy:.1}) rotate({rot:.2}) scale({cup_scale:.4}) translate(-32 -32)",
                    cx = gx + 42.0,
                    cy = gy + 42.0 + dy
                );
                fframes::svgr!(
                    <g transform={tf}>
                        <path fill="none" stroke={PAPER} stroke-width="5" d="M46 26 H54 A6 6 0 0 1 54 38 H46" />
                        <path fill={YELLOW} stroke={PAPER} stroke-width="4" stroke-linejoin="round" d="M12 20 H46 V42 A14 14 0 0 1 32 56 H26 A14 14 0 0 1 12 42 Z" />
                    </g>
                )
            })
            .collect();

        // Hero "24 KG" popping in at 1.30s..1.65s
        let hero_p = window(t, 1.30, 0.35);
        let hero_s = if t < 1.30 { 1.7 } else { 1.7 - 0.7 * back_out(hero_p, 1.8) };
        let hero_tf = format!("translate(988 530) scale({hero_s:.4}) translate(-988 -530)");

        // Conversion pill "• ± 2.300 CANGKIR" popping in at 1.75s..2.03s
        let conv_node = if t >= 1.75 {
            let cp = window(t, 1.75, 0.28);
            let s = 1.35 - 0.35 * back_out(cp, 2.0);
            let pill = neo_pill(
                &mut frame,
                ctx,
                "• ± 2.300 CANGKIR",
                988.0,
                630.0,
                48,
                34.0,
                18.0,
                YELLOW,
                INK,
                PAPER,
                6.0,
                CORAL,
                10.0,
            );
            let tf = format!("translate(1240 675) scale({s:.4}) translate(-1240 -675)");
            Some(fframes::svgr!(<g transform={tf}>{pill}</g>))
        } else {
            None
        };

        fframes::svgr!(
            <g>
                <rect x="0" y="0" width="1920" height="1080" fill={INK} />
                {motif}
                {particles}
                <g transform={cam_tf}>
                    {tag}
                    {steams}
                    {cups}
                    {fact_lbl}
                    <g transform={hero_tf}>
                        <text x="988" y="580" font-family={FONT_FAMILY} font-size="196" font-weight="900" fill={YELLOW}>
                            "24 KG"
                        </text>
                    </g>
                    {conv_node.unwrap_or_default()}
                </g>
            </g>
        )
    }
}

// ============================================================================
// STAGE 3: MEETING ROOM (8.0s -> 12.0s, bg GREEN #1ED760)
// ============================================================================
#[derive(Debug)]
pub struct MeetingRoomScene;

impl Scene for MeetingRoomScene {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(4.0)
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let cam_tf = camera_push_transform(t, 0.10, 1.8);
        let motif = render_motif(MotifKind::Meeting, t);
        let particles = render_stage_particles(
            t,
            &[EmojiKind::Thumb, EmojiKind::Hyped, EmojiKind::Calendar, EmojiKind::Clock],
            &[EmojiKind::Thumb, EmojiKind::Calendar, EmojiKind::Clock, EmojiKind::Hyped],
            18,
            1.45,
            &[260.0, 960.0, 1640.0],
            &[80.0, 1795.0, 140.0, 1725.0, 100.0, 1765.0],
        );
        let tag = stage_tag(&mut frame, ctx, PAPER, INK, INK, INK);

        let rooms: [(&str, u32, &str, bool); 5] = [
            ("Collaboration", 333, YELLOW, false),
            ("Genuine", 239, CORAL, false),
            ("Vision", 193, VIOLET, false),
            ("Resilient", 76, PINK, true),
            ("Agile", 65, PAPER, false),
        ];
        let max_book = 333.0_f32;
        let max_bar_w = 560.0_f32;

        let mut room_rows = Vec::new();
        for (idx, &(name, booking, color, is_resilient)) in rooms.iter().enumerate() {
            let y = 260.0 + idx as f32 * 96.0;
            let bt = 0.12 + idx as f32 * 0.14;
            let p = ease_out_cubic(window(t, bt, 0.75));
            let target_w = (booking as f32 / max_book * max_bar_w).max(110.0);
            let bar_w = (target_w * p).max(2.0);
            let count = (booking as f32 * p).round() as u32;
            let count_str = count.to_string();

            let bar_x = 410.0_f32;
            let door_x = bar_x + bar_w + 18.0;
            let door_node = if t >= bt + 0.55 {
                let dp = window(t, bt + 0.55, 0.25);
                let db = back_out(dp, 2.0);
                let ds = 1.4 - 0.4 * db;
                let drot = -8.0 * (1.0 - db);
                let tf = format!(
                    "translate({cx:.1} {cy:.1}) rotate({drot:.2}) scale({ds:.4}) translate(-23 -32)",
                    cx = door_x + 23.0,
                    cy = y + 32.0
                );
                Some(fframes::svgr!(
                    <g transform={tf}>
                        <rect x="8" y="8" width="38" height="56" rx="4" fill={INK} />
                        <rect x="4" y="4" width="38" height="56" rx="4" fill={YELLOW} stroke={INK} stroke-width="5" />
                        <rect x="11" y="11" width="24" height="20" fill={PAPER} stroke={INK} stroke-width="3" />
                        <circle cx="33" cy="39" r="3.5" fill={INK} />
                    </g>
                ))
            } else {
                None
            };

            let num_x = door_x + 62.0;
            let sticker_node = if is_resilient && t >= 1.35 {
                let sp = window(t, 1.35, 0.28);
                let sb = back_out(sp, 2.2);
                let ss = 1.5 - 0.5 * sb;
                let srot = -10.0 + 7.5 * sb;
                let sx = num_x + 80.0;
                let pill = neo_pill(
                    &mut frame,
                    ctx,
                    "MARATON: RESILIENT 5J 53M / RAPAT",
                    sx,
                    y + 6.0,
                    22,
                    16.0,
                    8.0,
                    YELLOW,
                    INK,
                    INK,
                    5.0,
                    INK,
                    7.0,
                );
                let tf = format!(
                    "translate({cx:.1} {cy:.1}) rotate({srot:.2}) scale({ss:.4}) translate(-{cx:.1} -{cy:.1})",
                    cx = sx + 220.0,
                    cy = y + 30.0
                );
                Some(fframes::svgr!(<g transform={tf}>{pill}</g>))
            } else {
                None
            };

            let lbl_y = y + 46.0;
            let num_y = y + 46.0;
            let sx = bar_x + 10.0;
            let sy = y + 10.0;

            room_rows.push(fframes::svgr!(
                <g>
                    <text x="96" y={lbl_y} font-family={FONT_FAMILY} font-size="38" font-weight="900" fill={INK}>
                        {name}
                    </text>
                    <rect x={sx} y={sy} width={bar_w} height="64" fill={INK} />
                    <rect x={bar_x} y={y} width={bar_w} height="64" fill={color} stroke={INK} stroke-width="6" />
                    {door_node.unwrap_or_default()}
                    <text x={num_x} y={num_y} font-family={FONT_FAMILY} font-size="40" font-weight="900" fill={INK}>
                        {count_str}
                    </text>
                    {sticker_node.unwrap_or_default()}
                </g>
            ));
        }

        // Right Clock Panel (centered around x=1619)
        let jam_p = ease_out_cubic(window(t, 0.20, 1.4));
        let jam_val = (2003.0 * jam_p).round() as u32;
        let jam_str = format_id(jam_val);

        let clock_p = 1.0 - (1.0 - window(t, 0.20, 1.4)).powi(2);
        let min_rot = if t < 1.65 {
            1440.0 * clock_p
        } else {
            1440.0 + 180.0 * window(t, 1.65, 2.3)
        };
        let hour_rot = 210.0 * clock_p;
        let min_tf = format!("rotate({min_rot:.2} 120 120)");
        let hour_tf = format!("rotate({hour_rot:.2} 120 120)");

        // Bottom conversion banner popping in at 1.95s..2.23s
        let conv_text = "2.003 JAM = 83 HARI RAPAT TANPA HENTI = 250 HARI KERJA";
        let conv_node = if t >= 1.95 {
            let cp = window(t, 1.95, 0.28);
            let cb = back_out(cp, 2.0);
            let cs = 1.15 - 0.15 * cb;
            let dy = 16.0 * (1.0 - cb);
            let mut fit_size = 32usize;
            while fit_size > 24 {
                let q = FontQuery { family: FONT_FAMILY, size: fit_size, weight: 900, ..Default::default() };
                let w = frame.text_width(ctx, q, conv_text).unwrap_or(1600);
                if w <= 1656 {
                    break;
                }
                fit_size -= 1;
            }
            let pill = neo_pill(&mut frame, ctx, conv_text, 96.0, 845.0, fit_size, 32.0, 14.0, YELLOW, INK, INK, 6.0, INK, 10.0);
            let tf = format!("translate(960 {cy:.1}) scale({cs:.4}) translate(-960 -885)", cy = 885.0 + dy);
            Some(fframes::svgr!(<g transform={tf}>{pill}</g>))
        } else {
            None
        };

        fframes::svgr!(
            <g>
                <rect x="0" y="0" width="1920" height="1080" fill={GREEN} />
                {motif}
                {particles}
                <g transform={cam_tf}>
                    {tag}
                    {room_rows}
                    // Clock panel
                    <g transform="translate(1499 240)">
                        <circle cx="130" cy="130" r="106" fill={INK} />
                        <circle cx="120" cy="120" r="106" fill={PAPER} stroke={INK} stroke-width="12" />
                        <circle cx="120" cy="120" r="88" fill="none" stroke={INK} stroke-width="4" stroke-dasharray="10 14" />
                        <g transform={hour_tf}>
                            <line x1="120" y1="120" x2="120" y2="66" stroke={INK} stroke-width="12" stroke-linecap="round" />
                        </g>
                        <g transform={min_tf}>
                            <line x1="120" y1="120" x2="120" y2="42" stroke={CORAL} stroke-width="9" stroke-linecap="round" />
                        </g>
                        <circle cx="120" cy="120" r="12" fill={YELLOW} stroke={INK} stroke-width="5" />
                    </g>
                    <text x="1619" y="608" text-anchor="middle" font-family={FONT_FAMILY} font-size="112" font-weight="900" fill={INK}>
                        {jam_str}
                    </text>
                    <text x="1622" y="667" text-anchor="middle" font-family={FONT_FAMILY} font-size="34" font-weight="900" fill={INK}>
                        "906 BOOKING"
                    </text>
                    <text x="1619" y="664" text-anchor="middle" font-family={FONT_FAMILY} font-size="34" font-weight="900" fill={PAPER}>
                        "906 BOOKING"
                    </text>
                    {conv_node.unwrap_or_default()}
                </g>
            </g>
        )
    }
}

// ============================================================================
// STAGE 4: FRASA "noted, pak." (12.0s -> 16.0s, bg CORAL #FF6437)
// ============================================================================
#[derive(Debug)]
pub struct FrasaScene;

impl Scene for FrasaScene {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(4.0)
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let motif = render_motif(MotifKind::Frasa, t);
        let particles = render_stage_particles(
            t,
            &[EmojiKind::Laugh, EmojiKind::Chat, EmojiKind::Thumb, EmojiKind::Sparkle],
            &[EmojiKind::Laugh, EmojiKind::Thumb, EmojiKind::Chat, EmojiKind::Sparkle],
            24,
            0.72,
            &[220.0, 960.0, 1700.0],
            &[95.0, 1780.0, 155.0, 1710.0, 115.0, 1750.0],
        );
        let tag = stage_tag(&mut frame, ctx, PAPER, INK, INK, INK);

        // Measure "noted, pak." character positions at font-size 210 so chat icon + text center cleanly
        let chars: [&str; 11] = ["n", "o", "t", "e", "d", ",", " ", "p", "a", "k", "."];
        let font_size = 210usize;
        let query = FontQuery {
            family: FONT_FAMILY,
            size: font_size,
            weight: 900,
            ..Default::default()
        };
        let mut advances = [0.0_f32; 11];
        let mut total_text_w = 0.0_f32;
        for (i, &ch) in chars.iter().enumerate() {
            let w = if ch == " " {
                font_size as f32 * 0.28
            } else {
                frame.text_width(ctx, query, ch).unwrap_or(110) as f32 * 0.94
            };
            advances[i] = w;
            total_text_w += w;
        }

        let icon_w = 220.0_f32;
        let gap = 48.0_f32;
        let group_w = icon_w + gap + total_text_w;
        let start_x = 960.0 - group_w * 0.5;
        let baseline_y = 610.0_f32;

        // Chat icon pops in at 0.22s..0.58s
        let chat_node = if t >= 0.22 {
            let cp = window(t, 0.22, 0.36);
            let cb = back_out(cp, 2.2);
            let cs = 1.6 - 0.6 * cb;
            let rot = 16.0 - 8.0 * cb;
            let cos_y = ((-38.0 + 38.0 * cb) * std::f32::consts::PI / 180.0).cos();
            let sx = cs * cos_y;
            let cx = start_x + 110.0;
            let cy = baseline_y - 68.0;
            let tf = format!("translate({cx:.1} {cy:.1}) rotate({rot:.2}) scale({sx:.4} {cs:.4}) translate(-110 -110)");
            let bubble_d = "M26 42 H194 A16 16 0 0 1 210 58 V148 A16 16 0 0 1 194 164 H88 L44 198 V164 H26 A16 16 0 0 1 10 148 V58 A16 16 0 0 1 26 42 Z";
            Some(fframes::svgr!(
                <g transform={tf}>
                    <g transform="translate(12 12)">
                        <path fill={INK} d={bubble_d} />
                    </g>
                    <path fill={YELLOW} stroke={PAPER} stroke-width="14" stroke-linejoin="round" d={bubble_d} />
                    <path fill="none" stroke={INK} stroke-width="8" stroke-linejoin="round" d={bubble_d} />
                    <circle cx="72" cy="103" r="11" fill={INK} />
                    <circle cx="110" cy="103" r="11" fill={INK} />
                    <circle cx="148" cy="103" r="11" fill={INK} />
                </g>
            ))
        } else {
            None
        };

        // Character-by-character slam
        let mut char_nodes = Vec::new();
        let mut cursor_x = start_x + icon_w + gap;
        let mut period_x = cursor_x;
        for (idx, &ch) in chars.iter().enumerate() {
            let adv = advances[idx];
            let ct = 0.08 + idx as f32 * 0.06;
            if idx == chars.len() - 1 {
                period_x = cursor_x + adv * 0.5;
            }
            if t >= ct && ch != " " {
                let cp = window(t, ct, 0.28);
                let cb = back_out(cp, 1.8);
                let s = 2.4 - 1.4 * cb;
                let dy = -80.0 * (1.0 - cb);
                let rot0 = if idx % 2 == 0 { -10.0 } else { 10.0 };
                let rot = rot0 * (1.0 - cb);
                let pivot_x = cursor_x + adv * 0.5;
                let pivot_y = baseline_y - 60.0;
                let tf = format!(
                    "translate({pivot_x:.1} {py:.1}) rotate({rot:.2}) scale({s:.4}) translate(-{pivot_x:.1} -{pivot_y:.1})",
                    py = pivot_y + dy
                );
                char_nodes.push(fframes::svgr!(
                    <g transform={tf}>
                        <text x={cursor_x} y={baseline_y} font-family={FONT_FAMILY} font-size={font_size} font-weight="900" fill={INK}>
                            {ch}
                        </text>
                    </g>
                ));
            }
            cursor_x += adv;
        }

        // Expanding white echo ring around final "." at 0.74s..1.38s
        let echo_node = if t >= 0.74 && t <= 1.38 {
            let ep = window(t, 0.74, 0.64);
            let ease = 1.0 - (1.0 - ep) * (1.0 - ep);
            let r = 18.0 + 210.0 * ease;
            let op = (1.0 - ease).max(0.0);
            Some(fframes::svgr!(
                <circle cx={period_x} cy={baseline_y - 22.0} r={r} fill="none" stroke={PAPER} stroke-width="12" opacity={op} />
            ))
        } else {
            None
        };

        fframes::svgr!(
            <g>
                <rect x="0" y="0" width="1920" height="1080" fill={CORAL} />
                {motif}
                {particles}
                {tag}
                {chat_node.unwrap_or_default()}
                {char_nodes}
                {echo_node.unwrap_or_default()}
            </g>
        )
    }
}
