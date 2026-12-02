//! fframes pilot v2: "Glass Observatory 3D" — Scene 11 "Things You Didn't Know"
//! Native SkSL atmospheric shaders + continuous 3D perspective camera + physics particles.

mod camera3d;
mod hud;
mod physics;
mod world;

use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Shader,
    ShaderUniforms, Svgr, Video, include_media_dir,
};
use camera3d::camera_at;
use physics::{beat_pulse, render_physics_particles};
use world::render_world;

include_media_dir!(pub struct FframesPilotMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;

pub struct FframesPilotVideo {
    atmos_shader: Shader,
    bloom_shader: Shader,
    use_audio_map: bool,
}

impl FframesPilotVideo {
    pub fn new(use_audio_map: bool) -> Self {
        Self {
            atmos_shader: Shader::sksl(include_str!("shaders/atmos.sksl")),
            bloom_shader: Shader::sksl(include_str!("shaders/lens_bloom.sksl")),
            use_audio_map,
        }
    }

    pub fn validate_shaders(&self) -> Result<(), String> {
        fframes_skia_renderer::render::compile_shader(&self.atmos_shader)
            .map_err(|e| format!("atmos.sksl compile error: {e:?}"))?;
        fframes_skia_renderer::render::compile_shader(&self.bloom_shader)
            .map_err(|e| format!("lens_bloom.sksl compile error: {e:?}"))?;
        Ok(())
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
        let (cam, stage_f, speed) = camera_at(t);
        let beat = beat_pulse(t);

        let light_x = if stage_f < 1.5 {
            0.30
        } else if stage_f < 2.5 {
            0.42
        } else {
            0.50
        };
        let light_y = 0.44;

        let atmos_img = self.atmos_shader.draw(
            &frame,
            ShaderUniforms::new()
                .float("uTime", t)
                .float("uStage", stage_f)
                .float("uBeat", beat)
                .float("uSpeed", speed)
                .float2("uLightPos", light_x, light_y),
        );

        let bloom_img = self.bloom_shader.draw(
            &frame,
            ShaderUniforms::new()
                .float("uTime", t)
                .float("uStage", stage_f)
                .float("uBeat", beat)
                .float("uSpeed", speed)
                .float2("uLightPos", light_x, light_y),
        );

        let particles = render_physics_particles(&cam, t, stage_f, speed);
        let world = render_world(&mut frame, ctx, &cam, t, stage_f, beat);
        let progress_w = (t / 16.0 * 1728.0).max(2.0);

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
                <image href={atmos_img.href()} x="0" y="0" width="1920" height="1080" />
                {particles}
                {world}
                <image href={bloom_img.href()} x="0" y="0" width="1920" height="1080" />
                <rect x="96" y="42" width="1728" height="3" rx="1.5" fill="#FFFFFF" fill-opacity="0.16" />
                <rect x="96" y="42" width={progress_w} height="3" rx="1.5" fill="#FFFFFF" fill-opacity="0.82" />
            </svg>
        )
    }
}
