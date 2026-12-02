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

fn asset_root() -> &'static str {
    if Path::new("../assets/audio").exists() {
        "../assets"
    } else {
        "assets"
    }
}

fn main() -> ExitCode {
    let args = cli::parse::<VideoArgs>();
    let static_media = FframesPilotMedia::prepare().expect("embedded media");

    let root = asset_root();
    let audio_dir = MediaDirectory::read_folder(format!("{root}/audio")).ok();
    let logo_dir = MediaDirectory::read_folder(format!("{root}/logo")).ok();
    let foto_dir = MediaDirectory::read_folder(format!("{root}/foto")).ok();
    let sistem_dir = MediaDirectory::read_folder(format!("{root}/sistem")).ok();

    let runtime_audio = audio_dir.as_ref().and_then(|d| d.process_media_source().ok());
    let runtime_logo = logo_dir.as_ref().and_then(|d| d.process_media_source().ok());
    let runtime_foto = foto_dir.as_ref().and_then(|d| d.process_media_source().ok());
    let runtime_sistem = sistem_dir.as_ref().and_then(|d| d.process_media_source().ok());

    let use_audio_map = runtime_audio.is_some();
    let video = FframesPilotVideo::new(use_audio_map);
    if let Err(err) = video.validate_shaders() {
        eprintln!("FATAL: {err}");
        return ExitCode::FAILURE;
    }

    let gpu = SkiaVulkanCtx::new(WIDTH, HEIGHT).expect("GPU context");

    let mut providers: Vec<&dyn MediaProvider> = vec![&static_media];
    if let Some(ref p) = runtime_audio {
        providers.push(p);
    }
    if let Some(ref p) = runtime_logo {
        providers.push(p);
    }
    if let Some(ref p) = runtime_foto {
        providers.push(p);
    }
    if let Some(ref p) = runtime_sistem {
        providers.push(p);
    }

    // CombinedMediaProvider expects a fixed-size array; build up to 5 slots safely
    let p0 = providers[0];
    let p1 = providers.get(1).copied().unwrap_or(p0);
    let p2 = providers.get(2).copied().unwrap_or(p0);
    let p3 = providers.get(3).copied().unwrap_or(p0);
    let p4 = providers.get(4).copied().unwrap_or(p0);
    let combined = CombinedMediaProvider::from([p0, p1, p2, p3, p4]);

    cli::new(
        &video,
        RenderOptions {
            media: Some(&combined),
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
    .default_output("out/aci-wrapped-2026-fframes.mp4")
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
