use fframes::{FFramesContext, Frame, Svgr};
use crate::wrapped_fx::{
    ACID_GREEN, ACI_ORANGE, COBALT, CORAL, CRIMSON, CYAN, EMERALD, FONT_FAMILY, GOLD, INK, MAGENTA,
    MARIGOLD, PINK, VIOLET, WHITE, YELLOW, aci_hex_emblem, arch_photo, back_out,
    circle_photo, cutout_sticker, doodle_squiggle, dramatic_count_val, ease_out_cubic,
    fit_font_size, format_id, header_strip, hex_confetti_burst, polaroid_photo,
    rounded_photo_card, sticker_slap_tf, velocity_slam_text, window,
};

// ============================================================================
// SCENE 8: SISTEM BARU (63.0 -> 73.0s, CYAN #00B8D9, Boot Progress + Rounded Cards)
// ============================================================================
pub fn render_s8_sistem<'a>(lt: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let header = header_strip("Sistem baru · 08", INK, WHITE);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));
    let (_, vel, pop) = dramatic_count_val(lt, 0.70, 0.70, 5);
    let hero_tf = format!("translate(180 330) scale({pop:.4}) translate(-180 -330)");
    let hero = velocity_slam_text("5", 96.0, 400.0, 220, "start", INK, WHITE, YELLOW, vel);

    // Live boot progress bar 0% -> 100%
    let boot_p = ease_out_cubic(window(lt, 1.40, 3.60));
    let boot_w = (680.0 * boot_p).max(8.0);
    let boot_pct = (100.0 * boot_p).round() as u32;
    let boot_lbl = if boot_pct >= 100 { "ALL SYSTEMS LIVE · 100%".to_string() } else { format!("MEMASANG SISTEM... {boot_pct}%") };

    let systems: [(&str, &str, &str); 5] = [
        ("GLPI", "tiket & aset rapi dalam 1 tempat", "sistem-1.jpg"),
        ("Paperless-ngx", "arsip legal digital", "sistem-2.jpg"),
        ("PenMark", "tanda tangan digital", "sistem-3.jpg"),
        ("Kaspersky", "endpoint terpusat", "sistem-4.jpg"),
        ("Jaringan baru", "Wi-Fi area baru nyala", "sistem-5.jpg"),
    ];
    let mut cards = Vec::with_capacity(5);
    for (idx, &(nama, dampak, img)) in systems.iter().enumerate() {
        let st = 1.65 + idx as f32 * 0.62;
        if lt >= st {
            let p = back_out(window(lt, st, 0.35), 1.6);
            let y = 465.0 + idx as f32 * 112.0;
            let tf = format!("translate(96 {y:.1}) scale({p:.4} 1) translate(-96 -{y:.1})");
            let cid = format!("rnd-s8-{idx}");
            cards.push(fframes::svgr!(
                <g transform={tf}>
                    <rect x="104" y={y + 8.0} width="1720" height="92" rx="18" fill={INK} />
                    <rect x="96" y={y} width="1720" height="92" rx="18" fill={WHITE} stroke={INK} stroke-width="5" />
                    {rounded_photo_card(ctx, img, &cid, 114.0, y + 10.0, 96.0, 72.0, 12.0, YELLOW, lt)}
                    <text x="236" y={y + 58.0} font-family={FONT_FAMILY} font-size="38" font-weight="900" fill={INK}>{nama}</text>
                    <text x="640" y={y + 56.0} font-family={FONT_FAMILY} font-size="30" font-weight="700" fill="#1D6BFF">{dampak}</text>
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
            <text x="260" y="365" font-family={FONT_FAMILY} font-size="72" font-weight="900" fill={WHITE}>"sistem baru hidup"</text>
            <rect x="1140" y="305" width="680" height="44" rx="12" fill={INK} fill-opacity="0.25" stroke={INK} stroke-width="4" />
            <rect x="1140" y="305" width={boot_w} height="44" rx="12" fill={ACID_GREEN} stroke={INK} stroke-width="4" />
            <text x="1480" y="336" text-anchor="middle" font-family={FONT_FAMILY} font-size="22" font-weight="900" fill={INK}>{boot_lbl}</text>
            {cards}
        </g>
    )
}

// ============================================================================
// SCENE 9: MENU FAVORIT (73.0 -> 81.0s, MAGENTA #FF2E63, Plate + Rising Steam + Podium)
// ============================================================================
pub fn render_s9_menu<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    let header = header_strip("Menu favorit · 09", WHITE, YELLOW);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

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
                <text x={x + 137.5} y={y - 68.0} text-anchor="middle" font-family={FONT_FAMILY} font-size="32" font-weight="900" fill={WHITE}>{nama}</text>
                <text x={x + 137.5} y={y - 22.0} text-anchor="middle" font-family={FONT_FAMILY} font-size="44" font-weight="900" fill={YELLOW}>{pct_str}</text>
                <text x={x + 137.5} y={y + 88.0} text-anchor="middle" font-family={FONT_FAMILY} font-size="72" font-weight="900" fill={INK}>{rank}</text>
            </g>
        ));
    }

    // Circular plate-framed menu photo + animated rising steam curls
    let mut steam = Vec::with_capacity(3);
    for i in 0..3 {
        let sx = 1380.0 + i as f32 * 95.0;
        let dy = ((lt * 38.0 + i as f32 * 24.0) % 60.0);
        let op = (1.0 - dy / 60.0) * 0.78;
        let sway = (lt * 3.0 + i as f32).sin() * 12.0;
        let d = format!("M{sx:.1} {y0:.1} Q{mx:.1} {my:.1} {sx:.1} {y1:.1}", y0 = 290.0 - dy, mx = sx + sway, my = 245.0 - dy, y1 = 200.0 - dy);
        steam.push(fframes::svgr!(<path d={d} fill="none" stroke={WHITE} stroke-width="8" stroke-linecap="round" opacity={op} />));
    }

    let ph_op = ease_out_cubic(window(lt, 2.55, 0.50));
    let resp_node = if lt >= 3.10 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "86 responden polling", 1290.0, 865.0, 34, 24.0, 12.0, ACID_GREEN, INK);
        let tf = sticker_slap_tf(lt, 3.10, 0.28, 1290.0 + sw * 0.5, 865.0 + sh * 0.5, -2.5);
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
            <g opacity={ph_op}>
                {steam}
                {circle_photo(ctx, "menu-1.jpg", "circ-s9-menu", 1475.0, 565.0, 245.0, YELLOW, lt)}
            </g>
            {resp_node.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// SCENE 10: JUMAT BUGAR (81.0 -> 90.0s, ACID_GREEN #1ED760, ECG Wave + Circles + Polaroids)
// ============================================================================
pub fn render_s10_jumat<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    let header = header_strip("Jumat Bugar · 10", INK, WHITE);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    let (cnt, vel, pop) = dramatic_count_val(lt, 0.85, 2.10, 34);
    let hero_tf = format!("translate(260 400) scale({pop:.4}) translate(-260 -400)");
    let hero = velocity_slam_text(&cnt.to_string(), 96.0, 455.0, 270, "start", INK, WHITE, YELLOW, vel);

    // Animated ECG heartbeat pulse wave across top right
    let ecg_p = ease_out_cubic(window(lt, 0.40, 2.20));
    let ecg_len = 520.0_f32;
    let ecg_off = ecg_len * (1.0 - ecg_p);
    let ecg_d = "M520 380 H600 L625 320 L655 445 L685 280 L715 410 L740 380 H920";

    // 34 pulsing circular calendar dots (NOT hexagons!)
    let mut dots = Vec::with_capacity(34);
    for i in 0..34 {
        let col = (i % 9) as f32;
        let row = (i / 9) as f32;
        let dx = 140.0 + col * 84.0;
        let dy = 610.0 + row * 74.0;
        let lit = i < cnt as usize;
        let r = if lit { 28.0 + (lt * 4.0 + i as f32 * 0.4).sin() * 2.5 } else { 24.0 };
        dots.push(fframes::svgr!(
            <circle cx={dx} cy={dy} r={r} fill={if lit { YELLOW } else { WHITE }} stroke={INK} stroke-width="4.5" opacity={if lit { 1.0 } else { 0.25 }} />
        ));
    }

    let sub_node = if lt >= 3.00 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "kali kita bugar bareng · hari Jumat", 96.0, 915.0, 34, 26.0, 12.0, WHITE, INK);
        let tf = sticker_slap_tf(lt, 3.00, 0.28, 96.0 + sw * 0.5, 915.0 + sh * 0.5, -1.5);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    let fotos = [
        ("jumat-bugar-1.jpg", 1230.0_f32, 370.0_f32, -4.0_f32, 3.10_f32),
        ("jumat-bugar-2.jpg", 1600.0, 390.0, 3.5, 3.35),
        ("jumat-bugar-3.jpg", 1420.0, 690.0, -2.0, 3.60),
    ];
    let mut pols = Vec::with_capacity(3);
    for (idx, &(fname, cx, cy, tilt, ft)) in fotos.iter().enumerate() {
        if lt >= ft {
            let p = back_out(window(lt, ft, 0.38), 1.6);
            let cid = format!("pol-s10-{idx}");
            pols.push(polaroid_photo(ctx, fname, &cid, cx, cy, 340.0, 310.0, "Jumat Bugar", tilt, lt + idx as f32, p));
        }
    }

    let top3 = if lt >= 3.90 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "Top 3: [DUMMY — Peserta 1, 2, 3]", 1060.0, 905.0, 28, 22.0, 10.0, YELLOW, INK);
        let tf = sticker_slap_tf(lt, 3.90, 0.28, 1060.0 + sw * 0.5, 905.0 + sh * 0.5, 1.8);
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
            <path d={ecg_d} fill="none" stroke={INK} stroke-width="9" stroke-linecap="round" stroke-linejoin="round" stroke-dasharray={format!("{ecg_len:.1}")} stroke-dashoffset={format!("{ecg_off:.1}")} />
            {dots}
            {sub_node.unwrap_or_default()}
            {pols}
            {top3.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// SCENE 11A: ACARA 1 — CNY (90.0 -> 96.0s, CRIMSON #D91E36 + Swinging Lanterns)
// ============================================================================
pub fn render_s11a_cny<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    let header = header_strip("Momen kebersamaan · 1/3", WHITE, GOLD);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.45));

    // 4 swinging red & gold Chinese lanterns hanging from top
    let mut lanterns = Vec::with_capacity(4);
    for i in 0..4 {
        let lx = 260.0 + i as f32 * 460.0;
        let swing = (lt * 2.4 + i as f32 * 1.1).sin() * 6.5;
        lanterns.push(fframes::svgr!(
            <g transform={format!("translate({lx:.1} 0) rotate({swing:.2})")}>
                <line x1="0" y1="0" x2="0" y2="90" stroke={GOLD} stroke-width="5" />
                <ellipse cx="0" cy="145" rx="48" ry="56" fill={CRIMSON} stroke={GOLD} stroke-width="6" />
                <rect x="-22" y="84" width="44" height="14" rx="4" fill={GOLD} stroke={INK} stroke-width="3" />
                <rect x="-22" y="196" width="44" height="14" rx="4" fill={GOLD} stroke={INK} stroke-width="3" />
                <line x1="0" y1="210" x2="0" y2="255" stroke={GOLD} stroke-width="5" stroke-linecap="round" />
            </g>
        ));
    }

    let tp = back_out(window(lt, 0.65, 0.40), 1.8);
    let tf = format!("translate(320 470) scale({tp:.4}) translate(-320 -470)");
    let sticker = if lt >= 1.45 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "Chinese New Year · 2026", 96.0, 620.0, 40, 28.0, 14.0, GOLD, INK);
        let stf = sticker_slap_tf(lt, 1.45, 0.28, 96.0 + sw * 0.5, 620.0 + sh * 0.5, -2.0);
        Some(fframes::svgr!(<g transform={stf}>{st}</g>))
    } else {
        None
    };

    let ph_op = ease_out_cubic(window(lt, 1.10, 0.55));
    fframes::svgr!(
        <g>
            {lanterns}
            {header}
            <text x="96" y="295" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={GOLD} opacity={setup_op}>
                "Acara internal #1"
            </text>
            <g transform={tf}>
                {velocity_slam_text("CNY", 96.0, 545.0, 270, "start", WHITE, INK, GOLD, 0.0)}
            </g>
            {sticker.unwrap_or_default()}
            <g opacity={ph_op}>
                {rounded_photo_card(ctx, "event-terbesar-1.jpg", "rnd-s11a", 1080.0, 300.0, 720.0, 540.0, 30.0, GOLD, lt)}
            </g>
        </g>
    )
}

// ============================================================================
// SCENE 11B: ACARA 2 — HALAL BI HALAL (96.0 -> 102.0s, EMERALD #0F8A5F + Ketupat)
// ============================================================================
pub fn render_s11b_hbh<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    let header = header_strip("Momen kebersamaan · 2/3", WHITE, GOLD);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.45));

    // Swaying woven ketupat diamond ornaments
    let mut ketupats = Vec::with_capacity(3);
    for i in 0..3 {
        let kx = 320.0 + i as f32 * 560.0;
        let swing = (lt * 2.1 + i as f32 * 1.4).sin() * 5.5;
        let pts = format!("0,80 42,126 0,172 -42,126");
        ketupats.push(fframes::svgr!(
            <g transform={format!("translate({kx:.1} 0) rotate({swing:.2})")}>
                <line x1="0" y1="0" x2="0" y2="80" stroke={GOLD} stroke-width="5" />
                <polygon points={pts} fill={GOLD} stroke={WHITE} stroke-width="5" stroke-linejoin="round" />
                <line x1="-21" y1="103" x2="21" y2="149" stroke={EMERALD} stroke-width="4" />
                <line x1="21" y1="103" x2="-21" y2="149" stroke={EMERALD} stroke-width="4" />
            </g>
        ));
    }

    let tp = back_out(window(lt, 0.65, 0.40), 1.8);
    let tf = format!("translate(480 460) scale({tp:.4}) translate(-480 -460)");
    let sticker = if lt >= 1.50 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "Saling memaafkan, makin erat satu tim", 96.0, 625.0, 34, 26.0, 14.0, GOLD, INK);
        let stf = sticker_slap_tf(lt, 1.50, 0.28, 96.0 + sw * 0.5, 625.0 + sh * 0.5, 1.8);
        Some(fframes::svgr!(<g transform={stf}>{st}</g>))
    } else {
        None
    };

    let ph_op = ease_out_cubic(window(lt, 1.05, 0.55));
    fframes::svgr!(
        <g>
            {ketupats}
            {header}
            <text x="96" y="295" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={GOLD} opacity={setup_op}>
                "Acara internal #2"
            </text>
            <g transform={tf}>
                {velocity_slam_text("Halal bi Halal", 96.0, 515.0, 134, "start", WHITE, INK, GOLD, 0.0)}
            </g>
            {sticker.unwrap_or_default()}
            <g opacity={ph_op}>
                {arch_photo(ctx, "grup-besar.jpg", "arch-s11b", 1210.0, 230.0, 530.0, 680.0, GOLD, lt)}
            </g>
        </g>
    )
}

// ============================================================================
// SCENE 11C: ACARA 3 — ACI FAMILY FESTIVAL (102.0 -> 108.0s, TANGERINE #FF6B2B + Bunting)
// ============================================================================
pub fn render_s11c_fest<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    let header = header_strip("Momen kebersamaan · 3/3", WHITE, YELLOW);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.45));

    // Waving festival bunting flags across top
    let bcolors = [YELLOW, ACID_GREEN, WHITE, MAGENTA, COBALT];
    let mut flags = Vec::with_capacity(16);
    for i in 0..16 {
        let x0 = i as f32 * 124.0 - 20.0;
        let xm = x0 + 62.0;
        let x1 = x0 + 124.0;
        let sway = (lt * 3.5 + i as f32 * 0.6).sin() * 8.0;
        let pts = format!("{x0:.1},95 {x1:.1},95 {xm:.1},{yb:.1}", yb = 185.0 + sway);
        flags.push(fframes::svgr!(<polygon points={pts} fill={bcolors[i % bcolors.len()]} stroke={INK} stroke-width="4" />));
    }

    let tp = back_out(window(lt, 0.65, 0.40), 1.8);
    let tf = format!("translate(420 470) scale({tp:.4}) translate(-420 -470)");
    let sticker = if lt >= 1.50 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "Seru bareng keluarga besar ACI", 96.0, 675.0, 38, 28.0, 14.0, ACID_GREEN, INK);
        let stf = sticker_slap_tf(lt, 1.50, 0.28, 96.0 + sw * 0.5, 675.0 + sh * 0.5, -2.0);
        Some(fframes::svgr!(<g transform={stf}>{st}</g>))
    } else {
        None
    };

    let p1 = back_out(window(lt, 1.00, 0.42), 1.6);
    let ph = if lt >= 1.00 {
        Some(polaroid_photo(ctx, "event-terbesar-1.jpg", "pol-s11c", 1450.0, 560.0, 580.0, 520.0, "ACI Family Festival", 4.0, lt, p1))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            <path d="M0 95 Q960 125 1920 95" fill="none" stroke={INK} stroke-width="7" />
            {flags}
            {header}
            <text x="96" y="290" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={YELLOW} opacity={setup_op}>
                "Acara internal #3"
            </text>
            <g transform={tf}>
                {velocity_slam_text("ACI Family", 96.0, 445.0, 140, "start", WHITE, INK, YELLOW, 0.0)}
                {velocity_slam_text("Festival", 96.0, 590.0, 155, "start", YELLOW, INK, WHITE, 0.0)}
            </g>
            {sticker.unwrap_or_default()}
            {ph.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// SCENE 12: THINGS YOU DIDN'T KNOW (108.0 -> 126.0s, 4 x 4.5s, Rich Data Animation)
// ============================================================================
pub fn render_s12_tydk<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    if lt < 4.50 {
        // 12.1 Galon (COBALT)
        let header = header_strip("Things you didn't know · 1/4", WHITE, YELLOW);
        let setup_op = ease_out_cubic(window(lt, 0.05, 0.45));
        let (cnt, vel, pop) = dramatic_count_val(lt, 0.45, 1.35, 593);
        let hero_tf = format!("translate(380 540) scale({pop:.4}) translate(-380 -540)");
        let hero = velocity_slam_text(&cnt.to_string(), 96.0, 620.0, 420, "start", WHITE, INK, YELLOW, vel);
        let squiggle = doodle_squiggle(100.0, 668.0, 720.0, YELLOW, window(lt, 1.85, 0.35));
        let conv = if lt >= 1.85 {
            let (sw, sh, st) = cutout_sticker(frame, ctx, "galon air  =  11.267 liter", 96.0, 725.0, 46, 32.0, 16.0, YELLOW, INK);
            let tf = sticker_slap_tf(lt, 1.85, 0.28, 96.0 + sw * 0.5, 725.0 + sh * 0.5, -2.0);
            Some(fframes::svgr!(<g transform={tf}>{st}</g>))
        } else {
            None
        };

        let galon_path = "M90 110 H250 L296 196 V518 A30 30 0 0 1 266 548 H74 A30 30 0 0 1 44 518 V196 Z";
        let liq_p = ease_out_cubic(window(lt, 0.45, 1.35));
        let water_y = 556.0 - 436.0 * liq_p;
        let water_h = (436.0 * liq_p).max(2.0);
        let wave_dy = (lt * 6.0).sin() * 6.0;
        let galon_tf = sticker_slap_tf(lt, 0.20, 0.32, 1460.0, 560.0, 4.5);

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
                        <defs><clipPath id="s12-galon-clip"><path d={galon_path} /></clipPath></defs>
                        <g transform="translate(14 14)">
                            <rect x="108" y="12" width="124" height="72" rx="16" fill={INK} />
                            <path fill={INK} stroke={INK} stroke-width="28" stroke-linejoin="round" d={galon_path} />
                        </g>
                        <rect x="108" y="12" width="124" height="72" rx="16" fill={WHITE} />
                        <path fill={WHITE} stroke={WHITE} stroke-width="28" stroke-linejoin="round" d={galon_path} />
                        <rect x="120" y="24" width="100" height="50" rx="10" fill={CORAL} stroke={INK} stroke-width="10" />
                        <path fill={WHITE} stroke={INK} stroke-width="11" stroke-linejoin="round" d={galon_path} />
                        <g clip-path="url(#s12-galon-clip)">
                            <rect x="36" y={water_y + wave_dy * 0.4} width="268" height={water_h} fill={ACID_GREEN} />
                            <circle cx="110" cy={490.0 - ((lt * 90.0) % 240.0)} r="14" fill={WHITE} stroke={INK} stroke-width="4" />
                            <circle cx="195" cy={520.0 - ((lt * 110.0) % 280.0)} r="19" fill={YELLOW} stroke={INK} stroke-width="4" />
                        </g>
                        <path fill="none" stroke={INK} stroke-width="11" stroke-linejoin="round" d={galon_path} />
                    </g>
                </g>
            </g>
        )
    } else if lt < 9.00 {
        // 12.2 Kopi (MARIGOLD)
        let st_t = lt - 4.50;
        let header = header_strip("Things you didn't know · 2/4", INK, WHITE);
        let setup_op = ease_out_cubic(window(st_t, 0.05, 0.45));
        let slam_p = window(st_t, 0.65, 0.45);
        let sb = back_out(slam_p, 1.7);
        let s = if st_t < 0.65 { 1.50 } else { 1.50 - 0.50 * sb };
        let vel = if st_t >= 0.65 && slam_p < 1.0 { 1.0 - slam_p } else { 0.0 };
        let hero_tf = format!("translate(420 510) scale({s:.4}) translate(-420 -510)");
        let hero = velocity_slam_text("24 kg", 96.0, 585.0, 330, "start", INK, WHITE, CORAL, vel);
        let squiggle = doodle_squiggle(100.0, 635.0, 740.0, CORAL, window(st_t, 1.15, 0.35));
        let conv = if st_t >= 1.50 {
            let (sw, sh, st) = cutout_sticker(frame, ctx, "biji kopi  •  ± 2.300 cangkir", 96.0, 695.0, 44, 32.0, 16.0, CORAL, WHITE);
            let tf = sticker_slap_tf(st_t, 1.50, 0.28, 96.0 + sw * 0.5, 695.0 + sh * 0.5, 2.0);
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
            let bt = 0.15 + idx as f32 * 0.042;
            if st_t >= bt {
                let p = window(st_t, bt, 0.24);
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
    } else if lt < 13.50 {
        // 12.3 Meeting Room (ACID_GREEN)
        let st_t = lt - 9.00;
        let header = header_strip("Things you didn't know · 3/4", INK, WHITE);
        let setup_op = ease_out_cubic(window(st_t, 0.05, 0.45));
        let (jam_val, vel, pop) = dramatic_count_val(st_t, 0.30, 1.35, 2003);
        let hero_tf = format!("translate(420 380) scale({pop:.4}) translate(-420 -380)");
        let hero = velocity_slam_text(&format_id(jam_val), 96.0, 445.0, 280, "start", INK, WHITE, YELLOW, vel);

        let book_node = if st_t >= 1.65 {
            let (bw, bh, bst) = cutout_sticker(frame, ctx, "906 booking", 1070.0, 315.0, 40, 28.0, 14.0, YELLOW, INK);
            let btf = sticker_slap_tf(st_t, 1.65, 0.26, 1070.0 + bw * 0.5, 315.0 + bh * 0.5, -4.5);
            Some(fframes::svgr!(<g transform={btf}>{bst}</g>))
        } else {
            None
        };

        let cp = ease_out_cubic(window(st_t, 0.25, 1.40));
        let min_rot = 1440.0 * cp + if st_t > 1.65 { (st_t - 1.65) * 75.0 } else { 0.0 };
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
            let bt = 0.30 + idx as f32 * 0.14;
            let p = ease_out_cubic(window(st_t, bt, 0.70));
            let bar_w = (540.0 * (booking as f32 / 333.0) * p).max(4.0);
            let cnt = (booking as f32 * p).round() as u32;
            let num_x = 385.0 + bar_w + 18.0;
            let maraton = if is_resilient && st_t >= 1.65 {
                let sx = num_x + 76.0;
                let (mw, mh, mst) = cutout_sticker(frame, ctx, "Maraton! 5 jam 53 menit", sx, y - 8.0, 24, 18.0, 8.0, YELLOW, INK);
                let mtf = sticker_slap_tf(st_t, 1.65, 0.25, sx + mw * 0.5, y - 8.0 + mh * 0.5, -2.5);
                Some(fframes::svgr!(<g transform={mtf}>{mst}</g>))
            } else {
                None
            };
            rows.push(fframes::svgr!(
                <g>
                    <text x="96" y={y + 34.0} font-family={FONT_FAMILY} font-size="32" font-weight="900" fill={INK}>{name}</text>
                    <rect x="391" y={y + 6.0} width={bar_w} height="44" rx="8" fill={INK} />
                    <rect x="385" y={y} width={bar_w} height="44" rx="8" fill={col} stroke={INK} stroke-width="4.5" />
                    <text x={num_x} y={y + 34.0} font-family={FONT_FAMILY} font-size="32" font-weight="900" fill={INK}>{cnt.to_string()}</text>
                    {maraton.unwrap_or_default()}
                </g>
            ));
        }

        let conv_text = "83 hari rapat tanpa henti  =  250 hari kerja";
        let conv_node = if st_t >= 2.05 {
            let fit_sz = fit_font_size(frame, ctx, conv_text, 40, 26, 900, 1600.0);
            let (cw, ch, cst) = cutout_sticker(frame, ctx, conv_text, 96.0, 882.0, fit_sz, 32.0, 14.0, INK, YELLOW);
            let ctf = sticker_slap_tf(st_t, 2.05, 0.28, 96.0 + cw * 0.5, 882.0 + ch * 0.5, -1.2);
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
        // 12.4 "noted, pak." (MAGENTA) + bouncing typing dots + 3.2s dramatic freeze!
        let st_t = lt - 13.50;
        let header = header_strip("Things you didn't know · 4/4", WHITE, YELLOW);
        let setup_op = ease_out_cubic(window(st_t, 0.05, 0.45));
        let bubble_d = "M26 42 H194 A16 16 0 0 1 210 58 V148 A16 16 0 0 1 194 164 H88 L44 198 V164 H26 A16 16 0 0 1 10 148 V58 A16 16 0 0 1 26 42 Z";
        let bubble_tf = sticker_slap_tf(st_t, 0.10, 0.28, 230.0, 250.0, -9.0);
        let d0 = (st_t * 7.0).sin().max(0.0) * -9.0;
        let d1 = (st_t * 7.0 - 1.0).sin().max(0.0) * -9.0;
        let d2 = (st_t * 7.0 - 2.0).sin().max(0.0) * -9.0;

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
            let ct = 0.28 + idx as f32 * 0.06;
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

        let squiggle = doodle_squiggle(960.0 - total_w * 0.45, 690.0, total_w * 0.9, YELLOW, window(st_t, 1.00, 0.32));
        let rays = if st_t >= 0.95 && st_t <= 1.75 {
            let rp = ease_out_cubic(window(st_t, 0.95, 0.55));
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

        let arch = if st_t >= 1.05 {
            let (aw, ah, ast) = cutout_sticker(frame, ctx, "Frasa paling sering terucap · 2026", 540.0, 765.0, 38, 30.0, 14.0, INK, YELLOW);
            let atf = sticker_slap_tf(st_t, 1.05, 0.28, 540.0 + aw * 0.5, 765.0 + ah * 0.5, 2.5);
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
                        <circle cx="72" cy={103.0 + d0} r="11" fill={INK} />
                        <circle cx="110" cy={103.0 + d1} r="11" fill={INK} />
                        <circle cx="148" cy={103.0 + d2} r="11" fill={INK} />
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
// SCENE 13: CLOSING FINALE — NO SHARE-CARD! (126.0 -> 134.0s, INK #121212)
// ============================================================================
pub fn render_s13_closing<'a>(lt: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let emb_p = back_out(window(lt, 0.15, 0.65), 1.6);
    let emb_tf = format!("translate(960 365) scale({emb_p:.4}) translate(-960 -365)");
    let emblem = aci_hex_emblem(ctx, 960.0, 365.0, 195.0, lt, true);

    let t_op = ease_out_cubic(window(lt, 0.90, 0.65));
    let s_op = ease_out_cubic(window(lt, 1.75, 0.65));
    let squiggle = doodle_squiggle(520.0, 765.0, 880.0, ACI_ORANGE, window(lt, 2.20, 0.55));
    let confetti = hex_confetti_burst(lt, 0.85);

    // Smooth cinematic fade to black in the last 1.5s (132.5..134.0s)
    let fade_out = 1.0 - window(lt, 6.50, 1.50);

    fframes::svgr!(
        <g opacity={fade_out}>
            {confetti}
            <g transform={emb_tf}>{emblem}</g>
            <text x="960" y="725" text-anchor="middle" font-family={FONT_FAMILY} font-size="116" font-weight="900" fill={WHITE} opacity={t_op}>
                "Terima kasih, 2026."
            </text>
            {squiggle}
            <text x="960" y="845" text-anchor="middle" font-family={FONT_FAMILY} font-size="50" font-weight="700" fill={ACID_GREEN} opacity={s_op}>
                "Satu tim, babak baru — 2027"
            </text>
        </g>
    )
}
