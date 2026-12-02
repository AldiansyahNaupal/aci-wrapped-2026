use fframes::{FFramesContext, Frame, Svgr};
use crate::camera3d::{Camera3D, Vec3, project_floor_grid, project_prism, pts_str};
use crate::hud::{FONT_FAMILY, extruded_text_3d, fit_font_size, format_id, glass_card, measure_w};
use crate::physics::{back_out, ease_out_cubic, gravity_bounce_y, window};

pub fn render_world<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    cam: &Camera3D,
    t: f32,
    stage_f: f32,
    beat_pulse: f32,
) -> Svgr<'a> {
    let mut layers = Vec::new();

    // Station 1: Aqua Chamber (X = 0)
    let a0 = (1.0 - (stage_f - 0.0).abs() * 1.15).clamp(0.0, 1.0);
    if a0 > 0.01 {
        let pan0 = (0.0 - stage_f) * 1400.0;
        layers.push(render_station_galon(frame, ctx, cam, t, beat_pulse, a0, pan0));
    }

    // Station 2: Roastery Vault (X = 26)
    let a1 = (1.0 - (stage_f - 1.0).abs() * 1.15).clamp(0.0, 1.0);
    if a1 > 0.01 {
        let pan1 = (1.0 - stage_f) * 1400.0;
        layers.push(render_station_kopi(frame, ctx, cam, t, beat_pulse, a1, pan1));
    }

    // Station 3: Kinetic Command Floor (X = 52)
    let a2 = (1.0 - (stage_f - 2.0).abs() * 1.15).clamp(0.0, 1.0);
    if a2 > 0.01 {
        layers.push(render_station_meeting(frame, ctx, cam, t, beat_pulse, a2));
    }

    // Station 4: The Punchline Monolith (X = 78)
    let a3 = (1.0 - (stage_f - 3.0).abs() * 1.15).clamp(0.0, 1.0);
    if a3 > 0.01 {
        layers.push(render_station_frasa(frame, ctx, cam, t, beat_pulse, a3));
    }

    fframes::svgr!(<g>{layers}</g>)
}

// ============================================================================
// STATION 1: AQUA CHAMBER — GALON 593 = 11.267 LITER (0.0s .. 3.7s)
// ============================================================================
fn render_station_galon<'a>(
    _frame: &mut Frame,
    _ctx: &FFramesContext<'a, '_>,
    cam: &Camera3D,
    t: f32,
    beat_pulse: f32,
    alpha: f32,
    hud_pan_x: f32,
) -> Svgr<'a> {
    let grid = project_floor_grid(cam, 0.0, "#38BDF8", beat_pulse, alpha);

    // 3D faceted glass galon vessel centered at (-2.8, 0..4.6, 0.0)
    let vx = -2.75_f32;
    let vz = 0.0_f32;
    let rad = 1.28_f32;
    let neck_rad = 0.44_f32;
    let sides = 14usize;
    let rot_y = t * 0.45;

    let fill_p = window(t, 0.15, 1.25);
    let liq_h = 0.08 + 3.45 * ease_out_cubic(fill_p);

    let mut vessel_parts: Vec<Svgr<'a>> = Vec::new();

    // Glowing floor ring under vessel
    let mut ring_pts = Vec::with_capacity(sides);
    for i in 0..sides {
        let ang = (i as f32 / sides as f32) * std::f32::consts::TAU + rot_y;
        if let Some((sx, sy, _)) = cam.project(Vec3::new(vx + ang.cos() * (rad + 0.45), 0.02, vz + ang.sin() * (rad + 0.45))) {
            ring_pts.push((sx, sy));
        }
    }
    if ring_pts.len() >= 3 {
        let rp = pts_str(&ring_pts);
        vessel_parts.push(fframes::svgr!(
            <polygon points={rp} fill="#22D3EE" fill-opacity={0.14 * alpha} stroke="#38BDF8" stroke-width="2.5" stroke-opacity={0.75 * alpha} />
        ));
    }

    // Back & front faceted liquid + glass cylinder walls
    let mut facet_list: Vec<(f32, Svgr<'a>)> = Vec::new();
    for i in 0..sides {
        let a0 = (i as f32 / sides as f32) * std::f32::consts::TAU + rot_y;
        let a1 = ((i + 1) as f32 / sides as f32) * std::f32::consts::TAU + rot_y;
        let amid = (a0 + a1) * 0.5;
        let nx = amid.cos();
        let nz = amid.sin();

        // Outer glass facet (y = 0.0..3.75)
        let p0 = Vec3::new(vx + a0.cos() * rad, 0.0, vz + a0.sin() * rad);
        let p1 = Vec3::new(vx + a1.cos() * rad, 0.0, vz + a1.sin() * rad);
        let p2 = Vec3::new(vx + a1.cos() * rad, 3.75, vz + a1.sin() * rad);
        let p3 = Vec3::new(vx + a0.cos() * rad, 3.75, vz + a0.sin() * rad);

        // Shoulder taper (y = 3.75..4.35)
        let s2 = Vec3::new(vx + a1.cos() * neck_rad, 4.35, vz + a1.sin() * neck_rad);
        let s3 = Vec3::new(vx + a0.cos() * neck_rad, 4.35, vz + a0.sin() * neck_rad);

        if let (Some((x0, y0, z0)), Some((x1, y1, z1)), Some((x2, y2, _)), Some((x3, y3, _)), Some((sx2, sy2, _)), Some((sx3, sy3, _))) = (
            cam.project(p0),
            cam.project(p1),
            cam.project(p2),
            cam.project(p3),
            cam.project(s2),
            cam.project(s3),
        ) {
            let depth = (z0 + z1) * 0.5;
            let light = (nx * 0.5 + nz * 0.85).clamp(-1.0, 1.0);
            let spec = if light > 0.65 { 0.34 } else { 0.12 };
            let body_pts = pts_str(&[(x0, y0), (x1, y1), (x2, y2), (x3, y3)]);
            let sh_pts = pts_str(&[(x3, y3), (x2, y2), (sx2, sy2), (sx3, sy3)]);

            // Liquid facet inside glass (slightly inset radius)
            let lr = rad * 0.92;
            let lp0 = Vec3::new(vx + a0.cos() * lr, 0.04, vz + a0.sin() * lr);
            let lp1 = Vec3::new(vx + a1.cos() * lr, 0.04, vz + a1.sin() * lr);
            let lp2 = Vec3::new(vx + a1.cos() * lr, liq_h, vz + a1.sin() * lr);
            let lp3 = Vec3::new(vx + a0.cos() * lr, liq_h, vz + a0.sin() * lr);
            let liq_svgr = if let (Some((lx0, ly0, _)), Some((lx1, ly1, _)), Some((lx2, ly2, _)), Some((lx3, ly3, _))) = (
                cam.project(lp0),
                cam.project(lp1),
                cam.project(lp2),
                cam.project(lp3),
            ) {
                let l_pts = pts_str(&[(lx0, ly0), (lx1, ly1), (lx2, ly2), (lx3, ly3)]);
                let l_col = if light > 0.2 { "#1ED760" } else { "#0EA5E9" };
                let l_op = if nz > 0.0 { 0.66 } else { 0.40 } * alpha;
                fframes::svgr!(<polygon points={l_pts} fill={l_col} fill-opacity={l_op} />)
            } else {
                Svgr::empty()
            };

            facet_list.push((
                depth,
                fframes::svgr!(
                    <g>
                        {liq_svgr}
                        <polygon points={body_pts} fill="#E0F7FF" fill-opacity={spec * alpha} stroke="#7DD3FC" stroke-width="1.4" stroke-opacity={0.55 * alpha} stroke-linejoin="round" />
                        <polygon points={sh_pts} fill="#E0F7FF" fill-opacity={(spec + 0.06) * alpha} stroke="#7DD3FC" stroke-width="1.4" stroke-opacity={0.55 * alpha} stroke-linejoin="round" />
                    </g>
                ),
            ));
        }
    }
    facet_list.sort_by(|a, b| b.0.total_cmp(&a.0));
    vessel_parts.extend(facet_list.into_iter().map(|(_, g)| g));

    // Luminous top meniscus ellipse of rising water
    let mut men_pts = Vec::with_capacity(sides);
    for i in 0..sides {
        let ang = (i as f32 / sides as f32) * std::f32::consts::TAU + rot_y;
        let wobble = (ang * 3.0 + t * 5.0).sin() * 0.03;
        if let Some((sx, sy, _)) = cam.project(Vec3::new(vx + ang.cos() * rad * 0.91, liq_h + wobble, vz + ang.sin() * rad * 0.91)) {
            men_pts.push((sx, sy));
        }
    }
    if men_pts.len() >= 3 {
        let mp = pts_str(&men_pts);
        vessel_parts.push(fframes::svgr!(
            <polygon points={mp} fill="#6EE7B7" fill-opacity={0.78 * alpha} stroke="#FFFFFF" stroke-width="2" stroke-opacity={0.85 * alpha} />
        ));
    }

    // 3D Luminous Coral Cap on top
    if let Some((_, cap)) = project_prism(
        cam,
        vx,
        4.35,
        vz,
        0.96,
        0.52,
        0.96,
        "#FF8A65",
        "#FF6437",
        "#C23B1B",
        "#FFFFFF",
        alpha,
    ) {
        vessel_parts.push(cap);
    }

    // Right-side Frosted Glass Telemetry HUD
    let count_p = window(t, 0.15, 1.25);
    let count_val = (593.0 * count_p).round() as u32;
    let count_str = count_val.to_string();

    let conv_p = window(t, 1.45, 0.35);
    let conv_b = back_out(conv_p, 1.7);
    let conv_op = (conv_p * 1.4).clamp(0.0, 1.0) * alpha;
    let conv_y = 700.0 + 28.0 * (1.0 - conv_b);

    let card_bg = glass_card(840.0, 195.0, 960.0, 660.0, 28.0, "#38BDF8", alpha * 0.92);
    let hero_dx = (cam.pos.x - (-0.35)) * -6.0 - 2.6;
    let hero_dy = (cam.pos.y - 2.35) * 6.0 + 3.0;
    let hero_3d = extruded_text_3d(
        &count_str,
        910.0,
        595.0,
        248,
        "start",
        "#FFFFFF",
        "#38BDF8",
        "#0C4A6E",
        hero_dx,
        hero_dy,
        7,
        alpha,
    );

    let conv_pill = if t >= 1.45 {
        let pill_bg = glass_card(910.0, conv_y, 580.0, 94.0, 18.0, "#22D3EE", conv_op);
        Some(fframes::svgr!(
            <g opacity={conv_op}>
                {pill_bg}
                <text x="950" y={conv_y + 64.0} font-family={FONT_FAMILY} font-size="52" font-weight="900" fill="#6EE7B7">
                    "= 11.267 LITER"
                </text>
            </g>
        ))
    } else {
        None
    };

    fframes::svgr!(
        <g opacity={alpha}>
            {grid}
            {vessel_parts}
            <g transform={format!("translate({hud_pan_x:.1} 0)")}>
                {card_bg}
                <text x="910" y="268" font-family={FONT_FAMILY} font-size="28" font-weight="700" fill="#7DD3FC" letter-spacing="3">
                    "01 / 04  ·  THINGS YOU DIDN'T KNOW"
                </text>
                <text x="910" y="330" font-family={FONT_FAMILY} font-size="44" font-weight="900" fill="#FFC864">
                    "GALON HABIS"
                </text>
                {hero_3d}
                {conv_pill.unwrap_or_default()}
            </g>
        </g>
    )
}

// ============================================================================
// STATION 2: ROASTERY VAULT — KOPI 24 KG • ± 2.300 CANGKIR (4.0s .. 7.7s)
// ============================================================================
fn render_station_kopi<'a>(
    _frame: &mut Frame,
    _ctx: &FFramesContext<'a, '_>,
    cam: &Camera3D,
    t: f32,
    beat_pulse: f32,
    alpha: f32,
    hud_pan_x: f32,
) -> Svgr<'a> {
    let grid = project_floor_grid(cam, 26.0, "#F59E0B", beat_pulse, alpha);

    // 23 volumetric 3D cups on a 3D terrace (X = 19.8..25.6, Z = -1.6..1.6)
    let mut cup_items: Vec<(f32, Svgr<'a>)> = Vec::new();
    for idx in 0..23 {
        let col = (idx % 8) as f32;
        let row = (idx / 8) as f32;
        let cx = 19.9 + col * 0.84;
        let cz = -1.35 + row * 1.25;
        let drop_at = 4.10 + idx as f32 * 0.045;
        let y_bounce = if t < drop_at {
            3.6
        } else {
            gravity_bounce_y(t - drop_at, 3.6, 26.0, 0.38)
        };

        let cup_w = 0.56_f32;
        let cup_h = 0.62_f32;
        if let Some((depth, cup_prism)) = project_prism(
            cam,
            cx,
            y_bounce,
            cz,
            cup_w,
            cup_h,
            cup_w,
            "#FFE082", // Golden crema top
            "#F59E0B", // Amber cup body
            "#B45309", // Shaded side
            "#FFFBEB",
            alpha,
        ) {
            // Curved handle + rising steam ribbon when landed
            let steam = if y_bounce < 0.05 {
                if let Some((sx, sy, _)) = cam.project(Vec3::new(cx, y_bounce + cup_h + 0.08, cz)) {
                    let sway = (t * 3.5 + idx as f32).sin() * 7.0;
                    fframes::svgr!(
                        <path d={format!("M{sx:.1} {sy:.1} Q{mx:.1} {my:.1} {tx:.1} {ty:.1}", mx = sx + sway, my = sy - 26.0, tx = sx - sway * 0.5, ty = sy - 54.0)} fill="none" stroke="#FDE68A" stroke-width="2.2" stroke-linecap="round" stroke-opacity={0.45 * alpha} />
                    )
                } else {
                    Svgr::empty()
                }
            } else {
                Svgr::empty()
            };
            cup_items.push((depth, fframes::svgr!(<g>{cup_prism}{steam}</g>)));
        }
    }
    cup_items.sort_by(|a, b| b.0.total_cmp(&a.0));
    let cups_svgr: Vec<Svgr<'a>> = cup_items.into_iter().map(|(_, g)| g).collect();

    // Right-side Frosted Glass HUD
    let hero_p = window(t, 4.95, 0.45);
    let hero_op = (hero_p * 1.3).clamp(0.0, 1.0) * alpha;
    let hero_dx = (cam.pos.x - 26.0) * -6.0 - 2.6;
    let hero_dy = (cam.pos.y - 3.85) * 6.0 + 3.0;
    let hero_3d = extruded_text_3d(
        "24 KG",
        1030.0,
        585.0,
        210,
        "start",
        "#FFC864",
        "#EA580C",
        "#7C2D12",
        hero_dx,
        hero_dy,
        7,
        hero_op,
    );

    let conv_p = window(t, 5.45, 0.35);
    let conv_b = back_out(conv_p, 1.7);
    let conv_op = (conv_p * 1.4).clamp(0.0, 1.0) * alpha;
    let conv_y = 675.0 + 24.0 * (1.0 - conv_b);
    let conv_pill = if t >= 5.45 {
        let pill_bg = glass_card(1030.0, conv_y, 640.0, 94.0, 18.0, "#FFC864", conv_op);
        Some(fframes::svgr!(
            <g opacity={conv_op}>
                {pill_bg}
                <text x="1070" y={conv_y + 64.0} font-family={FONT_FAMILY} font-size="48" font-weight="900" fill="#FFFBEB">
                    "• ± 2.300 CANGKIR"
                </text>
            </g>
        ))
    } else {
        None
    };

    let card_bg = glass_card(960.0, 210.0, 860.0, 630.0, 28.0, "#F59E0B", alpha * 0.92);

    fframes::svgr!(
        <g opacity={alpha}>
            {grid}
            {cups_svgr}
            <g transform={format!("translate({hud_pan_x:.1} 0)")}>
                {card_bg}
                <text x="1030" y="282" font-family={FONT_FAMILY} font-size="28" font-weight="700" fill="#FDE68A" letter-spacing="3">
                    "02 / 04  ·  THINGS YOU DIDN'T KNOW"
                </text>
                <text x="1030" y="348" font-family={FONT_FAMILY} font-size="44" font-weight="900" fill="#FF6437">
                    "KOPI HABIS"
                </text>
                {hero_3d}
                {conv_pill.unwrap_or_default()}
            </g>
        </g>
    )
}

// ============================================================================
// STATION 3: KINETIC COMMAND FLOOR — MEETING ROOMS (8.0s .. 11.7s)
// ============================================================================
fn render_station_meeting<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    cam: &Camera3D,
    t: f32,
    beat_pulse: f32,
    alpha: f32,
) -> Svgr<'a> {
    let grid = project_floor_grid(cam, 52.0, "#1ED760", beat_pulse, alpha);

    // 5 rooms from data.json
    // (name, booking, top_col, front_col, side_col, is_resilient)
    let rooms: [(&str, u32, &str, &str, &str, bool); 5] = [
        ("Collaboration", 333, "#FFE082", "#FFC864", "#B45309", false),
        ("Genuine", 239, "#FF8A65", "#FF6437", "#9A3412", false),
        ("Vision", 193, "#C4B5FD", "#A056FF", "#5B21B6", false),
        ("Resilient", 76, "#F9A8D4", "#EB5C8E", "#9D174D", true),
        ("Agile", 65, "#FFFFFF", "#CBD5E1", "#64748B", false),
    ];

    let mut towers: Vec<(f32, Svgr<'a>)> = Vec::new();
    for (idx, &(name, booking, top_c, front_c, side_c, is_resilient)) in rooms.iter().enumerate() {
        let tx = 46.2 + idx as f32 * 1.72;
        let tz = -0.3 + (idx as f32 - 2.0).abs() * 0.25;
        let bt = 8.15 + idx as f32 * 0.14;
        let p = ease_out_cubic(window(t, bt, 0.85));
        let target_h = 0.95 + (booking as f32 / 333.0) * 3.55;
        let h = (target_h * p).max(0.06);
        let count_val = (booking as f32 * p).round() as u32;
        let count_str = count_val.to_string();

        if let Some((depth, prism)) = project_prism(
            cam,
            tx,
            0.0,
            tz,
            1.08,
            h,
            1.08,
            top_c,
            front_c,
            side_c,
            "#FFFFFF",
            alpha * 0.92,
        ) {
            let label_top = if let Some((sx, sy, _)) = cam.project(Vec3::new(tx, h + 0.35, tz)) {
                fframes::svgr!(
                    <g opacity={alpha}>
                        <text x={sx} y={sy} text-anchor="middle" font-family={FONT_FAMILY} font-size="38" font-weight="900" fill="#FFFFFF">
                            {count_str}
                        </text>
                    </g>
                )
            } else {
                Svgr::empty()
            };

            let label_bot = if let Some((bx, by, _)) = cam.project(Vec3::new(tx, -0.32, tz + 0.72)) {
                fframes::svgr!(
                    <text x={bx} y={by} text-anchor="middle" font-family={FONT_FAMILY} font-size="26" font-weight="700" fill="#E2E8F0" opacity={alpha}>
                        {name}
                    </text>
                )
            } else {
                Svgr::empty()
            };

            let beacon = if is_resilient && t >= 9.35 {
                let sp = window(t, 9.35, 0.30);
                let sb = back_out(sp, 1.8);
                if let (Some((ax, ay, _)), Some((rx, ry, _))) = (
                    cam.project(Vec3::new(tx, h + 0.55, tz)),
                    cam.project(Vec3::new(tx + 0.85, h + 1.50, tz)),
                ) {
                    let bw = 420.0;
                    let bh = 62.0;
                    let bx = rx - bw * 0.5;
                    let by = ry - bh - 12.0 * sb;
                    let pill = glass_card(bx, by, bw, bh, 14.0, "#FFC864", sp * alpha);
                    fframes::svgr!(
                        <g opacity={sp * alpha}>
                            <line x1={ax} y1={ay} x2={ax} y2={by + bh} stroke="#FFC864" stroke-width="2" stroke-dasharray="4 4" />
                            {pill}
                            <text x={rx} y={by + 40.0} text-anchor="middle" font-family={FONT_FAMILY} font-size="22" font-weight="900" fill="#FFC864">
                                "MARATON · 5 JAM 53 MENIT / RAPAT"
                            </text>
                        </g>
                    )
                } else {
                    Svgr::empty()
                }
            } else {
                Svgr::empty()
            };

            towers.push((depth, fframes::svgr!(<g>{prism}{label_top}{label_bot}{beacon}</g>)));
        }
    }
    towers.sort_by(|a, b| b.0.total_cmp(&a.0));
    let towers_svgr: Vec<Svgr<'a>> = towers.into_iter().map(|(_, g)| g).collect();

    // Right-side 3D Orbital Clock & 2.003 JAM / 906 BOOKING HUD
    let jam_p = ease_out_cubic(window(t, 8.20, 1.45));
    let jam_val = (2003.0 * jam_p).round() as u32;
    let jam_str = format_id(jam_val);
    let clock_p = 1.0 - (1.0 - window(t, 8.20, 1.45)).powi(2);
    let min_rot = if t < 9.65 {
        1440.0 * clock_p
    } else {
        1440.0 + 180.0 * window(t, 9.65, 2.2)
    };
    let hour_rot = 210.0 * clock_p;

    let clock_card = glass_card(1360.0, 175.0, 460.0, 610.0, 28.0, "#1ED760", alpha * 0.92);
    let jam_3d = extruded_text_3d(
        &jam_str,
        1590.0,
        635.0,
        118,
        "middle",
        "#FFFFFF",
        "#1ED760",
        "#064E3B",
        -2.2,
        2.6,
        5,
        alpha,
    );

    // Bottom conversion banner
    let conv_text = "2.003 JAM = 83 HARI RAPAT TANPA HENTI = 250 HARI KERJA";
    let conv_p = window(t, 9.85, 0.35);
    let conv_op = (conv_p * 1.4).clamp(0.0, 1.0) * alpha;
    let conv_banner = if t >= 9.85 {
        let fit_sz = fit_font_size(frame, ctx, conv_text, 34, 24, 900, 1660.0);
        let tw = measure_w(frame, ctx, conv_text, fit_sz, 900);
        let bw = (tw + 80.0).min(1728.0);
        let bx = 960.0 - bw * 0.5;
        let bg = glass_card(bx, 892.0, bw, 88.0, 18.0, "#FFC864", conv_op);
        Some(fframes::svgr!(
            <g opacity={conv_op}>
                {bg}
                <text x="960" y="948" text-anchor="middle" font-family={FONT_FAMILY} font-size={fit_sz} font-weight="900" fill="#FFC864">
                    {conv_text}
                </text>
            </g>
        ))
    } else {
        None
    };

    fframes::svgr!(
        <g opacity={alpha}>
            {grid}
            {towers_svgr}
            <text x="96" y="108" font-family={FONT_FAMILY} font-size="28" font-weight="700" fill="#6EE7B7" letter-spacing="3">
                "03 / 04  ·  THINGS YOU DIDN'T KNOW"
            </text>
            {clock_card}
            <g transform="translate(1590 365)">
                <circle cx="0" cy="0" r="126" fill="#06141B" fill-opacity="0.7" stroke="#1ED760" stroke-width="3.5" />
                <circle cx="0" cy="0" r="102" fill="none" stroke="#6EE7B7" stroke-width="2" stroke-dasharray="8 12" />
                <g transform={format!("rotate({hour_rot:.2})")}>
                    <line x1="0" y1="0" x2="0" y2="-56" stroke="#FFFFFF" stroke-width="10" stroke-linecap="round" />
                </g>
                <g transform={format!("rotate({min_rot:.2})")}>
                    <line x1="0" y1="0" x2="0" y2="-88" stroke="#FF6437" stroke-width="7" stroke-linecap="round" />
                </g>
                <circle cx="0" cy="0" r="10" fill="#FFC864" stroke="#FFFFFF" stroke-width="2.5" />
            </g>
            {jam_3d}
            <text x="1590" y="692" text-anchor="middle" font-family={FONT_FAMILY} font-size="30" font-weight="900" fill="#6EE7B7" letter-spacing="2">
                "JAM RAPAT"
            </text>
            <text x="1590" y="742" text-anchor="middle" font-family={FONT_FAMILY} font-size="34" font-weight="900" fill="#FFC864">
                "906 BOOKING"
            </text>
            {conv_banner.unwrap_or_default()}
        </g>
    )
}

// ============================================================================
// STATION 4: THE PUNCHLINE MONOLITH — "noted, pak." (12.0s .. 16.0s)
// ============================================================================
fn render_station_frasa<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    cam: &Camera3D,
    t: f32,
    beat_pulse: f32,
    alpha: f32,
) -> Svgr<'a> {
    let grid = project_floor_grid(cam, 78.0, "#FF6437", beat_pulse, alpha);

    // 3D floating chat monolith above/left of the phrase
    let mono_y = 3.25 + (t * 2.2).sin() * 0.12;
    let monolith = project_prism(
        cam,
        78.0,
        mono_y,
        -0.8,
        2.1,
        1.15,
        0.55,
        "#FFE082",
        "#FFC864",
        "#EA580C",
        "#FFFFFF",
        alpha * 0.90,
    )
    .map(|(_, g)| g)
    .unwrap_or_default();

    // Three glowing dots projected onto front of chat monolith
    let mut mono_dots = Vec::new();
    for i in 0..3 {
        let dx = -0.48 + i as f32 * 0.48;
        if let Some((sx, sy, _)) = cam.project(Vec3::new(78.0 + dx, mono_y + 0.58, -0.50)) {
            mono_dots.push(fframes::svgr!(<circle cx={sx} cy={sy} r="10" fill="#191414" opacity={alpha} />));
        }
    }

    // Towering 3D depth-extruded "noted, pak." letter-by-letter kinetic arrival (12.15s..12.85s)
    // Followed by >= 2.5s atmospheric hold (through 16.0s)
    let chars: [&str; 11] = ["n", "o", "t", "e", "d", ",", " ", "p", "a", "k", "."];
    let font_size = 218usize;
    let mut advs = [0.0_f32; 11];
    let mut total_w = 0.0_f32;
    for (i, &ch) in chars.iter().enumerate() {
        let w = if ch == " " {
            font_size as f32 * 0.28
        } else {
            measure_w(frame, ctx, ch, font_size, 900) * 0.95
        };
        advs[i] = w;
        total_w += w;
    }

    let mut cursor_x = 960.0 - total_w * 0.5;
    let base_y = 660.0_f32;
    let parallax_dx = (cam.pos.x - 78.0) * -8.5 - 2.6;
    let parallax_dy = (cam.pos.y - 2.35) * 7.0 + 3.4;

    let mut char_layers = Vec::new();
    let mut period_x = cursor_x;
    for (idx, &ch) in chars.iter().enumerate() {
        let w = advs[idx];
        let ct = 12.15 + idx as f32 * 0.065;
        if idx == chars.len() - 1 {
            period_x = cursor_x + w * 0.5;
        }
        if t >= ct && ch != " " {
            let cp = window(t, ct, 0.30);
            let cb = back_out(cp, 1.7);
            let s = 2.1 - 1.1 * cb;
            let dy = -75.0 * (1.0 - cb);
            let rot = if idx % 2 == 0 { -8.0 } else { 8.0 } * (1.0 - cb);
            let px = cursor_x + w * 0.5;
            let py = base_y - 65.0;
            let tf = format!(
                "translate({px:.1} {py2:.1}) rotate({rot:.2}) scale({s:.4}) translate(-{px:.1} -{py:.1})",
                py2 = py + dy
            );
            let ch_3d = extruded_text_3d(
                ch,
                cursor_x,
                base_y,
                font_size,
                "start",
                "#FFFFFF",
                "#FF6437",
                "#7F1D1D",
                parallax_dx,
                parallax_dy,
                8,
                alpha,
            );
            char_layers.push(fframes::svgr!(<g transform={tf}>{ch_3d}</g>));
        }
        cursor_x += w;
    }

    // Concentric shockwave rings around "." when it lands at 12.85s
    let mut shockwaves = Vec::new();
    if t >= 12.85 && t <= 13.85 {
        for ring_i in 0..2 {
            let rt = t - (12.85 + ring_i as f32 * 0.10);
            if rt > 0.0 && rt < 0.85 {
                let rp = ease_out_cubic(rt / 0.85);
                let r = 20.0 + 260.0 * rp;
                let op = (1.0 - rp) * 0.85 * alpha;
                let col = if ring_i == 0 { "#FFFFFF" } else { "#FFC864" };
                shockwaves.push(fframes::svgr!(
                    <circle cx={period_x} cy={base_y - 24.0} r={r} fill="none" stroke={col} stroke-width="8" opacity={op} />
                ));
            }
        }
    }

    fframes::svgr!(
        <g opacity={alpha}>
            {grid}
            <text x="960" y="128" text-anchor="middle" font-family={FONT_FAMILY} font-size="28" font-weight="700" fill="#FCA5A5" letter-spacing="4">
                "04 / 04  ·  FRASA PALING SERING TERUCAP"
            </text>
            {monolith}
            {mono_dots}
            {char_layers}
            {shockwaves}
        </g>
    )
}
