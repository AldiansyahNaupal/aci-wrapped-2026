use fframes::Svgr;
use crate::palette::{INK, PAPER, YELLOW};

#[derive(Clone, Copy)]
pub enum MotifKind {
    Galon,
    Kopi,
    Meeting,
    Frasa,
}

/// Subtle drifting tiled SVG background motif matching `s11Motifs` in index.html.
pub fn render_motif<'a>(kind: MotifKind, t: f32) -> Svgr<'a> {
    let (tile_w, tile_h, vx, vy, opacity) = match kind {
        MotifKind::Galon => (300.0_f32, 300.0_f32, 0.0_f32, -26.0_f32, 0.15_f32),
        MotifKind::Kopi => (320.0_f32, 320.0_f32, 26.0_f32, 0.0_f32, 0.14_f32),
        MotifKind::Meeting => (320.0_f32, 320.0_f32, -26.0_f32, 0.0_f32, 0.13_f32),
        MotifKind::Frasa => (320.0_f32, 320.0_f32, 24.0_f32, 0.0_f32, 0.13_f32),
    };

    let ox = (vx * t).rem_euclid(tile_w) - tile_w;
    let oy = (vy * t).rem_euclid(tile_h) - tile_h;

    let mut tiles = Vec::new();
    let cols = (1920.0 / tile_w).ceil() as i32 + 2;
    let rows = (1080.0 / tile_h).ceil() as i32 + 2;

    for row in 0..rows {
        for col in 0..cols {
            let tx = ox + col as f32 * tile_w;
            let ty = oy + row as f32 * tile_h;
            let tr = format!("translate({tx:.1} {ty:.1})");
            let tile = match kind {
                MotifKind::Galon => fframes::svgr!(
                    <g transform={tr}>
                        <circle cx="80" cy="90" r="26" fill="none" stroke={PAPER} stroke-width="6" />
                        <circle cx="220" cy="210" r="18" fill="none" stroke={PAPER} stroke-width="5" />
                        <path d="M150 96 Q180 78 210 96" fill="none" stroke={PAPER} stroke-width="6" stroke-linecap="round" />
                    </g>
                ),
                MotifKind::Kopi => fframes::svgr!(
                    <g transform={tr}>
                        <ellipse cx="90" cy="94" rx="22" ry="32" transform="rotate(-24 90 94)" fill="none" stroke={YELLOW} stroke-width="6" />
                        <path d="M84 68 Q96 94 84 120" fill="none" stroke={YELLOW} stroke-width="4" />
                        <circle cx="236" cy="224" r="30" fill="none" stroke={PAPER} stroke-width="5" />
                    </g>
                ),
                MotifKind::Meeting => fframes::svgr!(
                    <g transform={tr}>
                        <rect x="52" y="54" width="52" height="76" rx="4" fill="none" stroke={INK} stroke-width="6" />
                        <circle cx="92" cy="94" r="4" fill={INK} />
                        <rect x="202" y="196" width="68" height="58" rx="6" fill="none" stroke={INK} stroke-width="6" />
                        <line x1="202" y1="216" x2="270" y2="216" stroke={INK} stroke-width="5" />
                    </g>
                ),
                MotifKind::Frasa => fframes::svgr!(
                    <g transform={tr}>
                        <path d="M56 76 H148 A8 8 0 0 1 156 84 V128 A8 8 0 0 1 148 136 H94 L72 156 V136 H56 A8 8 0 0 1 48 128 V84 A8 8 0 0 1 56 76 Z" fill="none" stroke={INK} stroke-width="6" />
                        <circle cx="84" cy="106" r="4" fill={INK} />
                        <circle cx="102" cy="106" r="4" fill={INK} />
                        <circle cx="120" cy="106" r="4" fill={INK} />
                    </g>
                ),
            };
            tiles.push(tile);
        }
    }

    fframes::svgr!(
        <g opacity={opacity}>
            {tiles}
        </g>
    )
}
