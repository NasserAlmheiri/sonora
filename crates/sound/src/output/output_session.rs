//! The iOS audio session. iOS plays nothing for an app that has not said what kind of sound it
//! makes, and stops it when the screen locks unless that kind is playback.

use std::sync::Once;

use objc2_avf_audio::{AVAudioSession, AVAudioSessionCategoryPlayback};

/// Tells iOS that Sonora plays music and takes the audio session, once for the life of the
/// process. A session that cannot be set up is logged and left alone, since the stream that
/// opens after it reports the failure a listener can act on.
pub(super) fn activate() {
    static ACTIVATED: Once = Once::new();
    ACTIVATED.call_once(|| {
        // SAFETY: the shared session is a process-wide singleton that may be used from any
        // thread, and the category is a constant the framework exports.
        let session = unsafe { AVAudioSession::sharedInstance() };
        let Some(playback) = (unsafe { AVAudioSessionCategoryPlayback }) else {
            return log::warn!("output: the playback audio category is missing");
        };
        if let Err(error) = unsafe { session.setCategory_error(playback) } {
            log::warn!("output: cannot set the audio session category: {error}");
        }
        if let Err(error) = unsafe { session.setActive_error(true) } {
            log::warn!("output: cannot take the audio session: {error}");
        }
    });
}
