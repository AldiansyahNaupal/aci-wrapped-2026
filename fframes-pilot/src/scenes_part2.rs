use fframes::{FFramesContext, Frame, Svgr};
use crate::wrapped_fx::{
    ACID_GREEN, COBALT, CORAL, CYAN, FONT_FAMILY, INK, MAGENTA, MARIGOLD, PINK, VIOLET, WHITE,
    YELLOW, aci_hex_emblem, back_out, cutout_sticker, doodle_squiggle, dramatic_count_val,
    ease_out_cubic, fit_font_size, format_id, header_strip, hex_confetti_burst, hex_photo_frame,
    hex_points_str, sticker_slap_tf, velocity_slam_text, window,
};

// ============================================================================
// SCENE 7: SISTEM BARU (61.068s -> 73.073s, CYAN #00B8D9)
// ============================================================================
pub fn render_s7_sistem<'a>(lt: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let header = header_strip("Sistem baru · 07", INK, WHITE);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    let (_, vel, pop) = dramatic_count_val(lt, 0.75, 0.70, 5);
    let hero_tf = format!("translate(180 340) scale({pop:.4}) translate(-180 -340)");
    let hero = velocity_slam_text("5", 96.0, 415.0, 230, "start", INK, WHITE, YELLOW, vel);

    let systems: [(&str, &str, &str); 5] = [
        ("GLPI", "tiket & aset rapi dalam 1 tempat", "sistem-1.jpg"),
        ("Paperless-ngx", "arsip legal digital", "sistem-2.jpg"),
        ("PenMark", "tanda tangan digital", "sistem-3.jpg"),
        ("Kaspersky", "endpoint terpusat", "sistem-4.jpg"),
        ("Jaringan baru", "Wi-Fi area baru nyala", "sistem-5.jpg"),
    ];

    let mut cards = Vec::with_capacity(5);
    for (idx, &(nama, dampak, img)) in systems.iter().enumerate() {
        let st = 1.85 + idx as f32 * 0.65;
        if lt >= st {
            let p = back_out(window(lt, st, 0.35), 1.6);
            let y = 465.0 + idx as f32 * 112.0;
            let tf = format!("translate(96 {y:.1}) scale({p:.4} 1) translate(-96 -{y:.1})");
            let cid = format!("hex-s7-{idx}");
            cards.push(fframes::svgr!(
                <g transform={tf}>
                    <rect x="104" y={y + 8.0} width="1720" height="92" rx="18" fill={INK} />
                    <rect x="96" y={y} width="1720" height="92" rx="18" fill={WHITE} stroke={INK} stroke-width="5" />
                    {hex_photo_frame(ctx, img, &cid, 160.0, y + 46.0, 42.0, YELLOW, 1.0)}
                    <text x="230" y={y + 58.0} font-family={FONT_FAMILY} font-size="38" font-weight="900" fill={INK}>
                        {nama}
                    </text>
                    <text x="640" y={y + 56.0} font-family={FONT_FAMILY} font-size="30" font-weight="700" fill={COBALT}>
                        {dampak}
                    </text>
                </g>
            ));
        }
    }

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="182" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={INK} opacity={setup_op}>
                "Tahun ini kita melompat lebih cepat dengan"
            </text>
            <g transform={hero_tf}>{hero}</g>
            <text x="260" y="390" font-family={FONT_FAMILY} font-size="76" font-weight="900" fill={WHITE}>
                "sistem baru hidup"
            </text>
            {cards}
        </g>
    )
}

// ============================================================================
// SCENE 8: MENU FAVORIT (73.073s -> 81.061s, MAGENTA #FF2E63)
// ============================================================================
pub fn render_s8_menu<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    lt: f32,
) -> Svgr<'a> {
    let header = header_strip("Menu favorit · 08", WHITE, YELLOW);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    // Top 3 podiums rising sequentially: #3 -> #2 -> #1
    let pods: [(&str, &str, u32, f32, f32, f32, &str); 3] = [
        ("#3", "Soto Betawi", 19, 130.0, 210.0, 0.90, CYAN),
        ("#2", "Ayam Bakar", 27, 450.0, 290.0, 1.65, MARIGOLD),
        ("#1", "Nasi Rendang", 38, 770.0, 410.0, 2.45, YELLOW),
    ];

    let mut pod_nodes = Vec::with_capacity(3);
    for &(rank, nama, pct, x, max_h, start_t, col) in &pods {
        let p = ease_out_cubic(window(lt, start_t, 0.75));
        let h = (max_h * p).max(8.0);
        let y = 920.0 - h;
        let pct_str = format!("{}%", (pct as f32 * p).round() as u32);
        pod_nodes.push(fframes::svgr!(
            <g>
                <rect x={x + 12.0} y={y + 12.0} width="275" height={h} rx="18" fill={INK} />
                <rect x={x} y={y} width="275" height={h} rx="18" fill={col} stroke={WHITE} stroke-width="8" />
                <text x={x + 137.5} y={y - 68.0} text-anchor="middle" font-family={FONT_FAMILY} font-size="32" font-weight="900" fill={WHITE}>
                    {nama}
                </text>
                <text x={x + 137.5} y={y - 22.0} text-anchor="middle" font-family={FONT_FAMILY} font-size="44" font-weight="900" fill={YELLOW}>
                    {pct_str}
                </text>
                <text x={x + 137.5} y={y + 88.0} text-anchor="middle" font-family={FONT_FAMILY} font-size="72" font-weight="900" fill={INK}>
                    {rank}
                </text>
            </g>
        ));
    }

    let photo_p = back_out(window(lt, 2.75, 0.45), 1.6);
    let photo_node = if lt >= 2.75 {
        Some(hex_photo_frame(ctx, "menu-1.jpg", "hex-s8-menu", 1475.0, 565.0, 270.0, WHITE, photo_p))
    } else {
        None
    };

    let resp_node = if lt >= 3.20 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "86 responden polling", 1290.0, 865.0, 34, 24.0, 12.0, ACID_GREEN, INK);
        let tf = sticker_slap_tf(lt, 3.20, 0.28, 1290.0 + sw * 0.5, 865.0 + sh * 0.5, -2.5);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="195" font-family={FONT_FAMILY} font-size="48" font-weight="700" fill={WHITE} opacity={setup_op}>
                "Juara makan siang pilihan kita"
            </text>
            {pod_nodes}
            {photo_node.unwrap_or_default()}
            {resp_node.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// SCENE 9: JUMAT BUGAR (81.061s -> 91.069s, ACID_GREEN #1ED760)
// ============================================================================
pub fn render_s9_jumat<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    lt: f32,
) -> Svgr<'a> {
    let header = header_strip("Jumat Bugar · 09", INK, WHITE);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    // Dramatic count-up 0 -> 34 lighting up 34 Hexagon cells!
    let (cnt, vel, pop) = dramatic_count_val(lt, 0.90, 2.15, 34);
    let cnt_str = cnt.to_string();
    let hero_tf = format!("translate(260 400) scale({pop:.4}) translate(-260 -400)");
    let hero = velocity_slam_text(&cnt_str, 96.0, 455.0, 270, "start", INK, WHITE, YELLOW, vel);

    let mut hex_cells = Vec::with_capacity(34);
    for i in 0..34 {
        let col = (i % 9) as f32;
        let row = (i / 9) as f32;
        let hx = 140.0 + col * 84.0 + if (i / 9) % 2 == 1 { 42.0 } else { 0.0 };
        let hy = 620.0 + row * 74.0;
        let lit = i < cnt as usize;
        let fill = if lit { YELLOW } else { WHITE };
        let op = if lit { 1.0 } else { 0.25 };
        let pts = hex_points_str(hx, hy, 36.0, true);
        hex_cells.push(fframes::svgr!(
            <polygon points={pts} fill={fill} stroke={INK} stroke-width="4" opacity={op} />
        ));
    }

    let sub_node = if lt >= 3.10 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "kali kita bugar bareng · hari Jumat", 96.0, 915.0, 34, 26.0, 12.0, WHITE, INK);
        let tf = sticker_slap_tf(lt, 3.10, 0.28, 96.0 + sw * 0.5, 915.0 + sh * 0.5, -1.5);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    // 3 real Jumat Bugar photos in Hexagon Frames on the right
    let fotos = [
        ("jumat-bugar-1.jpg", 1250.0_f32, 390.0_f32, 3.20_f32),
        ("jumat-bugar-2.jpg", 1600.0, 390.0, 3.45),
        ("jumat-bugar-3.jpg", 1425.0, 695.0, 3.70),
    ];
    let mut hex_fotos = Vec::with_capacity(3);
    for (idx, &(fname, cx, cy, ft)) in fotos.iter().enumerate() {
        if lt >= ft {
            let p = back_out(window(lt, ft, 0.38), 1.6);
            let cid = format!("hex-s9-{idx}");
            hex_fotos.push(hex_photo_frame(ctx, fname, &cid, cx, cy, 175.0, WHITE, p));
        }
    }

    let top3_node = if lt >= 4.00 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "Top 3: [DUMMY — Peserta 1, 2, 3]", 1060.0, 905.0, 28, 22.0, 10.0, YELLOW, INK);
        let tf = sticker_slap_tf(lt, 4.00, 0.28, 1060.0 + sw * 0.5, 905.0 + sh * 0.5, 1.8);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="185" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={INK} opacity={setup_op}>
                "Hari paling ditunggu: Jumat"
            </text>
            <g transform={hero_tf}>{hero}</g>
            {hex_cells}
            {sub_node.unwrap_or_default()}
            {hex_fotos}
            {top3_node.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// SCENE 10: ACARA INTERNAL (91.069s -> 101.053s, TANGERINE #FF6B2B)
// ============================================================================
pub fn render_s10_acara<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    lt: f32,
) -> Svgr<'a> {
    let header = header_strip("Acara internal · 10", WHITE, YELLOW);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    let (_, vel, pop) = dramatic_count_val(lt, 0.80, 0.75, 3);
    let hero_tf = format!("translate(180 390) scale({pop:.4}) translate(-180 -390)");
    let hero = velocity_slam_text("3", 96.0, 470.0, 290, "start", WHITE, INK, YELLOW, vel);

    let events = [
        ("CNY (Chinese New Year)", YELLOW, INK, -2.5_f32),
        ("Halal bi Halal", WHITE, INK, 2.0),
        ("ACI Family Festival", ACID_GREEN, INK, -1.8),
    ];
    let mut ev_nodes = Vec::with_capacity(3);
    for (idx, &(ev, bg, fg, deg)) in events.iter().enumerate() {
        let et = 1.90 + idx as f32 * 0.48;
        if lt >= et {
            let y = 550.0 + idx as f32 * 128.0;
            let (sw, sh, st) = cutout_sticker(frame, ctx, ev, 96.0, y, 40, 30.0, 14.0, bg, fg);
            let tf = sticker_slap_tf(lt, et, 0.28, 96.0 + sw * 0.5, y + sh * 0.5, deg);
            ev_nodes.push(fframes::svgr!(<g transform={tf}>{st}</g>));
        }
    }

    let photo_p = back_out(window(lt, 2.25, 0.45), 1.6);
    let photo_node = if lt >= 2.25 {
        Some(hex_photo_frame(ctx, "event-terbesar-1.jpg", "hex-s10-ev", 1415.0, 560.0, 320.0, WHITE, photo_p))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="192" font-family={FONT_FAMILY} font-size="46" font-weight="700" fill={WHITE} opacity={setup_op}>
                "Tiga momen besar, satu keluarga besar"
            </text>
            <g transform={hero_tf}>{hero}</g>
            <text x="295" y="445" font-family={FONT_FAMILY} font-size="74" font-weight="900" fill={YELLOW}>
                "acara besar"
            </text>
            {ev_nodes}
            {photo_node.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// SCENE 11: THINGS YOU DIDN'T KNOW (101.053s -> 117.075s, 4x4s, ZERO EMOTICON SPAM)
// ============================================================================
pub fn render_s11_tydk<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    lt: f32,
) -> Svgr<'a> {
    if lt < 4.017 {
        // 11.1 Galon (COBALT)
        let header = header_strip("Things you didn't know · 1/4", WHITE, YELLOW);
        let setup_op = ease_out_cubic(window(lt, 0.05, 0.40));
        let (cnt, vel, pop) = dramatic_count_val(lt, 0.40, 1.15, 593);
        let cnt_str = cnt.to_string();
        let hero_tf = format!("translate(380 540) scale({pop:.4}) translate(-380 -540)");
        let hero = velocity_slam_text(&cnt_str, 96.0, 620.0, 420, "start", WHITE, INK, YELLOW, vel);
        let squiggle = doodle_squiggle(100.0, 668.0, 720.0, YELLOW, window(lt, 1.55, 0.35));

        let conv = if lt >= 1.55 {
            let (sw, sh, st) = cutout_sticker(frame, ctx, "galon air  =  11.267 liter", 96.0, 725.0, 46, 32.0, 16.0, YELLOW, INK);
            let tf = sticker_slap_tf(lt, 1.55, 0.28, 96.0 + sw * 0.5, 725.0 + sh * 0.5, -2.0);
            Some(fframes::svgr!(<g transform={tf}>{st}</g>))
        } else {
            None
        };

        let galon_path = "M90 110 H250 L296 196 V518 A30 30 0 0 1 266 548 H74 A30 30 0 0 1 44 518 V196 Z";
        let liq_p = ease_out_cubic(window(lt, 0.40, 1.15));
        let water_y = 556.0 - 436.0 * liq_p;
        let water_h = (436.0 * liq_p).max(2.0);
        let galon_tf = sticker_slap_tf(lt, 0.20, 0.32, 1460.0, 560.0, 5.0);

        fframes::svgr!(
            <g>
                {header}
                <text x="96" y="210" font-family={FONT_FAMILY} font-size="50" font-weight="700" fill={WHITE} opacity={setup_op}>
                    "Tahun ini kamu menghabiskan"
                </text>
                <g transform={hero_tf}>{hero}</g>
                {squiggle}
                {conv.unwrap_or_default()}
                <g transform={galon_tf}>
                    <g transform="translate(1250 220) scale(1.22)">
                        <defs><clipPath id="s11-galon-clip"><path d={galon_path} /></clipPath></defs>
                        <g transform="translate(14 14)">
                            <rect x="108" y="12" width="124" height="72" rx="16" fill={INK} />
                            <path fill={INK} stroke={INK} stroke-width="28" stroke-linejoin="round" d={galon_path} />
                        </g>
                        <rect x="108" y="12" width="124" height="72" rx="16" fill={WHITE} />
                        <path fill={WHITE} stroke={WHITE} stroke-width="28" stroke-linejoin="round" d={galon_path} />
                        <rect x="120" y="24" width="100" height="50" rx="10" fill={CORAL} stroke={INK} stroke-width="10" />
                        <path fill={WHITE} stroke={INK} stroke-width="11" stroke-linejoin="round" d={galon_path} />
                        <g clip-path="url(#s11-galon-clip)">
                            <rect x="36" y={water_y} width="268" height={water_h} fill={ACID_GREEN} />
                        </g>
                        <path fill="none" stroke={INK} stroke-width="11" stroke-linejoin="round" d={galon_path} />
                    </g>
                </g>
            </g>
        )
    } else if lt < 8.011 {
        // 11.2 Kopi (MARIGOLD)
        let st_t = lt - 4.017;
        let header = header_strip("Things you didn't know · 2/4", INK, WHITE);
        let setup_op = ease_out_cubic(window(st_t, 0.05, 0.40));
        let slam_p = window(st_t, 0.55, 0.45);
        let sb = back_out(slam_p, 1.7);
        let s = if st_t < 0.55 { 1.50 } else { 1.50 - 0.50 * sb };
        let vel = if st_t >= 0.55 && slam_p < 1.0 { 1.0 - slam_p } else { 0.0 };
        let hero_tf = format!("translate(420 510) scale({s:.4}) translate(-420 -510)");
        let hero = velocity_slam_text("24 kg", 96.0, 585.0, 330, "start", INK, WHITE, CORAL, vel);
        let squiggle = doodle_squiggle(100.0, 635.0, 740.0, CORAL, window(st_t, 1.00, 0.35));

        let conv = if st_t >= 1.35 {
            let (sw, sh, st) = cutout_sticker(frame, ctx, "biji kopi  •  ± 2.300 cangkir", 96.0, 695.0, 44, 32.0, 16.0, CORAL, WHITE);
            let tf = sticker_slap_tf(st_t, 1.35, 0.28, 96.0 + sw * 0.5, 695.0 + sh * 0.5, 2.0);
            Some(fframes::svgr!(<g transform={tf}>{st}</g>))
        } else {
            None
        };

        let mut cups = Vec::with_capacity(23);
        for idx in 0..23 {
            let col = (idx % 6) as f32;
            let row = (idx / 6) as f32;
            let gx = 1140.0 + col * 100.0;
            let gy = 335.0 + row * 112.0;
            let bt = 0.12 + idx as f32 * 0.04;
            if st_t >= bt {
                let p = window(st_t, bt, 0.22);
                let b = back_out(p, 1.7);
                let cs = 1.15 * (1.35 - 0.35 * b);
                let tf = format!("translate({gx:.1} {gy:.1}) scale({cs:.4}) translate(-32 -32)");
                cups.push(fframes::svgr!(
                    <g transform={tf}>
                        <path fill="none" stroke={WHITE} stroke-width="5" d="M46 26 H54 A6 6 0 0 1 54 38 H46" />
                        <path fill={MARIGOLD} stroke={WHITE} stroke-width="4" stroke-linejoin="round" d="M12 20 H46 V42 A14 14 0 0 1 32 56 H26 A14 14 0 0 1 12 42 Z" />
                    </g>
                ));
            }
        }
        let sheet_tf = sticker_slap_tf(st_t, 0.05, 0.30, 1390.0, 520.0, -4.5);

        fframes::svgr!(
            <g>
                {header}
                <text x="96" y="218" font-family={FONT_FAMILY} font-size="50" font-weight="700" fill={INK} opacity={setup_op}>
                    "Biar tetap melek, kamu menyeduh"
                </text>
                <g transform={hero_tf}>{hero}</g>
                {squiggle}
                {conv.unwrap_or_default()}
                <g transform={sheet_tf}>
                    <rect x="1064" y="234" width="670" height="580" rx="28" fill={INK} />
                    <rect x="1050" y="220" width="670" height="580" rx="28" fill={INK} stroke={WHITE} stroke-width="11" />
                    <text x="1095" y="275" font-family={FONT_FAMILY} font-size="26" font-weight="900" fill={YELLOW}>
                        "23 cangkir  (1 ikon = 100 cangkir)"
                    </text>
                    {cups}
                </g>
            </g>
        )
    } else if lt < 12.028 {
        // 11.3 Meeting Room (ACID_GREEN)
        let st_t = lt - 8.011;
        let header = header_strip("Things you didn't know · 3/4", INK, WHITE);
        let setup_op = ease_out_cubic(window(st_t, 0.05, 0.40));
        let (jam_val, vel, pop) = dramatic_count_val(st_t, 0.25, 1.25, 2003);
        let jam_str = format_id(jam_val);
        let hero_tf = format!("translate(420 380) scale({pop:.4}) translate(-420 -380)");
        let hero = velocity_slam_text(&jam_str, 96.0, 445.0, 280, "start", INK, WHITE, YELLOW, vel);

        let book_node = if st_t >= 1.50 {
            let (bw, bh, bst) = cutout_sticker(frame, ctx, "906 booking", 1070.0, 315.0, 40, 28.0, 14.0, YELLOW, INK);
            let btf = sticker_slap_tf(st_t, 1.50, 0.26, 1070.0 + bw * 0.5, 315.0 + bh * 0.5, -4.5);
            Some(fframes::svgr!(<g transform={btf}>{bst}</g>))
        } else {
            None
        };

        let cp = ease_out_cubic(window(st_t, 0.20, 1.30));
        let min_rot = 1440.0 * cp + if st_t > 1.50 { (st_t - 1.50) * 60.0 } else { 0.0 };
        let hour_rot = 210.0 * cp;
        let clock_tf = sticker_slap_tf(st_t, 0.15, 0.30, 1690.0, 310.0, 7.0);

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
            let bt = 0.25 + idx as f32 * 0.12;
            let p = ease_out_cubic(window(st_t, bt, 0.65));
            let bar_w = (540.0 * (booking as f32 / 333.0) * p).max(4.0);
            let cnt = (booking as f32 * p).round() as u32;
            let cnt_str = cnt.to_string();
            let num_x = 385.0 + bar_w + 18.0;

            let maraton = if is_resilient && st_t >= 1.50 {
                let sx = num_x + 76.0;
                let (mw, mh, mst) = cutout_sticker(frame, ctx, "Maraton! 5 jam 53 menit", sx, y - 8.0, 24, 18.0, 8.0, YELLOW, INK);
                let mtf = sticker_slap_tf(st_t, 1.50, 0.25, sx + mw * 0.5, y - 8.0 + mh * 0.5, -2.5);
                Some(fframes::svgr!(<g transform={mtf}>{mst}</g>))
            } else {
                None
            };

            rows.push(fframes::svgr!(
                <g>
                    <text x="96" y={y + 34.0} font-family={FONT_FAMILY} font-size="32" font-weight="900" fill={INK}>{name}</text>
                    <rect x="391" y={y + 6.0} width={bar_w} height="44" rx="8" fill={INK} />
                    <rect x="385" y={y} width={bar_w} height="44" rx="8" fill={col} stroke={INK} stroke-width="4.5" />
                    <text x={num_x} y={y + 34.0} font-family={FONT_FAMILY} font-size="32" font-weight="900" fill={INK}>{cnt_str}</text>
                    {maraton.unwrap_or_default()}
                </g>
            ));
        }

        let conv_text = "83 hari rapat tanpa henti  =  250 hari kerja";
        let conv_node = if st_t >= 1.90 {
            let fit_sz = fit_font_size(frame, ctx, conv_text, 40, 26, 900, 1600.0);
            let (cw, ch, cst) = cutout_sticker(frame, ctx, conv_text, 96.0, 882.0, fit_sz, 32.0, 14.0, INK, YELLOW);
            let ctf = sticker_slap_tf(st_t, 1.90, 0.28, 96.0 + cw * 0.5, 882.0 + ch * 0.5, -1.2);
            Some(fframes::svgr!(<g transform={ctf}>{cst}</g>))
        } else {
            None
        };

        fframes::svgr!(
            <g>
                {header}
                <text x="96" y="182" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={INK} opacity={setup_op}>
                    "Totalnya, kamu duduk di ruang rapat"
                </text>
                <g transform={hero_tf}>{hero}</g>
                <text x="905" y="445" font-family={FONT_FAMILY} font-size="82" font-weight="900" fill={INK}>"jam"</text>
                {book_node.unwrap_or_default()}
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
        )
    } else {
        // 11.4 "noted, pak." (MAGENTA #FF2E63) + 3s dramatic freeze!
        let st_t = lt - 12.028;
        let header = header_strip("Things you didn't know · 4/4", WHITE, YELLOW);
        let setup_op = ease_out_cubic(window(st_t, 0.05, 0.40));
        let bubble_d = "M26 42 H194 A16 16 0 0 1 210 58 V148 A16 16 0 0 1 194 164 H88 L44 198 V164 H26 A16 16 0 0 1 10 148 V58 A16 16 0 0 1 26 42 Z";
        let bubble_tf = sticker_slap_tf(st_t, 0.10, 0.28, 230.0, 250.0, -9.0);

        let chars: [&str; 11] = ["n", "o", "t", "e", "d", ",", " ", "p", "a", "k", "."];
        let font_size = 250usize;
        let advs: [f32; 11] = [155.0, 155.0, 108.0, 148.0, 158.0, 68.0, 70.0, 162.0, 158.0, 152.0, 76.0];
        let total_w: f32 = advs.iter().sum();
        let mut cursor_x = 960.0 - total_w * 0.5;
        let base_y = 635.0_f32;
        let mut char_nodes = Vec::new();
        let mut period_x = cursor_x;
        for (idx, &ch) in chars.iter().enumerate() {
            let w = advs[idx];
            let ct = 0.20 + idx as f32 * 0.055;
            if idx == chars.len() - 1 {
                period_x = cursor_x + w * 0.5;
            }
            if st_t >= ct && ch != " " {
                let cp = window(st_t, ct, 0.24);
                let cb = back_out(cp, 1.8);
                let s = 2.0 - 1.0 * cb;
                let dy = -65.0 * (1.0 - cb);
                let rot = if idx % 2 == 0 { -8.0 } else { 8.0 } * (1.0 - cb);
                let vel = if cp < 1.0 { 1.0 - cp } else { 0.0 };
                let px = cursor_x + w * 0.5;
                let py = base_y - 75.0;
                let tf = format!("translate({px:.1} {py2:.1}) rotate({rot:.2}) scale({s:.4}) translate(-{px:.1} -{py:.1})", py2 = py + dy);
                let g = velocity_slam_text(ch, cursor_x, base_y, font_size, "start", WHITE, INK, YELLOW, vel);
                char_nodes.push(fframes::svgr!(<g transform={tf}>{g}</g>));
            }
            cursor_x += w;
        }

        let squiggle = doodle_squiggle(960.0 - total_w * 0.45, 690.0, total_w * 0.9, YELLOW, window(st_t, 0.85, 0.32));
        let rays = if st_t >= 0.82 && st_t <= 1.55 {
            let rp = ease_out_cubic(window(st_t, 0.82, 0.55));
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

        let arch = if st_t >= 0.90 {
            let (aw, ah, ast) = cutout_sticker(frame, ctx, "Frasa paling sering terucap · 2026", 540.0, 765.0, 38, 30.0, 14.0, INK, YELLOW);
            let atf = sticker_slap_tf(st_t, 0.90, 0.28, 540.0 + aw * 0.5, 765.0 + ah * 0.5, 2.5);
            Some(fframes::svgr!(<g transform={atf}>{ast}</g>))
        } else {
            None
        };

        fframes::svgr!(
            <g>
                {header}
                <text x="960" y="255" text-anchor="middle" font-family={FONT_FAMILY} font-size="46" font-weight="700" fill={YELLOW} opacity={setup_op}>
                    "Kalimat yang paling sering kamu ucapkan..."
                </text>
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
                {char_nodes}
                {squiggle}
                {rays.unwrap_or_default()}
                {arch.unwrap_or_default()}
            </g>
        )
    }
}

// ============================================================================
// SCENE 12: CLOSING + FULL YEAR SHARE-CARD REKAP (117.075s -> 127.060s, INK #121212)
// ============================================================================
pub fn render_s12_closing<'a>(lt: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    if lt < 4.50 {
        // Part A: Monumental ACI Hexagon Emblem + Closing Gratitude + Hexagon Confetti
        let emb_p = back_out(window(lt, 0.10, 0.55), 1.6);
        let emb_tf = format!("translate(960 360) scale({emb_p:.4}) translate(-960 -360)");
        let emblem = aci_hex_emblem(ctx, 960.0, 360.0, 175.0, lt, true);
        let t_op = ease_out_cubic(window(lt, 0.65, 0.60));
        let s_op = ease_out_cubic(window(lt, 1.35, 0.60));
        let confetti = hex_confetti_burst(lt, 0.55);

        fframes::svgr!(
            <g>
                {confetti}
                <g transform={emb_tf}>{emblem}</g>
                <text x="960" y="720" text-anchor="middle" font-family={FONT_FAMILY} font-size="112" font-weight="900" fill={WHITE} opacity={t_op}>
                    "Terima kasih, 2026."
                </text>
                <text x="960" y="810" text-anchor="middle" font-family={FONT_FAMILY} font-size="48" font-weight="700" fill={ACID_GREEN} opacity={s_op}>
                    "Satu tim, babak baru — 2027"
                </text>
            </g>
        )
    } else {
        // Part B: Full-Year ACI Wrapped 2026 Share-Card Rekap (4.50..9.985s)
        let st_t = lt - 4.50;
        let tf = sticker_slap_tf(st_t, 0.0, 0.30, 960.0, 540.0, -1.2);
        let emblem = aci_hex_emblem(ctx, 1300.0, 190.0, 56.0, lt, false);
        let rows: [(&str, &str, &str); 5] = [
            ("248 orang", "3 wajah baru · 4 generasi", CORAL),
            ("24 training", "410 peserta · 5 sistem baru", MARIGOLD),
            ("34 Jumat Bugar", "3 acara besar · Nasi Rendang #1", ACID_GREEN),
            ("593 galon · 24 kg kopi", "11.267 liter · ± 2.300 cangkir", COBALT),
            ("906 booking · 2.003 jam", "\"noted, pak.\"", MAGENTA),
        ];
        let mut rnodes = Vec::with_capacity(5);
        for (idx, &(left, right, col)) in rows.iter().enumerate() {
            let ry = 285.0 + idx as f32 * 116.0;
            rnodes.push(fframes::svgr!(
                <g>
                    <rect x="526" y={ry + 6.0} width="870" height="94" rx="16" fill={INK} />
                    <rect x="520" y={ry} width="870" height="94" rx="16" fill={WHITE} stroke={INK} stroke-width="5" />
                    <polygon points={hex_points_str(564.0, ry + 47.0, 16.0, true)} fill={col} stroke={INK} stroke-width="3.5" />
                    <text x="598" y={ry + 58.0} font-family={FONT_FAMILY} font-size="30" font-weight="900" fill={INK}>{left}</text>
                    <text x="1364" y={ry + 56.0} text-anchor="end" font-family={FONT_FAMILY} font-size="23" font-weight="700" fill={INK} opacity="0.82">{right}</text>
                </g>
            ));
        }

        fframes::svgr!(
            <g transform={tf}>
                <rect x="476" y="96" width="972" height="900" rx="34" fill={INK} />
                <rect x="462" y="82" width="972" height="900" rx="34" fill={ACID_GREEN} stroke={WHITE} stroke-width="12" />
                <text x="520" y="158" font-family={FONT_FAMILY} font-size="28" font-weight="900" fill={INK}>
                    "ACI WRAPPED 2026"
                </text>
                <text x="520" y="220" font-family={FONT_FAMILY} font-size="46" font-weight="900" fill={INK}>
                    "Satu tahun dalam satu kartu"
                </text>
                {emblem}
                {rnodes}
                <text x="520" y="925" font-family={FONT_FAMILY} font-size="26" font-weight="900" fill={INK}>
                    "ACI · Satu tim, babak baru — 2027"
                </text>
            </g>
        )
    }
}
