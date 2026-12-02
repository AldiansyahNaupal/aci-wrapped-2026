use fframes::{FFramesContext, Frame, Svgr};
use crate::wrapped_fx::{
    ACID_GREEN, COBALT, CORAL, FONT_FAMILY, INK, MAGENTA_CORAL, MARIGOLD, PINK, VIOLET, WHITE,
    YELLOW, back_out, cutout_sticker, doodle_squiggle, ease_out_cubic, fit_font_size, format_id,
    measure_w, sticker_slap_tf, velocity_slam_text, window,
};

fn header_strip<'a>(step_label: &'a str, fg: &'a str) -> Svgr<'a> {
    fframes::svgr!(
        <g>
            <text x="96" y="88" font-family={FONT_FAMILY} font-size="28" font-weight="900" fill={fg} opacity="0.92">
                "ACI Wrapped 2026"
            </text>
            <text x="1824" y="88" text-anchor="end" font-family={FONT_FAMILY} font-size="28" font-weight="700" fill={fg} opacity="0.88">
                {step_label}
            </text>
        </g>
    )
}

fn push_in_tf(t: f32, start: f32, dur: f32, max_scale: f32) -> String {
    let p = ease_out_cubic(window(t, start, dur));
    let s = 1.0 + max_scale * p;
    format!("translate(960 540) scale({s:.5}) translate(-960 -540)")
}

// ============================================================================
// POSTER 1: GALON (0.000s -> 4.017s, COBALT #1D6BFF)
// ============================================================================
pub fn render_poster_galon<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    t: f32,
) -> Svgr<'a> {
    let cam_tf = push_in_tf(t, 0.0, 1.510, 0.035);
    let header = header_strip("Things you didn't know · 1/4", WHITE);

    // Count-up 0 -> 593 landing right on beat 1.510s
    let cp = window(t, 0.08, 1.430);
    let count_val = (593.0 * ease_out_cubic(cp)).round() as u32;
    let count_str = count_val.to_string();
    let vel = if cp < 1.0 { (1.0 - cp) * 0.9 } else { 0.0 };
    let hero_num = velocity_slam_text(&count_str, 96.0, 620.0, 440, "start", WHITE, INK, YELLOW, vel);

    let squiggle = doodle_squiggle(100.0, 668.0, 740.0, YELLOW, window(t, 1.510, 0.35));

    // Tilted paper-cutout conversion sticker slapping at beat 1.510s
    let conv_node = if t >= 1.510 {
        let (sw, sh, st) = cutout_sticker(
            frame,
            ctx,
            "galon air  =  11.267 liter",
            96.0,
            728.0,
            48,
            34.0,
            18.0,
            YELLOW,
            INK,
        );
        let tf = sticker_slap_tf(t, 1.510, 0.30, 96.0 + sw * 0.5, 728.0 + sh * 0.5, -2.2);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    // Secondary die-cut tilted Galon Sticker on the right (slaps at 0.25s, clearly smaller than 593)
    let galon_path = "M90 110 H250 L296 196 V518 A30 30 0 0 1 266 548 H74 A30 30 0 0 1 44 518 V196 Z";
    let liq_p = window(t, 0.15, 1.360);
    let water_y = 556.0 - 436.0 * liq_p;
    let water_h = (436.0 * liq_p).max(2.0);
    let galon_card_tf = sticker_slap_tf(t, 0.10, 0.32, 1460.0, 560.0, 5.5);

    // Mini sticker "19 liter / galon" slapping at downbeat 2.020s
    let mini_node = if t >= 2.020 {
        let (mw, mh, mst) = cutout_sticker(frame, ctx, "19 liter / galon", 1210.0, 210.0, 30, 22.0, 12.0, CORAL, WHITE);
        let mtf = sticker_slap_tf(t, 2.020, 0.26, 1210.0 + mw * 0.5, 210.0 + mh * 0.5, -8.5);
        Some(fframes::svgr!(<g transform={mtf}>{mst}</g>))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <g transform={cam_tf}>
                <text x="96" y="218" font-family={FONT_FAMILY} font-size="52" font-weight="700" fill={WHITE}>
                    "Tahun ini kamu menghabiskan"
                </text>
                {hero_num}
                {squiggle}
                {conv_node.unwrap_or_default()}
                // Die-cut Galon Sticker
                <g transform={galon_card_tf}>
                    <g transform="translate(1250 220) scale(1.22)">
                        <defs>
                            <clipPath id="v3-galon-clip">
                                <path d={galon_path} />
                            </clipPath>
                        </defs>
                        // White die-cut backing + hard ink shadow
                        <g transform="translate(14 14)">
                            <rect x="108" y="12" width="124" height="72" rx="16" fill={INK} />
                            <path fill={INK} stroke={INK} stroke-width="28" stroke-linejoin="round" d={galon_path} />
                        </g>
                        <rect x="108" y="12" width="124" height="72" rx="16" fill={WHITE} />
                        <path fill={WHITE} stroke={WHITE} stroke-width="28" stroke-linejoin="round" d={galon_path} />
                        // Inner galon
                        <rect x="120" y="24" width="100" height="50" rx="10" fill={CORAL} stroke={INK} stroke-width="10" />
                        <path fill={WHITE} stroke={INK} stroke-width="11" stroke-linejoin="round" d={galon_path} />
                        <g clip-path="url(#v3-galon-clip)">
                            <rect x="36" y={water_y} width="268" height={water_h} fill={ACID_GREEN} />
                            <circle cx="110" cy="430" r="16" fill={WHITE} stroke={INK} stroke-width="4" />
                            <circle cx="185" cy="360" r="22" fill={YELLOW} stroke={INK} stroke-width="4" />
                            <circle cx="220" cy="470" r="14" fill={WHITE} stroke={INK} stroke-width="4" />
                        </g>
                        <path fill="none" stroke={INK} stroke-width="11" stroke-linejoin="round" d={galon_path} />
                    </g>
                </g>
                {mini_node.unwrap_or_default()}
            </g>
        </g>
    )
}

// ============================================================================
// POSTER 2: KOPI (4.017s -> 8.011s, MARIGOLD #FFB800)
// ============================================================================
pub fn render_poster_kopi<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    t: f32,
) -> Svgr<'a> {
    let cam_tf = push_in_tf(t, 4.017, 1.500, 0.035);
    let header = header_strip("Things you didn't know · 2/4", INK);

    // Hero "24 kg" slams on beat 5.016s
    let slam_p = window(t, 4.55, 0.466);
    let sb = back_out(slam_p, 1.7);
    let s = if t < 4.55 { 1.55 } else { 1.55 - 0.55 * sb };
    let vel = if t >= 4.55 && slam_p < 1.0 { 1.0 - slam_p } else { 0.0 };
    let hero_tf = format!("translate(420 510) scale({s:.4}) translate(-420 -510)");
    let hero_num = velocity_slam_text("24 kg", 96.0, 585.0, 330, "start", INK, WHITE, CORAL, vel);

    let squiggle = doodle_squiggle(100.0, 635.0, 740.0, CORAL, window(t, 5.016, 0.35));

    // Tilted coral sticker slapping at beat 5.503s
    let conv_node = if t >= 5.503 {
        let (sw, sh, st) = cutout_sticker(
            frame,
            ctx,
            "biji kopi  •  ± 2.300 cangkir",
            96.0,
            695.0,
            44,
            32.0,
            18.0,
            CORAL,
            WHITE,
        );
        let tf = sticker_slap_tf(t, 5.503, 0.28, 96.0 + sw * 0.5, 695.0 + sh * 0.5, 2.0);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    // Secondary die-cut 23-Cups Sticker Sheet on the right (tilted -4.5 deg)
    let mut cups = Vec::with_capacity(23);
    for idx in 0..23 {
        let col = (idx % 6) as f32;
        let row = (idx / 6) as f32;
        let gx = 1140.0 + col * 100.0;
        let gy = 335.0 + row * 112.0;
        let bt = 4.10 + idx as f32 * 0.042;
        if t >= bt {
            let p = window(t, bt, 0.24);
            let b = back_out(p, 1.7);
            let cs = 1.15 * (1.35 - 0.35 * b);
            let rot = if idx % 2 == 0 { -12.0 } else { 12.0 } * (1.0 - b);
            let tf = format!("translate({gx:.1} {gy:.1}) rotate({rot:.1}) scale({cs:.4}) translate(-32 -32)");
            cups.push(fframes::svgr!(
                <g transform={tf}>
                    <path fill="none" stroke={WHITE} stroke-width="5" d="M46 26 H54 A6 6 0 0 1 54 38 H46" />
                    <path fill={MARIGOLD} stroke={WHITE} stroke-width="4" stroke-linejoin="round" d="M12 20 H46 V42 A14 14 0 0 1 32 56 H26 A14 14 0 0 1 12 42 Z" />
                </g>
            ));
        }
    }
    let sheet_tf = sticker_slap_tf(t, 4.05, 0.32, 1390.0, 520.0, -4.5);

    fframes::svgr!(
        <g>
            {header}
            <g transform={cam_tf}>
                <text x="96" y="218" font-family={FONT_FAMILY} font-size="50" font-weight="700" fill={INK}>
                    "Biar tetap melek, kamu menyeduh"
                </text>
                <g transform={hero_tf}>{hero_num}</g>
                {squiggle}
                {conv_node.unwrap_or_default()}
                // Die-cut 23-Cups Sticker Sheet
                <g transform={sheet_tf}>
                    <rect x="1064" y="234" width="670" height="580" rx="28" fill={INK} />
                    <rect x="1050" y="220" width="670" height="580" rx="28" fill={INK} stroke={WHITE} stroke-width="11" />
                    <text x="1095" y="275" font-family={FONT_FAMILY} font-size="26" font-weight="900" fill={YELLOW}>
                        "23 cangkir  (1 ikon = 100 cangkir)"
                    </text>
                    {cups}
                </g>
            </g>
        </g>
    )
}

// ============================================================================
// POSTER 3: MEETING ROOM (8.011s -> 12.028s, ACID GREEN #1ED760)
// ============================================================================
pub fn render_poster_meeting<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    t: f32,
) -> Svgr<'a> {
    let cam_tf = push_in_tf(t, 8.011, 1.486, 0.030);
    let header = header_strip("Things you didn't know · 3/4", INK);

    // Giant hero "2.003" counting 0 -> 2.003 landing on beat 9.497s
    let jp = window(t, 8.08, 1.417);
    let jam_val = (2003.0 * ease_out_cubic(jp)).round() as u32;
    let jam_str = format_id(jam_val);
    let vel = if jp < 1.0 { (1.0 - jp) * 0.7 } else { 0.0 };
    let hero_num = velocity_slam_text(&jam_str, 96.0, 445.0, 290, "start", INK, WHITE, YELLOW, vel);

    // Inline "jam" + tilted "906 booking" sticker
    let book_node = if t >= 9.497 {
        let (bw, bh, bst) = cutout_sticker(frame, ctx, "906 booking", 1070.0, 315.0, 40, 28.0, 14.0, YELLOW, INK);
        let btf = sticker_slap_tf(t, 9.497, 0.26, 1070.0 + bw * 0.5, 315.0 + bh * 0.5, -4.5);
        Some(fframes::svgr!(<g transform={btf}>{bst}</g>))
    } else {
        None
    };

    // Top-right die-cut spinning Clock Sticker
    let cp = ease_out_cubic(window(t, 8.15, 1.35));
    let min_rot = 1440.0 * cp + if t > 9.50 { (t - 9.50) * 60.0 } else { 0.0 };
    let hour_rot = 210.0 * cp;
    let clock_tf = sticker_slap_tf(t, 8.10, 0.32, 1690.0, 310.0, 7.0);

    // Compact 5-room Wrapped rank bars (clearly subordinate to 2.003!)
    let rooms: [(&str, u32, &str, bool); 5] = [
        ("Collaboration", 333, YELLOW, false),
        ("Genuine", 239, CORAL, false),
        ("Vision", 193, VIOLET, false),
        ("Resilient", 76, PINK, true),
        ("Agile", 65, WHITE, false),
    ];
    let mut rows = Vec::with_capacity(5);
    for (idx, &(name, booking, col, is_resilient)) in rooms.iter().enumerate() {
        let y = 515.0 + idx as f32 * 64.0;
        let bt = 8.18 + idx as f32 * 0.12;
        let p = ease_out_cubic(window(t, bt, 0.65));
        let bar_w = (540.0 * (booking as f32 / 333.0) * p).max(4.0);
        let cnt = (booking as f32 * p).round() as u32;
        let cnt_str = cnt.to_string();
        let num_x = 385.0 + bar_w + 18.0;

        let maraton_sticker = if is_resilient && t >= 9.497 {
            let sx = num_x + 76.0;
            let (mw, mh, mst) = cutout_sticker(frame, ctx, "Maraton! 5 jam 53 menit", sx, y - 8.0, 24, 18.0, 8.0, YELLOW, INK);
            let mtf = sticker_slap_tf(t, 9.497, 0.25, sx + mw * 0.5, y - 8.0 + mh * 0.5, -2.5);
            Some(fframes::svgr!(<g transform={mtf}>{mst}</g>))
        } else {
            None
        };

        rows.push(fframes::svgr!(
            <g>
                <text x="96" y={y + 34.0} font-family={FONT_FAMILY} font-size="32" font-weight="900" fill={INK}>
                    {name}
                </text>
                <rect x="391" y={y + 6.0} width={bar_w} height="44" rx="8" fill={INK} />
                <rect x="385" y={y} width={bar_w} height="44" rx="8" fill={col} stroke={INK} stroke-width="4.5" />
                <text x={num_x} y={y + 34.0} font-family={FONT_FAMILY} font-size="32" font-weight="900" fill={INK}>
                    {cnt_str}
                </text>
                {maraton_sticker.unwrap_or_default()}
            </g>
        ));
    }

    // Bottom tilted cutout sticker slapping on downbeat 10.008s
    let conv_text = "83 hari rapat tanpa henti  =  250 hari kerja";
    let conv_node = if t >= 10.008 {
        let fit_sz = fit_font_size(frame, ctx, conv_text, 40, 26, 900, 1600.0);
        let (cw, ch, cst) = cutout_sticker(frame, ctx, conv_text, 96.0, 882.0, fit_sz, 32.0, 14.0, INK, YELLOW);
        let ctf = sticker_slap_tf(t, 10.008, 0.28, 96.0 + cw * 0.5, 882.0 + ch * 0.5, -1.2);
        Some(fframes::svgr!(<g transform={ctf}>{cst}</g>))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <g transform={cam_tf}>
                <text x="96" y="182" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={INK}>
                    "Totalnya, kamu duduk di ruang rapat"
                </text>
                {hero_num}
                <text x="905" y="445" font-family={FONT_FAMILY} font-size="82" font-weight="900" fill={INK}>
                    "jam"
                </text>
                {book_node.unwrap_or_default()}
                // Die-cut Clock Sticker
                <g transform={clock_tf}>
                    <circle cx="1698" cy="318" r="118" fill={INK} />
                    <circle cx="1690" cy="310" r="118" fill={WHITE} stroke={WHITE} stroke-width="14" />
                    <circle cx="1690" cy="310" r="112" fill={WHITE} stroke={INK} stroke-width="10" />
                    <circle cx="1690" cy="310" r="90" fill="none" stroke={INK} stroke-width="4" stroke-dasharray="10 12" />
                    <g transform={format!("translate(1690 310) rotate({hour_rot:.1})")}>
                        <line x1="0" y1="0" x2="0" y2="-52" stroke={INK} stroke-width="11" stroke-linecap="round" />
                    </g>
                    <g transform={format!("translate(1690 310) rotate({min_rot:.1})")}>
                        <line x1="0" y1="0" x2="0" y2="-80" stroke={CORAL} stroke-width="8" stroke-linecap="round" />
                    </g>
                    <circle cx="1690" cy="310" r="11" fill={YELLOW} stroke={INK} stroke-width="4" />
                </g>
                {rows}
                {conv_node.unwrap_or_default()}
            </g>
        </g>
    )
}

// ============================================================================
// POSTER 4: PUNCHLINE ARCHETYPE "noted, pak." (12.028s -> 15.000s, MAGENTA_CORAL #FF2E63)
// ============================================================================
pub fn render_poster_frasa<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    t: f32,
) -> Svgr<'a> {
    let header = header_strip("Things you didn't know · 4/4", WHITE);

    // Speech bubble die-cut sticker (-9 deg) slapping at 12.12s
    let bubble_d = "M26 42 H194 A16 16 0 0 1 210 58 V148 A16 16 0 0 1 194 164 H88 L44 198 V164 H26 A16 16 0 0 1 10 148 V58 A16 16 0 0 1 26 42 Z";
    let bubble_tf = sticker_slap_tf(t, 12.08, 0.30, 230.0, 250.0, -9.0);
    let bubble_sticker = fframes::svgr!(
        <g transform={bubble_tf}>
            <g transform="translate(140 160) scale(0.84)">
                <g transform="translate(12 12)"><path fill={INK} d={bubble_d} /></g>
                <path fill={YELLOW} stroke={WHITE} stroke-width="18" stroke-linejoin="round" d={bubble_d} />
                <path fill={YELLOW} stroke={INK} stroke-width="8" stroke-linejoin="round" d={bubble_d} />
                <circle cx="72" cy="103" r="11" fill={INK} />
                <circle cx="110" cy="103" r="11" fill={INK} />
                <circle cx="148" cy="103" r="11" fill={INK} />
            </g>
        </g>
    );

    // Giant "noted, pak." letter-by-letter slam 12.05s..12.68s, then FREEZE >= 2.2s!
    let chars: [&str; 11] = ["n", "o", "t", "e", "d", ",", " ", "p", "a", "k", "."];
    let font_size = 250usize;
    let mut advs = [0.0_f32; 11];
    let mut total_w = 0.0_f32;
    for (i, &ch) in chars.iter().enumerate() {
        let w = if ch == " " {
            font_size as f32 * 0.28
        } else {
            measure_w(frame, ctx, ch, font_size, 900) * 0.94
        };
        advs[i] = w;
        total_w += w;
    }

    let mut cursor_x = 960.0 - total_w * 0.5;
    let base_y = 635.0_f32;
    let mut char_nodes = Vec::new();
    let mut period_x = cursor_x;
    for (idx, &ch) in chars.iter().enumerate() {
        let w = advs[idx];
        let ct = 12.05 + idx as f32 * 0.055;
        if idx == chars.len() - 1 {
            period_x = cursor_x + w * 0.5;
        }
        if t >= ct && ch != " " {
            let cp = window(t, ct, 0.24);
            let cb = back_out(cp, 1.8);
            let s = 2.0 - 1.0 * cb;
            let dy = -65.0 * (1.0 - cb);
            let rot = if idx % 2 == 0 { -8.0 } else { 8.0 } * (1.0 - cb);
            let vel = if cp < 1.0 { 1.0 - cp } else { 0.0 };
            let px = cursor_x + w * 0.5;
            let py = base_y - 75.0;
            let tf = format!(
                "translate({px:.1} {py2:.1}) rotate({rot:.2}) scale({s:.4}) translate(-{px:.1} -{py:.1})",
                py2 = py + dy
            );
            let g = velocity_slam_text(ch, cursor_x, base_y, font_size, "start", WHITE, INK, YELLOW, vel);
            char_nodes.push(fframes::svgr!(<g transform={tf}>{g}</g>));
        }
        cursor_x += w;
    }

    let squiggle = doodle_squiggle(960.0 - total_w * 0.45, 690.0, total_w * 0.9, YELLOW, window(t, 12.68, 0.32));

    // Comic burst rays on "." at 12.68s
    let rays = if t >= 12.68 && t <= 13.40 {
        let rp = ease_out_cubic(window(t, 12.68, 0.55));
        let op = 1.0 - rp;
        let mut rlist = Vec::new();
        for i in 0..8 {
            let ang = (i as f32 / 8.0) * std::f32::consts::TAU;
            let r0 = 30.0 + 90.0 * rp;
            let r1 = 60.0 + 140.0 * rp;
            rlist.push(fframes::svgr!(
                <line x1={period_x + ang.cos() * r0} y1={base_y - 24.0 + ang.sin() * r0} x2={period_x + ang.cos() * r1} y2={base_y - 24.0 + ang.sin() * r1} stroke={YELLOW} stroke-width="8" stroke-linecap="round" opacity={op} />
            ));
        }
        Some(fframes::svgr!(<g>{rlist}</g>))
    } else {
        None
    };

    // Archetype sticker slapping at 12.70s
    let arch_node = if t >= 12.70 {
        let (aw, ah, ast) = cutout_sticker(frame, ctx, "Frasa paling sering terucap · 2026", 540.0, 765.0, 38, 30.0, 14.0, INK, YELLOW);
        let atf = sticker_slap_tf(t, 12.70, 0.28, 540.0 + aw * 0.5, 765.0 + ah * 0.5, 2.5);
        Some(fframes::svgr!(<g transform={atf}>{ast}</g>))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <text x="960" y="255" text-anchor="middle" font-family={FONT_FAMILY} font-size="46" font-weight="700" fill={YELLOW}>
                "Kalimat yang paling sering kamu ucapkan..."
            </text>
            {bubble_sticker}
            {char_nodes}
            {squiggle}
            {rays.unwrap_or_default()}
            {arch_node.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// POSTER 5: WRAPPED SHARE-CARD REKAP (15.000s -> 16.000s, DEEP INK #121212)
// ============================================================================
pub fn render_poster_rekap<'a>(t: f32) -> Svgr<'a> {
    let tf = sticker_slap_tf(t, 15.000, 0.24, 960.0, 540.0, -1.5);
    let rows: [(&str, &str, &str); 4] = [
        ("593 galon", "= 11.267 liter", COBALT),
        ("24 kg kopi", "± 2.300 cangkir", MARIGOLD),
        ("906 booking", "2.003 jam rapat", MAGENTA_CORAL),
        ("\"noted, pak.\"", "frasa paling sering terucap", INK),
    ];
    let mut row_nodes = Vec::with_capacity(4);
    for (idx, &(left, right, badge_col)) in rows.iter().enumerate() {
        let ry = 315.0 + idx as f32 * 138.0;
        row_nodes.push(fframes::svgr!(
            <g>
                <rect x="576" y={ry + 6.0} width="780" height="108" rx="18" fill={INK} />
                <rect x="570" y={ry} width="780" height="108" rx="18" fill={WHITE} stroke={INK} stroke-width="5" />
                <circle cx="614" cy={ry + 54.0} r="14" fill={badge_col} stroke={INK} stroke-width="3.5" />
                <text x="646" y={ry + 68.0} font-family={FONT_FAMILY} font-size="38" font-weight="900" fill={INK}>
                    {left}
                </text>
                <text x="1320" y={ry + 66.0} text-anchor="end" font-family={FONT_FAMILY} font-size="28" font-weight="700" fill={INK} opacity="0.80">
                    {right}
                </text>
            </g>
        ));
    }

    fframes::svgr!(
        <g transform={tf}>
            <rect x="524" y="114" width="888" height="872" rx="34" fill={INK} />
            <rect x="510" y="100" width="888" height="872" rx="34" fill={ACID_GREEN} stroke={WHITE} stroke-width="12" />
            <text x="570" y="182" font-family={FONT_FAMILY} font-size="30" font-weight="900" fill={INK}>
                "ACI WRAPPED 2026"
            </text>
            <text x="570" y="246" font-family={FONT_FAMILY} font-size="52" font-weight="900" fill={INK}>
                "Things you didn't know"
            </text>
            {row_nodes}
            <text x="570" y="920" font-family={FONT_FAMILY} font-size="28" font-weight="900" fill={INK}>
                "ACI · 2026"
            </text>
            <circle cx="1220" cy="910" r="14" fill={COBALT} stroke={INK} stroke-width="3" />
            <circle cx="1260" cy="910" r="14" fill={MARIGOLD} stroke={INK} stroke-width="3" />
            <circle cx="1300" cy="910" r="14" fill={ACID_GREEN} stroke={INK} stroke-width="3" />
            <circle cx="1340" cy="910" r="14" fill={MAGENTA_CORAL} stroke={INK} stroke-width="3" />
        </g>
    )
}
