use fframes::Svgr;
use crate::wrapped_fx::{ACID_GREEN, CORAL, INK, WHITE, YELLOW, ease_out_cubic, hex_points_str};

/// Dynamic 0.44s Wrapped transition overlays centered on each scene boundary.
pub fn render_transition_overlay<'a>(t: f32, boundaries: &[f32]) -> Svgr<'a> {
    for (idx, &b) in boundaries.iter().enumerate() {
        let half = 0.22_f32;
        let dt = t - b;
        if dt.abs() <= half {
            let p = (dt + half) / (2.0 * half); // 0.0 -> 1.0 across boundary
            let bell = (p * std::f32::consts::PI).sin(); // peaks at 1.0 right at boundary
            let kind = idx % 4;
            return match kind {
                0 => {
                    // Diagonal dual-blade slash wipe
                    let offset = -2400.0 + p * 4800.0;
                    fframes::svgr!(
                        <g transform={format!("translate({offset:.1} 0) skewX(-18)")}>
                            <rect x="0" y="-100" width="900" height="1280" fill={INK} />
                            <rect x="860" y="-100" width="180" height="1280" fill={YELLOW} />
                            <rect x="1040" y="-100" width="90" height="1280" fill={WHITE} />
                        </g>
                    )
                }
                1 => {
                    // Expanding circular iris pop wipe
                    let r = 40.0 + ease_out_cubic(bell) * 1250.0;
                    fframes::svgr!(
                        <g>
                            <circle cx="960" cy="540" r={r + 45.0} fill={WHITE} fill-opacity={bell * 0.85} />
                            <circle cx="960" cy="540" r={r} fill={INK} fill-opacity={bell * 0.92} />
                        </g>
                    )
                }
                2 => {
                    // Split horizontal curtain wipe
                    let h = (bell * 580.0).max(2.0);
                    fframes::svgr!(
                        <g>
                            <rect x="0" y="0" width="1920" height={h} fill={CORAL} />
                            <rect x="0" y={1080.0 - h} width="1920" height={h} fill={INK} />
                            <rect x="0" y={h - 14.0} width="1920" height="14" fill={WHITE} />
                        </g>
                    )
                }
                _ => {
                    // Geometric hexagon shutter wipe
                    let r = 40.0 + bell * 1280.0;
                    let pts1 = hex_points_str(960.0, 540.0, r + 40.0, true);
                    let pts2 = hex_points_str(960.0, 540.0, r, true);
                    fframes::svgr!(
                        <g>
                            <polygon points={pts1} fill={ACID_GREEN} fill-opacity={bell * 0.9} />
                            <polygon points={pts2} fill={INK} fill-opacity={bell * 0.95} />
                        </g>
                    )
                }
            };
        }
    }
    Svgr::empty()
}
