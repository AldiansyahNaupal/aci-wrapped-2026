use fframes::{FFramesContext, Frame, Svgr};
use crate::wrapped_fx::{
    ACID_GREEN, ACI_ORANGE, CORAL, FONT_FAMILY, GOLD, INK, MARIGOLD, PINK, VIOLET, WHITE, YELLOW,
    aci_hex_emblem, arch_photo, back_out, circle_photo, cutout_sticker, doodle_squiggle,
    dramatic_count_val, ease_out_cubic, header_strip, polaroid_photo, sticker_slap_tf,
    velocity_slam_text, window,
};

// ============================================================================
// SCENE 1: OPENING (0.0 -> 7.0s, COBALT #1D6BFF, Hex Signature)
// ============================================================================
pub fn render_s1_opening<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    let header = header_strip("ACI · 1 Jan – 31 Des 2026", WHITE, YELLOW);
    let setup_op = ease_out_cubic(window(lt, 0.10, 0.55));

    // "Wrapped" slides from left, "2026" slams from below on beat
    let wp = ease_out_cubic(window(lt, 0.65, 0.45));
    let wx = 96.0 - 220.0 * (1.0 - wp);
    let w_vel = if wp < 1.0 { 1.0 - wp } else { 0.0 };

    let yp = window(lt, 1.55, 0.35);
    let yb = back_out(yp, 1.8);
    let y_vel = if lt >= 1.55 && yp < 1.0 { 1.0 - yp } else { 0.0 };
    let y_node = if lt >= 1.55 {
        let s = 1.45 - 0.45 * yb;
        let tf = format!("translate(360 600) scale({s:.4}) translate(-360 -600)");
        Some(fframes::svgr!(
            <g transform={tf}>{velocity_slam_text("2026", 96.0, 650.0, 245, "start", YELLOW, INK, WHITE, y_vel)}</g>
        ))
    } else {
        None
    };

    let squiggle = doodle_squiggle(100.0, 705.0, 660.0, YELLOW, window(lt, 1.95, 0.40));

    let sticker_node = if lt >= 2.75 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "Kilas balik satu tahun kita", 96.0, 755.0, 38, 28.0, 14.0, ACID_GREEN, INK);
        let tf = sticker_slap_tf(lt, 2.75, 0.28, 96.0 + sw * 0.5, 755.0 + sh * 0.5, -2.0);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    // Scrolling kinetic marquee ribbon at bottom
    let mx = -((lt * 110.0) % 640.0);
    let emb_p = back_out(window(lt, 0.20, 0.65), 1.6);
    let emb_tf = format!("translate(1430 500) scale({emb_p:.4}) translate(-1430 -500)");
    let emblem = aci_hex_emblem(ctx, 1430.0, 500.0, 225.0, lt, true);

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="205" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={WHITE} opacity={setup_op}>
                "Satu tahun penuh cerita di"
            </text>
            <g opacity={wp}>{velocity_slam_text("Wrapped", wx, 430.0, 210, "start", WHITE, INK, YELLOW, w_vel)}</g>
            {y_node.unwrap_or_default()}
            {squiggle}
            {sticker_node.unwrap_or_default()}
            <g transform={emb_tf}>{emblem}</g>
            <rect x="0" y="996" width="1920" height="54" fill={INK} />
            <text x={mx} y="1032" font-family={FONT_FAMILY} font-size="26" font-weight="900" fill={YELLOW} letter-spacing="3">
                "ACI WRAPPED 2026  •  SATU TIM  •  SATU CERITA  •  ACI WRAPPED 2026  •  SATU TIM  •  SATU CERITA  •  ACI WRAPPED 2026  •  SATU TIM  •"
            </text>
        </g>
    )
}

// ============================================================================
// SCENE 2: TOTAL KARYAWAN (7.0 -> 16.0s, CORAL #FF4D2E, Crowd Isotype + Polaroid)
// ============================================================================
pub fn render_s2_karyawan<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    let header = header_strip("Total karyawan · 02", WHITE, YELLOW);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    let (cnt, vel, pop) = dramatic_count_val(lt, 0.85, 2.00, 248);
    let cnt_str = cnt.to_string();
    let hero_tf = format!("translate(380 430) scale({pop:.4}) translate(-380 -430)");
    let hero = velocity_slam_text(&cnt_str, 96.0, 490.0, 330, "start", WHITE, INK, YELLOW, vel);

    let pill_node = if lt >= 2.90 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "orang. satu tim.", 96.0, 535.0, 40, 28.0, 12.0, YELLOW, INK);
        let tf = sticker_slap_tf(lt, 2.90, 0.28, 96.0 + sw * 0.5, 535.0 + sh * 0.5, -2.0);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    // Animated 30-person crowd isotype silhouettes filling up in a wave behind/between
    let mut crowd = Vec::with_capacity(30);
    for i in 0..30 {
        let col = (i % 10) as f32;
        let row = (i / 10) as f32;
        let px = 760.0 + col * 36.0;
        let py = 260.0 + row * 56.0;
        let lit = lt >= (0.90 + i as f32 * 0.055);
        let op = if lit { 0.92 } else { 0.22 };
        let fill = if lit { YELLOW } else { WHITE };
        crowd.push(fframes::svgr!(
            <g opacity={op}>
                <circle cx={px} cy={py} r="9" fill={fill} stroke={INK} stroke-width="2.5" />
                <path d={format!("M{x0:.1} {y1:.1} C{x0:.1} {y0:.1} {x1:.1} {y0:.1} {x1:.1} {y1:.1} Z", x0 = px - 12.0, x1 = px + 12.0, y0 = py + 11.0, y1 = py + 32.0)} fill={fill} stroke={INK} stroke-width="2.5" />
            </g>
        ));
    }

    // 6 division bars animating staggered
    let divs: [(&str, u32, &str); 6] = [
        ("Divisi 1", 96, YELLOW),
        ("Divisi 2", 58, WHITE),
        ("Divisi 3", 42, ACID_GREEN),
        ("Divisi 4", 31, "#00E5FF"),
        ("Divisi 5", 21, PINK),
        ("Divisi 6", 72, MARIGOLD),
    ];
    let mut bars = Vec::with_capacity(6);
    for (idx, &(lbl, val, col)) in divs.iter().enumerate() {
        let y = 665.0 + idx as f32 * 52.0;
        let bt = 3.00 + idx as f32 * 0.14;
        let p = ease_out_cubic(window(lt, bt, 0.65));
        let bw = (420.0 * (val as f32 / 96.0) * p).max(4.0);
        let cv = (val as f32 * p).round() as u32;
        bars.push(fframes::svgr!(
            <g>
                <text x="96" y={y + 26.0} font-family={FONT_FAMILY} font-size="24" font-weight="700" fill={WHITE}>{lbl}</text>
                <rect x="234" y={y + 4.0} width={bw} height="30" rx="8" fill={INK} />
                <rect x="230" y={y} width={bw} height="30" rx="8" fill={col} stroke={INK} stroke-width="3.5" />
                <text x={246.0 + bw} y={y + 25.0} font-family={FONT_FAMILY} font-size="24" font-weight="900" fill={WHITE}>{cv.to_string()}</text>
            </g>
        ));
    }

    // Swaying Polaroid photo on the right (NOT hexagon!)
    let ph_p = back_out(window(lt, 2.95, 0.45), 1.6);
    let photo = if lt >= 2.95 {
        Some(polaroid_photo(ctx, "grup-besar.jpg", "pol-s2-grup", 1450.0, 560.0, 590.0, 540.0, "Keluarga besar ACI 2026", 3.5, lt, ph_p))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="190" font-family={FONT_FAMILY} font-size="44" font-weight="700" fill={WHITE} opacity={setup_op}>
                "Tahun ini, keluarga ACI bertumbuh menjadi"
            </text>
            {crowd}
            <g transform={hero_tf}>{hero}</g>
            {pill_node.unwrap_or_default()}
            {bars}
            {photo.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// SCENE 3: KARYAWAN BARU (16.0 -> 25.0s, ACID_GREEN #1ED760, Polaroids + Pennants)
// ============================================================================
pub fn render_s3_karyawan_baru<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    let header = header_strip("Karyawan baru · 03", INK, WHITE);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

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
    let hero_tf = format!("translate(220 470) scale({pop:.4}) translate(-220 -470)");
    let hero = if lt >= 0.85 {
        Some(fframes::svgr!(<g transform={hero_tf}>{velocity_slam_text(&step_val.to_string(), 96.0, 560.0, 390, "start", INK, WHITE, YELLOW, vel)}</g>))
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

    let p1 = back_out(window(lt, 2.55, 0.42), 1.6);
    let p2 = back_out(window(lt, 2.95, 0.42), 1.6);
    let ph1 = if lt >= 2.55 {
        Some(polaroid_photo(ctx, "onboarding-1.jpg", "pol-s3-1", 1250.0, 390.0, 420.0, 390.0, "Welcome!", -5.0, lt, p1))
    } else {
        None
    };
    let ph2 = if lt >= 2.95 {
        Some(polaroid_photo(ctx, "onboarding-2.jpg", "pol-s3-2", 1560.0, 680.0, 420.0, 390.0, "Onboarding 2026", 4.5, lt + 1.2, p2))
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
// SCENE 4: GENERASI (25.0 -> 35.0s, VIOLET #8B3DFF, Spinning Donut + Equalizer)
// ============================================================================
pub fn render_s4_generasi<'a>(lt: f32) -> Svgr<'a> {
    let header = header_strip("Generasi · 04", WHITE, YELLOW);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    let segs: [(&str, f32, &str, f32); 4] = [
        ("Gen Z", 46.0, YELLOW, 0.90),
        ("Milenial", 38.0, ACID_GREEN, 1.55),
        ("Gen X", 13.0, CORAL, 2.20),
        ("Boomer", 3.0, WHITE, 2.75),
    ];
    let r = 230.0_f32;
    let circ = 2.0 * std::f32::consts::PI * r;
    let spin = lt * 8.0; // Continuous subtle rotation!
    let mut arcs = Vec::with_capacity(4);
    let mut cum_pct = 0.0_f32;
    for &(_, pct, col, start_t) in &segs {
        let p = ease_out_cubic(window(lt, start_t, 0.65));
        let seg_len = (pct / 100.0) * circ * p;
        let rot = -90.0 + (cum_pct / 100.0) * 360.0 + spin;
        if seg_len > 1.0 {
            arcs.push(fframes::svgr!(
                <circle cx="520" cy="585" r={r} fill="none" stroke={col} stroke-width="88" stroke-dasharray={format!("{seg_len:.1} {circ:.1}")} transform={format!("rotate({rot:.2} 520 585)")} />
            ));
        }
        cum_pct += pct;
    }

    // Equalizer wave bars under title
    let mut eq = Vec::with_capacity(14);
    for i in 0..14 {
        let h = 14.0 + ((lt * 5.0 + i as f32 * 0.7).sin() * 0.5 + 0.5) * 36.0;
        let x = 940.0 + i as f32 * 26.0;
        eq.push(fframes::svgr!(<rect x={x} y={260.0 - h} width="14" height={h} rx="7" fill={YELLOW} opacity="0.85" />));
    }

    let mut bars = Vec::with_capacity(4);
    for (idx, &(name, pct, col, start_t)) in segs.iter().enumerate() {
        let y = 345.0 + idx as f32 * 135.0;
        let p = ease_out_cubic(window(lt, start_t + 0.15, 0.70));
        let bw = (620.0 * (pct / 46.0) * p).max(6.0);
        let pct_val = (pct * p).round() as u32;
        bars.push(fframes::svgr!(
            <g>
                <text x="940" y={y} font-family={FONT_FAMILY} font-size="38" font-weight="900" fill={WHITE}>{name}</text>
                <text x="1790" y={y} text-anchor="end" font-family={FONT_FAMILY} font-size="44" font-weight="900" fill={col}>{format!("{pct_val}%")}</text>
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
            <circle cx="520" cy="585" r="142" fill={WHITE} stroke={INK} stroke-width="8" />
            <text x="520" y="605" text-anchor="middle" font-family={FONT_FAMILY} font-size="112" font-weight="900" fill={INK}>"4"</text>
            <text x="520" y="650" text-anchor="middle" font-family={FONT_FAMILY} font-size="26" font-weight="900" fill={VIOLET}>"generasi"</text>
            {eq}
            {bars}
        </g>
    )
}

// ============================================================================
// SCENE 5: MASA KERJA TERLAMA (35.0 -> 44.0s, INK #121212, Timeline Ruler + Circle Halo)
// ============================================================================
pub fn render_s5_loyalitas<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    let header = header_strip("Loyalitas · 05", WHITE, MARIGOLD);
    let setup_op = ease_out_cubic(window(lt, 0.15, 0.85));

    let (cnt, vel, pop) = dramatic_count_val(lt, 1.15, 2.35, 17);
    let hero_tf = format!("translate(320 480) scale({pop:.4}) translate(-320 -480)");
    let hero = velocity_slam_text(&cnt.to_string(), 96.0, 560.0, 370, "start", MARIGOLD, ACI_ORANGE, WHITE, vel);

    // Animated timeline ruler 2009 -> 2026 drawing across
    let rp = ease_out_cubic(window(lt, 1.15, 2.35));
    let line_w = (720.0 * rp).max(4.0);
    let yr_curr = 2009 + (17.0 * rp).round() as u32;

    let badge_node = if lt >= 3.60 {
        let (sw, sh, st) = cutout_sticker(frame, ctx, "tahun bersama ACI", 96.0, 690.0, 40, 28.0, 14.0, WHITE, INK);
        let tf = sticker_slap_tf(lt, 3.60, 0.35, 96.0 + sw * 0.5, 690.0 + sh * 0.5, -1.5);
        Some(fframes::svgr!(<g transform={tf}>{st}</g>))
    } else {
        None
    };

    let name_node = if lt >= 4.05 {
        let (nw, nh, nst) = cutout_sticker(frame, ctx, "[NAMA — WAJIB IZIN]", 96.0, 815.0, 34, 26.0, 12.0, MARIGOLD, INK);
        let tf = sticker_slap_tf(lt, 4.05, 0.35, 96.0 + nw * 0.5, 815.0 + nh * 0.5, 1.2);
        Some(fframes::svgr!(<g transform={tf}>{nst}</g>))
    } else {
        None
    };

    let photo_op = ease_out_cubic(window(lt, 3.30, 1.05));
    let photo_node = if lt >= 3.30 {
        Some(fframes::svgr!(
            <g opacity={photo_op}>{circle_photo(ctx, "masa-kerja-terlama.jpg", "circ-s5", 1420.0, 535.0, 295.0, MARIGOLD, lt)}</g>
        ))
    } else {
        None
    };

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="205" font-family={FONT_FAMILY} font-size="46" font-weight="700" fill={WHITE} opacity={setup_op}>
                "Satu orang, satu loyalitas."
            </text>
            <g transform={hero_tf}>{hero}</g>
            <text x="96" y="618" font-family={FONT_FAMILY} font-size="28" font-weight="900" fill={WHITE}>"2009"</text>
            <rect x="192" y="605" width={line_w} height="8" rx="4" fill={MARIGOLD} />
            <circle cx={192.0 + line_w} cy="609" r="14" fill={WHITE} stroke={MARIGOLD} stroke-width="5" />
            <text x={218.0 + line_w} y="618" font-family={FONT_FAMILY} font-size="28" font-weight="900" fill={MARIGOLD}>{yr_curr.to_string()}</text>
            {badge_node.unwrap_or_default()}
            {name_node.unwrap_or_default()}
            {photo_node.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// SCENE 6: PURNA BAKTI / KARYAWAN PENSIUN (44.0 -> 53.0s, BURGUNDY #52152E, Arch Portrait)
// ============================================================================
pub fn render_s6_pensiun<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, lt: f32) -> Svgr<'a> {
    let header = header_strip("Purna bakti · 06", WHITE, GOLD);
    let setup_op = ease_out_cubic(window(lt, 0.15, 0.85));

    let tp = ease_out_cubic(window(lt, 1.05, 0.65));
    let ty = 430.0 + 40.0 * (1.0 - tp);

    let name_node = if lt >= 2.35 {
        let (nw, nh, nst) = cutout_sticker(frame, ctx, "[NAMA KARYAWAN PENSIUN — DUMMY]", 96.0, 560.0, 32, 26.0, 14.0, GOLD, INK);
        let tf = sticker_slap_tf(lt, 2.35, 0.35, 96.0 + nw * 0.5, 560.0 + sh_offset(nh), -1.2);
        Some(fframes::svgr!(<g transform={tf}>{nst}</g>))
    } else {
        None
    };

    let quote_op = ease_out_cubic(window(lt, 3.15, 0.75));
    let ph_op = ease_out_cubic(window(lt, 1.45, 0.90));

    // Gentle rising warm golden light motes (NOT emoticons!)
    let mut motes = Vec::with_capacity(14);
    for i in 0..14 {
        let phase = (lt * (0.16 + (i % 4) as f32 * 0.04) + i as f32 * 0.17).fract();
        let mx = 1050.0 + (i as f32 * 57.0) % 760.0 + (lt * 1.2 + i as f32).sin() * 14.0;
        let my = 960.0 - phase * 760.0;
        let op = (1.0 - (phase - 0.5).abs() * 2.0).clamp(0.0, 1.0) * 0.55;
        motes.push(fframes::svgr!(<circle cx={mx} cy={my} r={4.0 + (i % 3) as f32 * 2.5} fill={GOLD} opacity={op} />));
    }

    fframes::svgr!(
        <g>
            {header}
            {motes}
            <text x="96" y="210" font-family={FONT_FAMILY} font-size="42" font-weight="700" fill={GOLD} opacity={setup_op}>
                "Terima kasih atas pengabdiannya"
            </text>
            <g opacity={tp}>
                {velocity_slam_text("Purna Bakti", 96.0, ty, 138, "start", WHITE, INK, GOLD, 0.0)}
                <text x="96" y={ty + 78.0} font-family={FONT_FAMILY} font-size="56" font-weight="900" fill={GOLD}>
                    "2026"
                </text>
            </g>
            {name_node.unwrap_or_default()}
            <text x="96" y="750" font-family={FONT_FAMILY} font-size="36" font-weight="700" fill={WHITE} opacity={quote_op}>
                "Jejak dedikasi yang selalu jadi"
            </text>
            <text x="96" y="802" font-family={FONT_FAMILY} font-size="36" font-weight="700" fill={WHITE} opacity={quote_op}>
                "bagian dari keluarga besar ACI."
            </text>
            <g opacity={ph_op}>
                {arch_photo(ctx, "top-learner.jpg", "arch-s6-pensiun", 1180.0, 210.0, 560.0, 710.0, GOLD, lt)}
            </g>
        </g>
    )
}

fn sh_offset(h: f32) -> f32 {
    h * 0.5
}

// ============================================================================
// SCENE 7: TRAINING & KEGIATAN (53.0 -> 63.0s, MARIGOLD #FFB800, Meters + Filmstrip)
// ============================================================================
pub fn render_s7_training<'a>(lt: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let header = header_strip("Training & kegiatan · 07", INK, WHITE);
    let setup_op = ease_out_cubic(window(lt, 0.05, 0.50));

    let metrics: [(&str, u32, f32, f32, &str, f32); 3] = [
        ("training", 24, 0.85, 1.30, WHITE, 0.55),
        ("jam belajar", 68, 2.30, 1.30, ACID_GREEN, 0.78),
        ("peserta", 410, 3.75, 1.40, CORAL, 0.96),
    ];
    let mut cards = Vec::with_capacity(3);
    for (idx, &(lbl, target, start_t, dur, acc_col, fill_ratio)) in metrics.iter().enumerate() {
        let x = 96.0 + idx as f32 * 585.0;
        let (val, vel, pop) = dramatic_count_val(lt, start_t, dur, target);
        let p = ease_out_cubic(window(lt, start_t, dur));
        let bar_h = (220.0 * fill_ratio * p).max(6.0);
        let fg = if acc_col == CORAL { WHITE } else { INK };
        let sh = if acc_col == CORAL { INK } else { WHITE };
        let tf = format!("translate({cx:.1} 375) scale({pop:.4}) translate(-{cx:.1} -375)", cx = x + 220.0);
        cards.push(fframes::svgr!(
            <g>
                <rect x={x + 12.0} y="242" width="545" height="295" rx="26" fill={INK} />
                <rect x={x} y="230" width="545" height="295" rx="26" fill={acc_col} stroke={WHITE} stroke-width="9" />
                // Vertical live meter bar inside card right
                <rect x={x + 485.0} y="265" width="28" height="220" rx="10" fill={INK} fill-opacity="0.20" />
                <rect x={x + 485.0} y={485.0 - bar_h} width="28" height={bar_h} rx="10" fill={INK} />
                <g transform={tf}>
                    {velocity_slam_text(&val.to_string(), x + 38.0, 428.0, 190, "start", fg, sh, YELLOW, vel)}
                </g>
                <text x={x + 38.0} y="492" font-family={FONT_FAMILY} font-size="36" font-weight="900" fill={fg}>
                    {lbl}
                </text>
            </g>
        ));
    }

    // Gliding Polaroid strip at bottom
    let fotos = ["training-1.jpg", "training-2.jpg", "training-3.jpg"];
    let mut pols = Vec::with_capacity(3);
    for (idx, &fname) in fotos.iter().enumerate() {
        let ft = 5.15 + idx as f32 * 0.25;
        if lt >= ft {
            let p = back_out(window(lt, ft, 0.40), 1.6);
            let cx = 370.0 + idx as f32 * 590.0;
            let tilt = if idx % 2 == 0 { -2.8 } else { 2.8 };
            let cid = format!("pol-s7-{idx}");
            pols.push(polaroid_photo(ctx, fname, &cid, cx, 800.0, 420.0, 350.0, "Belajar bareng", tilt, lt + idx as f32, p));
        }
    }

    fframes::svgr!(
        <g>
            {header}
            <text x="96" y="182" font-family={FONT_FAMILY} font-size="46" font-weight="700" fill={INK} opacity={setup_op}>
                "Kita nggak berhenti belajar tahun ini"
            </text>
            {cards}
            {pols}
        </g>
    )
}
