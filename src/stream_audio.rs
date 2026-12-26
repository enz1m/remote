use gst::glib::value::ToSendValue;
use gstreamer::{self as gst, prelude::*};
use gstreamer_app::AppSrc;

use crate::protocol::ProtocolError;

const MAX_PACKET: usize = 64 * 1024;
const MAX_QUEUED: u64 = 512 * 1024;
const PLAYBACK: &str = "pulsesink sync=false buffer-time=100000 latency-time=10000";

pub(crate) struct AudioOutput {
    pipeline: gst::Pipeline,
    source: AppSrc,
}

impl AudioOutput {
    pub(crate) fn opus(
        rate: u32,
        channels: u32,
        streams: u32,
        coupled: u32,
        mapping: &[u8],
    ) -> Result<Self, ProtocolError> {
        if !matches!(rate, 8000 | 12000 | 16000 | 24000 | 48000)
            || !(1..=8).contains(&channels)
            || streams == 0
            || streams > channels
            || coupled > streams
            || streams + coupled > channels
            || mapping.len() != channels as usize
            || mapping
                .iter()
                .any(|&index| u32::from(index) >= streams + coupled && index != 255)
        {
            return Err(error("The remote Opus channel configuration is invalid."));
        }
        gst::init().map_err(|_| error("Audio services are unavailable."))?;
        let caps = gst::Caps::builder("audio/x-opus")
            .field("rate", rate as i32)
            .field("channels", channels as i32)
            .field("stream-count", streams as i32)
            .field("coupled-count", coupled as i32)
            .field("channel-mapping-family", 1i32)
            .field(
                "channel-mapping",
                gst::Array::from_iter(mapping.iter().map(|&n| i32::from(n).to_send_value())),
            )
            .build();
        Self::new(caps, "opusdec plc=true", PLAYBACK)
    }

    pub(crate) fn pcm(rate: u32, channels: u32) -> Result<Self, ProtocolError> {
        if !(8000..=192000).contains(&rate) || !(1..=8).contains(&channels) {
            return Err(error("The remote PCM channel configuration is invalid."));
        }
        gst::init().map_err(|_| error("Audio services are unavailable."))?;
        Self::new(
            gst::Caps::builder("audio/x-raw")
                .field("format", "S16LE")
                .field("layout", "interleaved")
                .field("rate", rate as i32)
                .field("channels", channels as i32)
                .build(),
            "identity",
            PLAYBACK,
        )
    }

    fn new(caps: gst::Caps, decoder: &str, sink: &str) -> Result<Self, ProtocolError> {
        let pipeline = gst::parse::launch(&format!(
            "appsrc name=audio is-live=true format=time do-timestamp=true block=false max-bytes={MAX_QUEUED} ! queue max-size-buffers=32 max-size-bytes={MAX_QUEUED} max-size-time=200000000 leaky=downstream ! {decoder} ! audioconvert ! audioresample ! {sink}"
        ))
        .map_err(|_| error("Install the GStreamer audio, Opus and PulseAudio plugins to play remote audio."))?
        .downcast::<gst::Pipeline>()
        .map_err(|_| error("The audio pipeline could not be created."))?;
        let source = pipeline
            .by_name("audio")
            .and_then(|element| element.downcast::<AppSrc>().ok())
            .ok_or_else(|| error("The audio source is unavailable."))?;
        source.set_caps(Some(&caps));
        source.set_max_buffers(32);
        pipeline
            .set_state(gst::State::Playing)
            .map_err(|_| error("The desktop audio output could not start."))?;
        Ok(Self { pipeline, source })
    }

    pub(crate) fn push(&self, packet: &[u8]) -> Result<(), ProtocolError> {
        if packet.is_empty() || packet.len() > MAX_PACKET {
            return Err(error("The remote audio packet exceeds its limit."));
        }
        if let Some(bus) = self.pipeline.bus() {
            for message in bus.iter().take(64) {
                if matches!(message.view(), gst::MessageView::Error(_)) {
                    return Err(error(
                        "Remote audio playback failed. Check the desktop output or disable audio in this connection's settings.",
                    ));
                }
            }
        }
        if self
            .source
            .current_level_bytes()
            .saturating_add(packet.len() as u64)
            > MAX_QUEUED
            || self.source.current_level_buffers() >= 32
        {
            return Ok(());
        }
        self.source
            .push_buffer(gst::Buffer::from_slice(packet.to_vec()))
            .map_err(|_| error("The audio output has stopped."))?;
        Ok(())
    }

    /// Covers one lost packet, so later audio keeps its place.
    pub(crate) fn conceal(&self, duration: std::time::Duration) {
        if let Some(now) = self.pipeline.current_running_time()
            && let Ok(duration) = gst::ClockTime::try_from(duration)
        {
            self.source
                .send_event(gst::event::Gap::builder(now).duration(duration).build());
        }
    }
}

impl Drop for AudioOutput {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}

fn error(message: &str) -> ProtocolError {
    ProtocolError::Refused(message.into())
}

pub(crate) const ENABLED: &str = "remote.audio.enabled";
pub(crate) fn enabled(profile: &crate::model::ConnectionProfile) -> bool {
    profile
        .extra
        .get(ENABLED)
        .is_none_or(|value| value != "false")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_peer_audio_formats_are_refused_before_output_allocation() {
        for (rate, channels) in [(0, 2), (48000, 0), (48000, 9), (192001, 1)] {
            assert!(AudioOutput::pcm(rate, channels).is_err());
        }
        for (channels, streams, coupled, mapping) in [
            (9, 1, 1, vec![0; 9]),
            (2, 0, 0, vec![0, 1]),
            (2, 1, 2, vec![0, 1]),
            (2, 1, 1, vec![0]),
            (2, 1, 1, vec![0, 2]),
        ] {
            assert!(AudioOutput::opus(48000, channels, streams, coupled, &mapping).is_err());
        }
    }

    #[test]
    fn a_lost_opus_packet_is_concealed_and_playback_goes_on() {
        gst::init().unwrap();
        let caps = gst::Caps::builder("audio/x-opus")
            .field("rate", 48000i32)
            .field("channels", 2i32)
            .field("channel-mapping-family", 0i32)
            .build();
        let output =
            AudioOutput::new(caps, "opusdec plc=true", "appsink name=out sync=false").unwrap();
        let sink = output.pipeline.by_name("out").unwrap();
        let sink = sink.downcast::<gstreamer_app::AppSink>().unwrap();
        let frame = std::time::Duration::from_millis(20);
        let packet = [0xfc, 0xff, 0xfe];
        output.push(&packet).unwrap();
        output.conceal(frame);
        output.push(&packet).unwrap();
        output.source.end_of_stream().unwrap();
        let mut played = gst::ClockTime::ZERO;
        while let Some(sample) = sink.try_pull_sample(gst::ClockTime::from_seconds(5)) {
            played += sample.buffer().unwrap().duration().unwrap();
        }
        assert_eq!(played.mseconds(), 60);
    }
}
