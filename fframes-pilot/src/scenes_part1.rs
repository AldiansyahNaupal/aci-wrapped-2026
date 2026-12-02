use fframes::{FFramesContext, Frame, Svgr};
use crate::wrapped_fx::{
    ACID_GREEN, ACI_ORANGE, COBALT, CORAL, FONT_FAMILY, INK, MARIGOLD, PINK, VELVET, VIOLET,
    WHITE, YELLOW, aci_hex_emblem, back_out, cutout_sticker, doodle_squiggle, dramatic_count_val,
    ease_out_cubic, header_strip, hex_photo_frame, hex_points_str, sticker_slap_tf,
    velocity_slam_text, window,
};

// ============================================================================
// SCENE 1: OPENING (0.000s -> 7.059s, COBALT #1D6BFF)
// ============================================================================
pub fn render_s1_opening<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    lt: f32,
) -> Svgr<'a> {
    let header = header_strip("ACI · 1 Jan – 31 Des 2026", WHITE, YELLOW);

    // Setup line first (0.1..0.8s)
    let setup_op = ease_out_cubic(window(lt, 0.10, 0.55));

    // "Wrapped" slams on downbeat 1.068s, "2026" slams on 2.067s
    let wp = window(lt, 0.85, 0.32);
    let wb = back_out(wp, 1.8);
    let w_vel = if lt >= 0.85 && wp < 1.0 { 1.0 - wp } else { 0.0 };
    let w_node = if lt >= 0.85 {
        let s = 1.45 - 0.45 * wb;
        let tf = format!("translate(420 390) scale({s:.4}) translate(-420 -390)");
        Some(fframes::svgr!(
            <g transform={tf}>{velocity_slam_text("Wrapped", 96.0, 440.0, 210, "start", WHITE, INK, YELLOW, w_vel)}</g>
        ))
    } else {
        None
    };

    let yp = window(lt, 1.85, 0.34);
    let yb = back_out(yp, 1.8);
    let y_vel = if lt >= 1.85 && yp < 1.0 { 1.0 - yp } else { 0.0 };
    let y_node = if lt >= 1.85 {
        let s = 1.45 - 0.45 * yb;
        let tf = format!("translate(360 620) scale({s:.4}) translate(-360 -620)");
        Some(fframes::svgr!(
            <g transform={tf}>{velocity_slam_text("2026", 96.0, 670.0, 250, "start", YELLOW, INK, WHITE, y_vel)}</g>
        ))
    } else {
        None
    };

    let squiggle = doodle_squiggle(100.0, 725.0, 660.0, YELLOW, window(lt, 2.25, 0.40));

    let sticker_node = if lt >= 3.065 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "Kilas balik satu tahun kita", 96.0, 775.0, 40, 30.0, 14.0, ACID_GREEN, INK);
        let tf = sticker_slap_tf(lt, 3.065, 0.28, 96.0 + sw * 0.5, 775.0 + sh * 0.5, -2.0);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    // ACI Hexagon Emblem assembling on the right
    let emb_p = back_out(window(lt, 0.25, 0.65), 1.6);
    let emb_tf = format!("translate(1430 530) scale({emb_p:.4}) translate(-1430 -530)");
    let emblem = aci_hex_emblem(ctx, 1430.0, 530.0, 235.0, lt, true);

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="210" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={WHITE} opacity={setup_op}>
                "Satu tahun penuh cerita di"
            </text>
            {w_node.unwrap_or_default()}
            {y_node.unwrap_or_default()}
            {squiggle}
            {sticker_node.unwrap_or_default()}
            <g transform={emb_tf}>{emblem}</g>
        </g>
    )
}

// ============================================================================
// SCENE 2: TOTAL KARYAWAN (7.059s -> 17.067s, CORAL #FF4D2E)
// ============================================================================
pub fn render_s2_karyawan<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    lt: f32,
) -> Svgr<'a> {
    let header = header_strip("Total karyawan · 02", WHITE, YELLOW);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    // Dramatic count-up 0 -> 248 over 0.85..2.85s (slows dramatically on final digits)
    let (cnt, vel, pop) = dramatic_count_val(lt, 0.85, 2.00, 248);
    let cnt_str = cnt.to_string();
    let hero_tf = format!("translate(380 460) scale({pop:.4}) translate(-380 -460)");
    let hero = velocity_slam_text(&cnt_str, 96.0, 520.0, 340, "start", WHITE, INK, YELLOW, vel);

    let pill_node = if lt >= 2.90 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "orang. satu tim.", 96.0, 565.0, 42, 28.0, 14.0, YELLOW, INK);
        let tf = sticker_slap_tf(lt, 2.90, 0.28, 96.0 + sw * 0.5, 565.0 + sh * 0.5, -2.0);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    // 6 division bars (96, 58, 42, 31, 21, 72) animating 3.0..4.4s
    let divs: [(&str, u32, &str); 6] = [
        ("Divisi 1", 96, YELLOW),
        ("Divisi 2", 58, WHITE),
        ("Divisi 3", 42, ACID_GREEN),
        ("Divisi 4", 31, CYAN_HEX),
        ("Divisi 5", 21, PINK),
        ("Divisi 6", 72, MARIGOLD),
    ];
    let mut bars = Vec::with_capacity(6);
    for (idx, &(lbl, val, col)) in divs.iter().enumerate() {
        let y = 695.0 + idx as f32 * 52.0;
        let bt = 3.00 + idx as f32 * 0.14;
        let p = ease_out_cubic(window(lt, bt, 0.65));
        let bw = (420.0 * (val as f32 / 96.0) * p).max(4.0);
        let cv = (val as f32 * p).round() as u32;
        let cv_s = cv.to_string();
        bars.push(fframes::svgr!(
            <g>
                <text x="96" y={y + 26.0} font-family={FONT_FAMILY} font-size="24" font-weight="700" fill={WHITE}>{lbl}</text>
                <rect x="234" y={y + 4.0} width={bw} height="30" rx="8" fill={INK} />
                <rect x="230" y={y} width={bw} height="30" rx="8" fill={col} stroke={INK} stroke-width="3.5" />
                <text x={246.0 + bw} y={y + 25.0} font-family={FONT_FAMILY} font-size="24" font-weight="900" fill={WHITE}>{cv_s}</text>
            </g>
        ));
    }

    // Real group photo in die-cut Hexagon Frame on the right
    let photo_p = back_out(window(lt, 2.95, 0.45), 1.6);
    let photo_node = if lt >= 2.95 {
        Some(hex_photo_frame(ctx, "grup-besar.jpg", "hex-s2-grup", 1420.0, 565.0, 310.0, WHITE, photo_p))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="195" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={WHITE} opacity={setup_op}>
                "Tahun ini, keluarga ACI bertumbuh menjadi"
            </text>
            <g transform={hero_tf}>{hero}</g>
            {pill_node.unwrap_or_default()}
            {bars}
            {photo_node.unwrap_or_default()}
        </g>
    )
}
const CYAN_HEX: &str = "#00E5FF";

// ============================================================================
// SCENE 3: KARYAWAN BARU (17.067s -> 27.051s, ACID_GREEN #1ED760)
// ============================================================================
pub fn render_s3_karyawan_baru<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    lt: f32,
) -> Svgr<'a> {
    let header = header_strip("Karyawan baru · 03", INK, WHITE);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    // Dramatic stepped beat slam: 1 -> 2 -> 3 (0.85s, 1.45s, 2.05s)
    let (step_val, hit_at) = if lt < 0.85 {
        (0u32, 0.85)
    } else if lt < 1.45 {
        (1, 0.85)
    } else if lt < 2.05 {
        (2, 1.45)
    } else {
        (3, 2.05)
    };
    let sp = window(lt, hit_at, 0.28);
    let sb = back_out(sp, 1.8);
    let pop = if lt >= 0.85 { 1.42 - 0.42 * sb } else { 0.8 };
    let vel = if lt >= 0.85 && sp < 1.0 { 1.0 - sp } else { 0.0 };
    let num_str = step_val.to_string();
    let hero_tf = format!("translate(220 470) scale({pop:.4}) translate(-220 -470)");
    let hero = if lt >= 0.85 {
        Some(fframes::svgr!(<g transform={hero_tf}>{velocity_slam_text(&num_str, 96.0, 560.0, 390, "start", INK, WHITE, YELLOW, vel)}</g>))
    } else {
        None
    };

    let sub_node = if lt >= 2.25 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "wajah baru bergabung", 96.0, 610.0, 40, 28.0, 14.0, YELLOW, INK);
        let tf = sticker_slap_tf(lt, 2.25, 0.26, 96.0 + sw * 0.5, 610.0 + sh * 0.5, -1.8);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    // 3 real name stickers: Chindy, Della, Taufiq
    let names = [("Chindy", WHITE, -3.5_f32), ("Della", CORAL, 2.5), ("Taufiq", YELLOW, -2.0)];
    let mut name_nodes = Vec::with_capacity(3);
    for (idx, &(nm, bg, deg)) in names.iter().enumerate() {
        let nt = 2.65 + idx as f32 * 0.28;
        if lt >= nt {
            let nx = 96.0 + idx as f32 * 265.0;
            let fg = if bg == CORAL { WHITE } else { INK };
            let (nw, nh, nst) = cutout_sticker(frame, ctx, nm, nx, 755.0, 42, 32.0, 16.0, bg, fg);
            let tf = sticker_slap_tf(lt, nt, 0.28, nx + nw * 0.5, 755.0 + nh * 0.5, deg);
            name_nodes.push(fframes::svgr!(<g transform={tf}>{nst}</g>));
        }
    }

    // Two interlocking Hexagon Photos on the right
    let p1 = back_out(window(lt, 2.55, 0.42), 1.6);
    let p2 = back_out(window(lt, 2.95, 0.42), 1.6);
    let ph1 = if lt >= 2.55 {
        Some(hex_photo_frame(ctx, "onboarding-1.jpg", "hex-s3-onb1", 1290.0, 430.0, 215.0, WHITE, p1))
    } else {
        None
    };
    let ph2 = if lt >= 2.95 {
        Some(hex_photo_frame(ctx, "onboarding-2.jpg", "hex-s3-onb2", 1565.0, 690.0, 215.0, YELLOW, p2))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="195" font-family={FONT_FAMILY} font-size="46" font-weight="700" fill={INK} opacity={setup_op}>
                "Tahun ini kita menyambut"
            </text>
            {hero.unwrap_or_default()}
            {sub_node.unwrap_or_default()}
            {name_nodes}
            {ph1.unwrap_or_default()}
            {ph2.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// SCENE 4: GENERASI (27.051s -> 39.056s, VIOLET #8B3DFF)
// ============================================================================
pub fn render_s4_generasi<'a>(lt: f32) -> Svgr<'a> {
    let header = header_strip("Generasi · 04", WHITE, YELLOW);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    // Animated 4-segment Donut Chart centered at (520, 585), radius 235
    let segs: [(&str, f32, &str, f32); 4] = [
        ("Gen Z", 46.0, YELLOW, 0.90),
        ("Milenial", 38.0, ACID_GREEN, 1.55),
        ("Gen X", 13.0, CORAL, 2.20),
        ("Boomer", 3.0, WHITE, 2.75),
    ];
    let r = 230.0_f32;
    let circ = 2.0 * std::f32::consts::PI * r;
    let mut arcs = Vec::with_capacity(4);
    let mut cum_pct = 0.0_f32;
    for &(name, pct, col, start_t) in &segs {
        let p = ease_out_cubic(window(lt, start_t, 0.65));
        let seg_len = (pct / 100.0) * circ * p;
        let rot = -90.0 + (cum_pct / 100.0) * 360.0;
        if seg_len > 1.0 {
            arcs.push(fframes::svgr!(
                <circle cx="520" cy="585" r={r} fill="none" stroke={col} stroke-width="88" stroke-dasharray={format!("{seg_len:.1} {circ:.1}")} transform={format!("rotate({rot:.2} 520 585)")} />
            ));
        }
        cum_pct += pct;

        let _ = name;
    }

    // Center Hexagon inside donut
    let center_hex = hex_points_str(520.0, 585.0, 140.0, true);
    let center_sh = hex_points_str(530.0, 595.0, 140.0, true);

    // Ranked bars on the right
    let mut bars = Vec::with_capacity(4);
    for (idx, &(name, pct, col, start_t)) in segs.iter().enumerate() {
        let y = 345.0 + idx as f32 * 135.0;
        let p = ease_out_cubic(window(lt, start_t + 0.15, 0.70));
        let bw = (620.0 * (pct / 46.0) * p).max(6.0);
        let pct_val = (pct * p).round() as u32;
        let pct_str = format!("{pct_val}%");
        bars.push(fframes::svgr!(
            <g>
                <text x="940" y={y} font-family={FONT_FAMILY} font-size="38" font-weight="900" fill={WHITE}>{name}</text>
                <text x="1790" y={y} text-anchor="end" font-family={FONT_FAMILY} font-size="44" font-weight="900" fill={col}>{pct_str}</text>
                <rect x="946" y={y + 22.0} width={bw} height="38" rx="10" fill={INK} />
                <rect x="940" y={y + 16.0} width={bw} height="38" rx="10" fill={col} stroke={INK} stroke-width="4" />
            </g>
        ));
    }

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="195" font-family={FONT_FAMILY} font-size="46" font-weight="700" fill={WHITE} opacity={setup_op}>
                "Satu kantor, empat generasi berjalan bareng"
            </text>
            <circle cx="520" cy="585" r={r} fill="none" stroke={INK} stroke-width="96" stroke-opacity="0.35" />
            {arcs}
            <polygon points={center_sh} fill={INK} />
            <polygon points={center_hex} fill={WHITE} stroke={INK} stroke-width="6" />
            <text x="520" y="605" text-anchor="middle" font-family={FONT_FAMILY} font-size="112" font-weight="900" fill={INK}>"4"</text>
            <text x="520" y="650" text-anchor="middle" font-family={FONT_FAMILY} font-size="26" font-weight="900" fill={VIOLET}>"generasi"</text>
            {bars}
        </g>
    )
}

// ============================================================================
// SCENE 5: MASA KERJA TERLAMA (39.056s -> 49.064s, VELVET INK #141414)
// ============================================================================
pub fn render_s5_loyalitas<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    lt: f32,
) -> Svgr<'a> {
    let header = header_strip("Loyalitas · 05", WHITE, MARIGOLD);
    let setup_op = ease_out_cubic(window(lt, 0.15, 0.85));

    // Slow reverent count-up 0 -> 17 (1.25s..3.75s)
    let (cnt, vel, pop) = dramatic_count_val(lt, 1.25, 2.50, 17);
    let cnt_str = cnt.to_string();
    let hero_tf = format!("translate(320 500) scale({pop:.4}) translate(-320 -500)");
    let hero = velocity_slam_text(&cnt_str, 96.0, 580.0, 390, "start", MARIGOLD, ACI_ORANGE, WHITE, vel);

    let squiggle = doodle_squiggle(100.0, 635.0, 520.0, WHITE, window(lt, 3.80, 0.55));

    let badge_node = if lt >= 4.00 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "tahun bersama ACI", 96.0, 685.0, 44, 30.0, 14.0, WHITE, INK);
        let tf = sticker_slap_tf(lt, 4.00, 0.35, 96.0 + sw * 0.5, 685.0 + sh * 0.5, -1.5);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    let name_node = if lt >= 4.45 {
        let (nw, nh, nst) = cutout_sticker(frame, ctx, "[NAMA — WAJIB IZIN]", 96.0, 815.0, 34, 26.0, 12.0, MARIGOLD, INK);
        let tf = sticker_slap_tf(lt, 4.45, 0.35, 96.0 + nw * 0.5, 815.0 + nh * 0.5, 1.2);
        Some(fframes::svgr!(<g transform={tf}>{nst}</g>))
    } else {
        None
    };

    // Gentle fade-in of Hexagon Portrait on the right (3.65s..4.85s)
    let photo_op = ease_out_cubic(window(lt, 3.65, 1.15));
    let photo_node = if lt >= 3.65 {
        Some(fframes::svgr!(
            <g opacity={photo_op}>
                {hex_photo_frame(ctx, "masa-kerja-terlama.jpg", "hex-s5-loyal", 1410.0, 540.0, 315.0, MARIGOLD, 1.0)}
            </g>
        ))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="210" font-family={FONT_FAMILY} font-size="46" font-weight="700" fill={WHITE} opacity={setup_op}>
                "Satu orang, satu loyalitas."
            </text>
            <g transform={hero_tf}>{hero}</g>
            {squiggle}
            {badge_node.unwrap_or_default()}
            {name_node.unwrap_or_default()}
            {photo_node.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// SCENE 6: TRAINING & KEGIATAN (49.064s -> 61.068s, MARIGOLD #FFB800)
// ============================================================================
pub fn render_s6_training<'a>(lt: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let header = header_strip("Training & kegiatan · 06", INK, WHITE);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    // Three sequential dramatic count-ups (so audience reads each clearly!)
    let metrics: [(&str, u32, f32, f32, &str); 3] = [
        ("training", 24, 0.90, 1.35, WHITE),
        ("jam belajar", 68, 2.45, 1.35, ACID_GREEN),
        ("peserta", 410, 4.00, 1.45, CORAL),
    ];
    let mut cards = Vec::with_capacity(3);
    for (idx, &(lbl, target, start_t, dur, acc_col)) in metrics.iter().enumerate() {
        let x = 96.0 + idx as f32 * 585.0;
        let (val, vel, pop) = dramatic_count_val(lt, start_t, dur, target);
        let val_str = val.to_string();
        let fg = if acc_col == CORAL { WHITE } else { INK };
        let sh = if acc_col == CORAL { INK } else { WHITE };
        let tf = format!("translate({cx:.1} 375) scale({pop:.4}) translate(-{cx:.1} -375)", cx = x + 220.0);
        cards.push(fframes::svgr!(
            <g>
                <rect x={x + 12.0} y="252" width="545" height="295" rx="26" fill={INK} />
                <rect x={x} y="240" width="545" height="295" rx="26" fill={acc_col} stroke={WHITE} stroke-width="9" />
                <g transform={tf}>
                    {velocity_slam_text(&val_str, x + 42.0, 440.0, 196, "start", fg, sh, YELLOW, vel)}
                </g>
                <text x={x + 42.0} y="505" font-family={FONT_FAMILY} font-size="38" font-weight="900" fill={fg}>
                    {lbl}
                </text>
            </g>
        ));
    }

    // 3 real training photos in Hexagon Frames at bottom
    let fotos = ["training-1.jpg", "training-2.jpg", "training-3.jpg"];
    let mut hex_fotos = Vec::with_capacity(3);
    for (idx, &fname) in fotos.iter().enumerate() {
        let ft = 5.45 + idx as f32 * 0.28;
        if lt >= ft {
            let p = back_out(window(lt, ft, 0.40), 1.6);
            let cx = 370.0 + idx as f32 * 590.0;
            let cid = format!("hex-s6-tr-{idx}");
            hex_fotos.push(hex_photo_frame(ctx, fname, &cid, cx, 815.0, 195.0, WHITE, p));
        }
    }

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="188" font-family={FONT_FAMILY} font-size="46" font-weight="700" fill={INK} opacity={setup_op}>
                "Kita nggak berhenti belajar tahun ini"
            </text>
            {cards}
            {hex_fotos}
        </g>
    )
}
