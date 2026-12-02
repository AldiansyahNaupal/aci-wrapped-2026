//! Full 15-scene ACI Wrapped 2026 in fframes (134.0s / 2m 14s, 1920x1080 @ 30fps).

mod beats;
mod scenes_part1;
mod scenes_part2;
mod transitions;
mod wrapped_fx;

use beats::{
    S1_OPENING, S2_KARYAWAN, S3_BARU, S4_GENERASI, S5_LOYALITAS, S6_PENSIUN, S7_TRAINING,
    S8_SISTEM, S9_MENU, S10_JUMAT, S11A_CNY, S11B_HBH, S11C_FEST, S12_TYDK, S13_CLOSING,
    SCENE_BOUNDARIES, TOTAL_DURATION, beat_pulse, impact_wave,
};
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Shader,
    ShaderUniforms, Svgr, Video, include_media_dir,
};
use scenes_part1::{
    render_s1_opening, render_s2_karyawan, render_s3_karyawan_baru, render_s4_generasi,
    render_s5_loyalitas, render_s6_pensiun, render_s7_training,
};
use scenes_part2::{
    render_s8_sistem, render_s9_menu, render_s10_jumat, render_s11a_cny, render_s11b_hbh,
    render_s11c_fest, render_s12_tydk, render_s13_closing,
};
use transitions::render_transition_overlay;

include_media_dir!(pub struct FframesPilotMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;

pub struct FframesPilotVideo {
    stage_shader: Shader,
    use_audio_map: bool,
}

impl FframesPilotVideo {
    pub fn new(use_audio_map: bool) -> Self {
        Self {
            stage_shader: Shader::sksl(include_str!("shaders/wrapped_stage.sksl")),
            use_audio_map,
        }
    }

    pub fn validate_shaders(&self) -> Result<(), String> {
        fframes_skia_renderer::render::compile_shader(&self.stage_shader)
            .map(|_| ())
            .map_err(|e| format!("wrapped_stage.sksl compile error: {e:?}"))
    }
}

impl std::fmt::Debug for FframesPilotVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FframesPilotVideo").finish()
    }
}

struct SceneTheme {
    base: [f32; 3],
    tone: [f32; 3],
    accent: [f32; 3],
    focus: [f32; 2],
    impact: f32,
    mode: f32,
}

fn scene_theme(t: f32) -> SceneTheme {
    if t < S2_KARYAWAN {
        let lt = t - S1_OPENING;
        SceneTheme {
            base: [0.114, 0.420, 1.000],   // COBALT
            tone: [0.055, 0.240, 0.800],
            accent: [1.000, 0.902, 0.000],
            focus: [0.74, 0.46],
            impact: impact_wave(lt, 1.55),
            mode: 0.0, // Hexagon Honeycomb (Brand Signature)
        }
    } else if t < S3_BARU {
        let lt = t - S2_KARYAWAN;
        SceneTheme {
            base: [1.000, 0.302, 0.180],   // CORAL
            tone: [0.800, 0.160, 0.080],
            accent: [1.000, 0.902, 0.000],
            focus: [0.22, 0.42],
            impact: impact_wave(lt, 2.85),
            mode: 1.0, // Diagonal Stripes
        }
    } else if t < S4_GENERASI {
        let lt = t - S3_BARU;
        SceneTheme {
            base: [0.118, 0.843, 0.376],   // ACID_GREEN
            tone: [0.055, 0.620, 0.240],
            accent: [1.000, 1.000, 1.000],
            focus: [0.18, 0.45],
            impact: impact_wave(lt, 2.05),
            mode: 2.0, // Organic Contours
        }
    } else if t < S5_LOYALITAS {
        let lt = t - S4_GENERASI;
        SceneTheme {
            base: [0.545, 0.239, 1.000],   // VIOLET
            tone: [0.360, 0.110, 0.780],
            accent: [1.000, 0.902, 0.000],
            focus: [0.27, 0.54],
            impact: impact_wave(lt, 2.75),
            mode: 2.0, // Organic Contours
        }
    } else if t < S6_PENSIUN {
        let lt = t - S5_LOYALITAS;
        SceneTheme {
            base: [0.078, 0.078, 0.078],   // VELVET INK
            tone: [0.140, 0.110, 0.060],
            accent: [1.000, 0.722, 0.000],
            focus: [0.74, 0.50],
            impact: impact_wave(lt, 3.50),
            mode: 3.0, // Sunburst Rays
        }
    } else if t < S7_TRAINING {
        let lt = t - S6_PENSIUN;
        SceneTheme {
            base: [0.322, 0.082, 0.180],   // BURGUNDY
            tone: [0.210, 0.045, 0.110],
            accent: [1.000, 0.820, 0.400], // GOLD
            focus: [0.76, 0.52],
            impact: impact_wave(lt, 1.45),
            mode: 3.0, // Sunburst Rays
        }
    } else if t < S8_SISTEM {
        let lt = t - S7_TRAINING;
        SceneTheme {
            base: [1.000, 0.722, 0.000],   // MARIGOLD
            tone: [0.860, 0.500, 0.000],
            accent: [1.000, 1.000, 1.000],
            focus: [0.50, 0.36],
            impact: impact_wave(lt, 5.15),
            mode: 1.0, // Diagonal Stripes
        }
    } else if t < S9_MENU {
        let lt = t - S8_SISTEM;
        SceneTheme {
            base: [0.000, 0.722, 0.851],   // CYAN
            tone: [0.000, 0.500, 0.660],
            accent: [1.000, 0.902, 0.000],
            focus: [0.15, 0.35],
            impact: impact_wave(lt, 1.40),
            mode: 2.0, // Organic Contours
        }
    } else if t < S10_JUMAT {
        let lt = t - S9_MENU;
        SceneTheme {
            base: [1.000, 0.180, 0.388],   // MAGENTA
            tone: [0.780, 0.080, 0.260],
            accent: [1.000, 0.902, 0.000],
            focus: [0.47, 0.55],
            impact: impact_wave(lt, 2.45),
            mode: 3.0, // Sunburst Rays
        }
    } else if t < S11A_CNY {
        let lt = t - S10_JUMAT;
        SceneTheme {
            base: [0.118, 0.843, 0.376],   // ACID_GREEN
            tone: [0.055, 0.620, 0.240],
            accent: [1.000, 0.902, 0.000],
            focus: [0.22, 0.40],
            impact: impact_wave(lt, 2.95),
            mode: 1.0, // Diagonal Stripes
        }
    } else if t < S11B_HBH {
        let lt = t - S11A_CNY;
        SceneTheme {
            base: [0.851, 0.118, 0.212],   // CRIMSON
            tone: [0.600, 0.055, 0.110],
            accent: [1.000, 0.820, 0.400], // GOLD
            focus: [0.25, 0.48],
            impact: impact_wave(lt, 0.65),
            mode: 3.0, // Sunburst Rays
        }
    } else if t < S11C_FEST {
        let lt = t - S11B_HBH;
        SceneTheme {
            base: [0.059, 0.541, 0.373],   // EMERALD
            tone: [0.030, 0.380, 0.250],
            accent: [1.000, 0.820, 0.400],
            focus: [0.28, 0.48],
            impact: impact_wave(lt, 0.65),
            mode: 2.0, // Organic Contours
        }
    } else if t < S12_TYDK {
        let lt = t - S11C_FEST;
        SceneTheme {
            base: [1.000, 0.420, 0.169],   // TANGERINE
            tone: [0.800, 0.250, 0.060],
            accent: [1.000, 0.902, 0.000],
            focus: [0.28, 0.48],
            impact: impact_wave(lt, 0.65),
            mode: 4.0, // Wave-Checker Warp
        }
    } else if t < S13_CLOSING {
        let lt = t - S12_TYDK;
        if lt < 4.50 {
            SceneTheme {
                base: [0.114, 0.420, 1.000],
                tone: [0.055, 0.240, 0.800],
                accent: [1.000, 0.902, 0.000],
                focus: [0.22, 0.52],
                impact: impact_wave(lt, 1.80),
                mode: 4.0,
            }
        } else if lt < 9.00 {
            let st_t = lt - 4.50;
            SceneTheme {
                base: [1.000, 0.722, 0.000],
                tone: [0.860, 0.500, 0.000],
                accent: [1.000, 0.302, 0.180],
                focus: [0.24, 0.50],
                impact: impact_wave(st_t, 1.10),
                mode: 1.0,
            }
        } else if lt < 13.50 {
            let st_t = lt - 9.00;
            SceneTheme {
                base: [0.118, 0.843, 0.376],
                tone: [0.055, 0.620, 0.240],
                accent: [1.000, 0.902, 0.000],
                focus: [0.26, 0.38],
                impact: impact_wave(st_t, 1.65),
                mode: 2.0,
            }
        } else {
            let st_t = lt - 13.50;
            SceneTheme {
                base: [1.000, 0.180, 0.388],
                tone: [0.780, 0.080, 0.260],
                accent: [1.000, 0.902, 0.000],
                focus: [0.50, 0.56],
                impact: impact_wave(st_t, 0.95),
                mode: 4.0,
            }
        }
    } else {
        let lt = t - S13_CLOSING;
        SceneTheme {
            base: [0.071, 0.071, 0.071],   // INK
            tone: [0.130, 0.130, 0.130],
            accent: [0.118, 0.843, 0.376], // ACID_GREEN
            focus: [0.50, 0.36],
            impact: impact_wave(lt, 0.85),
            mode: 0.0, // Hexagon Honeycomb (Brand Signature)
        }
    }
}

impl Video for FframesPilotVideo {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(TOTAL_DURATION)
    }

    fn audio(&self) -> AudioMap<'_> {
        if self.use_audio_map {
            AudioMap::from([
                AudioTrack::new("musik-utama.mp3", Second(0.0)..Second(TOTAL_DURATION))
                    .fade_out(2.5),
            ])
        } else {
            AudioMap::none()
        }
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let beat = beat_pulse(t);
        let th = scene_theme(t);

        let bg_img = self.stage_shader.draw(
            &frame,
            ShaderUniforms::new()
                .float("uTime", t)
                .float("uBeat", beat)
                .float("uImpact", th.impact)
                .float2("uFocusPos", th.focus[0], th.focus[1])
                .float3("uBaseColor", th.base[0], th.base[1], th.base[2])
                .float3("uToneColor", th.tone[0], th.tone[1], th.tone[2])
                .float3("uAccentColor", th.accent[0], th.accent[1], th.accent[2])
                .float("uMode", th.mode),
        );

        let scene_svgr = if t < S2_KARYAWAN {
            render_s1_opening(&mut frame, ctx, t - S1_OPENING)
        } else if t < S3_BARU {
            render_s2_karyawan(&mut frame, ctx, t - S2_KARYAWAN)
        } else if t < S4_GENERASI {
            render_s3_karyawan_baru(&mut frame, ctx, t - S3_BARU)
        } else if t < S5_LOYALITAS {
            render_s4_generasi(t - S4_GENERASI)
        } else if t < S6_PENSIUN {
            render_s5_loyalitas(&mut frame, ctx, t - S5_LOYALITAS)
        } else if t < S7_TRAINING {
            render_s6_pensiun(&mut frame, ctx, t - S6_PENSIUN)
        } else if t < S8_SISTEM {
            render_s7_training(t - S7_TRAINING, ctx)
        } else if t < S9_MENU {
            render_s8_sistem(t - S8_SISTEM, ctx)
        } else if t < S10_JUMAT {
            render_s9_menu(&mut frame, ctx, t - S9_MENU)
        } else if t < S11A_CNY {
            render_s10_jumat(&mut frame, ctx, t - S10_JUMAT)
        } else if t < S11B_HBH {
            render_s11a_cny(&mut frame, ctx, t - S11A_CNY)
        } else if t < S11C_FEST {
            render_s11b_hbh(&mut frame, ctx, t - S11B_HBH)
        } else if t < S12_TYDK {
            render_s11c_fest(&mut frame, ctx, t - S11C_FEST)
        } else if t < S13_CLOSING {
            render_s12_tydk(&mut frame, ctx, t - S12_TYDK)
        } else {
            render_s13_closing(t - S13_CLOSING, ctx)
        };

        let trans = render_transition_overlay(t, &SCENE_BOUNDARIES);
        let prog_w = (t / TOTAL_DURATION * 1728.0).clamp(2.0, 1728.0);

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
                <image href={bg_img.href()} x="0" y="0" width="1920" height="1080" />
                {scene_svgr}
                {trans}
                <rect x="96" y="30" width="1728" height="4" rx="2" fill="#FFFFFF" fill-opacity="0.22" />
                <rect x="96" y="30" width={prog_w} height="4" rx="2" fill="#FFFFFF" fill-opacity="0.88" />
            </svg>
        )
    }
}
