use fframes::{
    CombinedMediaProvider, EncoderOptions, MediaDirectory, MediaProvider, RenderOptions,
    StaticMediaProvider, cli,
};
use fframes::cli::clap;
use fframes_pilot::{FframesPilotMedia, FframesPilotVideo, HEIGHT, WIDTH};
use fframes_skia_renderer::{
    SkiaFFramesRenderer, SkiaPipelineConcurrencyPolicy, SkiaPipelineConfig, vulkan::SkiaVulkanCtx,
};
use std::path::Path;
use std::process::ExitCode;

#[derive(Debug, clap::Args)]
struct VideoArgs {}

fn main() -> ExitCode {
    let args = cli::parse::<VideoArgs>();
    let static_media = FframesPilotMedia::prepare().expect("embedded media");

    let audio_dir_path = if Path::new("../assets/audio").exists() {
        Some("../assets/audio")
    } else if Path::new("assets/audio").exists() {
        Some("assets/audio")
    } else {
        None
    };

    let audio_dir = audio_dir_path.and_then(|p| MediaDirectory::read_folder(p).ok());
    let runtime_audio = audio_dir
        .as_ref()
        .and_then(|dir| dir.process_media_source().ok());

    let use_audio_map = runtime_audio.is_some();
    let video = FframesPilotVideo::new(use_audio_map);
    if let Err(err) = video.validate_shaders() {
        eprintln!("FATAL: {err}");
        return ExitCode::FAILURE;
    }

    let gpu = SkiaVulkanCtx::new(WIDTH, HEIGHT).expect("GPU context");

    let combined;
    let media_ref: &dyn MediaProvider = match &runtime_audio {
        Some(audio) => {
            combined = CombinedMediaProvider::from([
                &static_media as &dyn MediaProvider,
                audio as &dyn MediaProvider,
            ]);
            &combined
        }
        None => &static_media,
    };

    cli::new(
        &video,
        RenderOptions {
            media: Some(media_ref),
            default_font: "Poppins",
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                codec_params: Some(&[("crf", "20"), ("preset", "medium"), ("tune", "animation")]),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .args(args)
    .default_output("out/pilot-tydk.mp4")
    .backend(
        SkiaFFramesRenderer::new_vulkan(
            &gpu,
            SkiaPipelineConfig {
                concurrency_policy: SkiaPipelineConcurrencyPolicy::MaxPerformance,
                ..Default::default()
            },
        )
        .expect("skia renderer"),
    )
    .preview(fframes_native_player::cli_preview)
    .run()
}
