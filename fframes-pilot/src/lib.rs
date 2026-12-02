//! fframes pilot: Scene 11 "Things You Didn't Know" (ACI Wrapped 2026).

mod motifs;
mod palette;
mod particles;
mod scenes;

use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Scene,
    Scenes, Svgr, Video, include_media_dir,
};
use scenes::{FrasaScene, GalonScene, KopiScene, MeetingRoomScene};

include_media_dir!(pub struct FframesPilotMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;

pub struct FframesPilotVideo {
    galon: GalonScene,
    kopi: KopiScene,
    meeting: MeetingRoomScene,
    frasa: FrasaScene,
    use_audio_map: bool,
}

impl FframesPilotVideo {
    pub fn new(use_audio_map: bool) -> Self {
        Self {
            galon: GalonScene,
            kopi: KopiScene,
            meeting: MeetingRoomScene,
            frasa: FrasaScene,
            use_audio_map,
        }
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
        Duration::Auto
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

    fn define_scenes(&self) -> Scenes<'_> {
        Scenes::from(vec![
            &self.galon as &dyn Scene,
            &self.kopi,
            &self.meeting,
            &self.frasa,
        ])
    }

    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
                {ctx.render_scenes(&frame)}
            </svg>
        )
    }
}
