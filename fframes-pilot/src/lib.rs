//! Full 12-scene ACI Wrapped 2026 in fframes (127.06s, 1920x1080 @ 30fps).

mod beats;
mod scenes_part1;
mod scenes_part2;
mod wrapped_fx;

use beats::{
    S1_START, S2_START, S3_START, S4_START, S5_START, S6_START, S7_START, S8_START, S9_START,
    S10_START, S11_START, S12_START, TOTAL_DURATION, beat_pulse, impact_wave,
};
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Shader,
    ShaderUniforms, Svgr, Video, include_media_dir,
};
use scenes_part1::{
    render_s1_opening, render_s2_karyawan, render_s3_karyawan_baru, render_s4_generasi,
    render_s5_loyalitas, render_s6_training,
};
use scenes_part2::{
    render_s7_sistem, render_s8_menu, render_s9_jumat, render_s10_acara, render_s11_tydk,
    render_s12_closing,
};

include_media_dir!(pub struct FframesPilotMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;

pub struct FframesPilotVideo {
    hex_shader: Shader,
    use_audio_map: bool,
}

impl FframesPilotVideo {
    pub fn new(use_audio_map: bool) -> Self {
        Self {
            hex_shader: Shader::sksl(include_str!("shaders/hex_wrapped.sksl")),
            use_audio_map,
        }
    }

    pub fn validate_shaders(&self) -> Result<(), String> {
        fframes_skia_renderer::render::compile_shader(&self.hex_shader)
            .map(|_| ())
            .map_err(|e| format!("hex_wrapped.sksl compile error: {e:?}"))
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
}

fn scene_theme(t: f32) -> SceneTheme {
    if t < S2_START {
        let lt = t - S1_START;
        SceneTheme {
            base: [0.114, 0.420, 1.000],   // COBALT
            tone: [0.055, 0.240, 0.800],
            accent: [1.000, 0.902, 0.000], // YELLOW
            focus: [0.74, 0.49],
            impact: impact_wave(lt, 1.85),
        }
    } else if t < S3_START {
        let lt = t - S2_START;
        SceneTheme {
            base: [1.000, 0.302, 0.180],   // CORAL
            tone: [0.800, 0.160, 0.080],
            accent: [1.000, 0.902, 0.000],
            focus: [0.22, 0.44],
            impact: impact_wave(lt, 2.85),
        }
    } else if t < S4_START {
        let lt = t - S3_START;
        SceneTheme {
            base: [0.118, 0.843, 0.376],   // ACID_GREEN
            tone: [0.055, 0.620, 0.240],
            accent: [1.000, 1.000, 1.000],
            focus: [0.18, 0.45],
            impact: impact_wave(lt, 2.05),
        }
    } else if t < S5_START {
        let lt = t - S4_START;
        SceneTheme {
            base: [0.545, 0.239, 1.000],   // VIOLET
            tone: [0.360, 0.110, 0.780],
            accent: [1.000, 0.902, 0.000],
            focus: [0.27, 0.54],
            impact: impact_wave(lt, 3.30),
        }
    } else if t < S6_START {
        let lt = t - S5_START;
        SceneTheme {
            base: [0.078, 0.078, 0.078],   // VELVET INK
            tone: [0.140, 0.110, 0.060],
            accent: [1.000, 0.722, 0.000], // MARIGOLD
            focus: [0.73, 0.50],
            impact: impact_wave(lt, 3.75),
        }
    } else if t < S7_START {
        let lt = t - S6_START;
        SceneTheme {
            base: [1.000, 0.722, 0.000],   // MARIGOLD
            tone: [0.860, 0.500, 0.000],
            accent: [1.000, 1.000, 1.000],
            focus: [0.50, 0.40],
            impact: impact_wave(lt, 5.45),
        }
    } else if t < S8_START {
        let lt = t - S7_START;
        SceneTheme {
            base: [0.000, 0.722, 0.851],   // CYAN
            tone: [0.000, 0.500, 0.660],
            accent: [1.000, 0.902, 0.000],
            focus: [0.15, 0.35],
            impact: impact_wave(lt, 1.45),
        }
    } else if t < S9_START {
        let lt = t - S8_START;
        SceneTheme {
            base: [1.000, 0.180, 0.388],   // MAGENTA
            tone: [0.780, 0.080, 0.260],
            accent: [1.000, 0.902, 0.000],
            focus: [0.47, 0.55],
            impact: impact_wave(lt, 3.10),
        }
    } else if t < S10_START {
        let lt = t - S9_START;
        SceneTheme {
            base: [0.118, 0.843, 0.376],   // ACID_GREEN
            tone: [0.055, 0.620, 0.240],
            accent: [1.000, 0.902, 0.000],
            focus: [0.22, 0.40],
            impact: impact_wave(lt, 3.05),
        }
    } else if t < S11_START {
        let lt = t - S10_START;
        SceneTheme {
            base: [1.000, 0.420, 0.169],   // TANGERINE
            tone: [0.800, 0.250, 0.060],
            accent: [1.000, 0.902, 0.000],
            focus: [0.74, 0.52],
            impact: impact_wave(lt, 2.25),
        }
    } else if t < S12_START {
        let lt = t - S11_START;
        if lt < 4.017 {
            SceneTheme {
                base: [0.114, 0.420, 1.000], // COBALT
                tone: [0.055, 0.240, 0.800],
                accent: [1.000, 0.902, 0.000],
                focus: [0.22, 0.52],
                impact: impact_wave(lt, 1.55),
            }
        } else if lt < 8.011 {
            let st_t = lt - 4.017;
            SceneTheme {
                base: [1.000, 0.722, 0.000], // MARIGOLD
                tone: [0.860, 0.500, 0.000],
                accent: [1.000, 0.302, 0.180],
                focus: [0.24, 0.50],
                impact: impact_wave(st_t, 1.00),
            }
        } else if lt < 12.028 {
            let st_t = lt - 8.011;
            SceneTheme {
                base: [0.118, 0.843, 0.376], // ACID_GREEN
                tone: [0.055, 0.620, 0.240],
                accent: [1.000, 0.902, 0.000],
                focus: [0.26, 0.38],
                impact: impact_wave(st_t, 1.50),
            }
        } else {
            let st_t = lt - 12.028;
            SceneTheme {
                base: [1.000, 0.180, 0.388], // MAGENTA
                tone: [0.780, 0.080, 0.260],
                accent: [1.000, 0.902, 0.000],
                focus: [0.50, 0.56],
                impact: impact_wave(st_t, 0.85),
            }
        }
    } else {
        let lt = t - S12_START;
        SceneTheme {
            base: [0.071, 0.071, 0.071], // INK
            tone: [0.130, 0.130, 0.130],
            accent: [0.118, 0.843, 0.376], // ACID_GREEN
            focus: [0.50, 0.45],
            impact: impact_wave(lt, 0.55),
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
                    .fade_out(2.0),
            ])
        } else {
            AudioMap::none()
        }
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let beat = beat_pulse(t);
        let th = scene_theme(t);

        let bg_img = self.hex_shader.draw(
            &frame,
            ShaderUniforms::new()
                .float("uTime", t)
                .float("uBeat", beat)
                .float("uImpact", th.impact)
                .float2("uFocusPos", th.focus[0], th.focus[1])
                .float3("uBaseColor", th.base[0], th.base[1], th.base[2])
                .float3("uToneColor", th.tone[0], th.tone[1], th.tone[2])
                .float3("uAccentColor", th.accent[0], th.accent[1], th.accent[2]),
        );

        let scene_svgr = if t < S2_START {
            render_s1_opening(&mut frame, ctx, t - S1_START)
        } else if t < S3_START {
            render_s2_karyawan(&mut frame, ctx, t - S2_START)
        } else if t < S4_START {
            render_s3_karyawan_baru(&mut frame, ctx, t - S3_START)
        } else if t < S5_START {
            render_s4_generasi(t - S4_START)
        } else if t < S6_START {
            render_s5_loyalitas(&mut frame, ctx, t - S5_START)
        } else if t < S7_START {
            render_s6_training(t - S6_START, ctx)
        } else if t < S8_START {
            render_s7_sistem(t - S7_START, ctx)
        } else if t < S9_START {
            render_s8_menu(&mut frame, ctx, t - S8_START)
        } else if t < S10_START {
            render_s9_jumat(&mut frame, ctx, t - S9_START)
        } else if t < S11_START {
            render_s10_acara(&mut frame, ctx, t - S10_START)
        } else if t < S12_START {
            render_s11_tydk(&mut frame, ctx, t - S11_START)
        } else {
            render_s12_closing(t - S12_START, ctx)
        };

        let prog_w = (t / TOTAL_DURATION * 1728.0).clamp(2.0, 1728.0);

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
                <image href={bg_img.href()} x="0" y="0" width="1920" height="1080" />
                {scene_svgr}
                <rect x="96" y="30" width="1728" height="4" rx="2" fill="#FFFFFF" fill-opacity="0.22" />
                <rect x="96" y="30" width={prog_w} height="4" rx="2" fill="#FFFFFF" fill-opacity="0.88" />
            </svg>
        )
    }
}
