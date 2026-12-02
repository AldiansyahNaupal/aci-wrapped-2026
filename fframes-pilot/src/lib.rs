//! fframes pilot v3: Spotify Wrapped Identity powered by native fframes/Skia.

mod posters;
mod wrapped_fx;

use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Shader,
    ShaderUniforms, Svgr, Video, include_media_dir,
};
use posters::{
    render_poster_frasa, render_poster_galon, render_poster_kopi, render_poster_meeting,
    render_poster_rekap,
};
use wrapped_fx::{BurstIcon, beat_pulse, render_celebration_burst};

include_media_dir!(pub struct FframesPilotMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;

pub struct FframesPilotVideo {
    paper_shader: Shader,
    use_audio_map: bool,
}

impl FframesPilotVideo {
    pub fn new(use_audio_map: bool) -> Self {
        Self {
            paper_shader: Shader::sksl(include_str!("shaders/wrapped_paper.sksl")),
            use_audio_map,
        }
    }

    pub fn validate_shaders(&self) -> Result<(), String> {
        fframes_skia_renderer::render::compile_shader(&self.paper_shader)
            .map(|_| ())
            .map_err(|e| format!("wrapped_paper.sksl compile error: {e:?}"))
    }
}

impl std::fmt::Debug for FframesPilotVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FframesPilotVideo").finish()
    }
}

impl Video for FframesPilotVideo {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(16.0)
    }

    fn audio(&self) -> AudioMap<'_> {
        if self.use_audio_map {
            AudioMap::from([
                AudioTrack::new("musik-utama.mp3", Second(0.0)..Second(16.0))
                    .offset(101.053)
                    .fade_in(0.25)
                    .fade_out(0.4),
            ])
        } else {
            AudioMap::none()
        }
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let beat = beat_pulse(t);

        // 5 distinct saturated dominant Wrapped poster colors (never two consecutive stages alike)
        let (base_rgb, tone_rgb) = if t < 4.017 {
            ([0.114_f32, 0.420, 1.000], [0.060, 0.250, 0.820]) // Electric Cobalt #1D6BFF
        } else if t < 8.011 {
            ([1.000, 0.722, 0.000], [0.920, 0.520, 0.000]) // Marigold Yellow #FFB800
        } else if t < 12.028 {
            ([0.118, 0.843, 0.376], [0.060, 0.640, 0.260]) // Acid Green #1ED760
        } else if t < 15.000 {
            ([1.000, 0.180, 0.388], [0.800, 0.080, 0.280]) // Magenta-Coral #FF2E63
        } else {
            ([0.071, 0.071, 0.071], [0.140, 0.140, 0.140]) // Deep Ink #121212
        };

        let bg_img = self.paper_shader.draw(
            &frame,
            ShaderUniforms::new()
                .float("uTime", t)
                .float("uBeat", beat)
                .float3("uBaseColor", base_rgb[0], base_rgb[1], base_rgb[2])
                .float3("uToneColor", tone_rgb[0], tone_rgb[1], tone_rgb[2]),
        );

        let burst = if t < 4.017 {
            render_celebration_burst(
                t,
                1.510,
                &[BurstIcon::Drop, BurstIcon::Sparkle, BurstIcon::Thumb],
                &[260.0, 960.0, 1620.0],
                16,
            )
        } else if t < 8.011 {
            render_celebration_burst(
                t,
                5.016,
                &[BurstIcon::Cup, BurstIcon::Heart, BurstIcon::Sparkle],
                &[280.0, 960.0, 1640.0],
                16,
            )
        } else if t < 12.028 {
            render_celebration_burst(
                t,
                9.497,
                &[BurstIcon::Thumb, BurstIcon::Clock, BurstIcon::Sparkle],
                &[260.0, 960.0, 1640.0],
                16,
            )
        } else if t < 15.000 {
            render_celebration_burst(
                t,
                12.68,
                &[BurstIcon::Laugh, BurstIcon::Chat, BurstIcon::Sparkle, BurstIcon::Thumb],
                &[220.0, 960.0, 1700.0],
                20,
            )
        } else {
            Svgr::empty()
        };

        let poster = if t < 4.017 {
            render_poster_galon(&mut frame, ctx, t)
        } else if t < 8.011 {
            render_poster_kopi(&mut frame, ctx, t)
        } else if t < 12.028 {
            render_poster_meeting(&mut frame, ctx, t)
        } else if t < 15.000 {
            render_poster_frasa(&mut frame, ctx, t)
        } else {
            render_poster_rekap(t)
        };

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
                <image href={bg_img.href()} x="0" y="0" width="1920" height="1080" />
                {burst}
                {poster}
            </svg>
        )
    }
}
