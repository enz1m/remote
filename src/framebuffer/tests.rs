//! Frame policy: admission ceilings, retention bounds, generation and ordering
//! refusal, and display-to-remote pointer mapping.

use super::*;
use enzui_iced_core::frame_plan::FrameSeq;
use enzui_iced_core::media::Generation;

fn bytes(width: u32, height: u32) -> FrameBytes {
    FrameBytes::new(vec![0x7F; width as usize * height as usize * 4])
}

#[test]
fn a_framebuffer_past_any_ceiling_is_refused_and_a_real_desktop_is_not() {
    let seq = FrameSeq(0);
    let generation = Generation::FIRST;

    assert!(matches!(
        admit(generation, seq, 0, 1080, FrameBytes::new(Vec::new())),
        Err(FrameRefusal::OverLimit(DecodeVerdict::ZeroDimension { .. })),
    ));

    // The other edge is small enough that the area and byte ceilings are not what
    // refuses it.
    assert!(
        matches!(
            admit(generation, seq, 8193, 4, FrameBytes::new(Vec::new())),
            Err(FrameRefusal::OverLimit(DecodeVerdict::WidthTooLarge { .. })),
        ),
        "the width ceiling must be the one that refuses an over-wide frame",
    );
    assert!(
        matches!(
            admit(generation, seq, 4, 8193, FrameBytes::new(Vec::new())),
            Err(FrameRefusal::OverLimit(
                DecodeVerdict::HeightTooLarge { .. }
            )),
        ),
        "…and the height ceiling an over-tall one",
    );

    assert!(
        matches!(
            admit(generation, seq, 8192, 8192, FrameBytes::new(Vec::new())),
            Err(FrameRefusal::OverLimit(DecodeVerdict::TooManyPixels { .. })),
        ),
        "two legal edges can still multiply past the area ceiling",
    );

    // Control: a 4K desktop is admitted. Every refused case above passed an empty
    // buffer and was rejected on geometry alone.
    let frame = admit(generation, seq, 3840, 2160, bytes(3840, 2160))
        .expect("a 3840x2160 desktop is the size this build is scaled for");
    assert_eq!((frame.width(), frame.height()), (3840, 2160));
    assert_eq!(
        frame.byte_len(),
        3840 * 2160 * 4,
        "the admitted frame keeps its own buffer, untouched",
    );
}

#[test]
fn a_buffer_that_disagrees_with_its_geometry_is_refused() {
    let short = admit(Generation::FIRST, FrameSeq(0), 64, 64, bytes(64, 1));
    assert!(
        matches!(
            short,
            Err(FrameRefusal::Malformed(
                enzui_iced_core::media::FrameFormatError::BufferSizeMismatch { .. }
            )),
        ),
        "a short buffer must be refused, got {short:?}",
    );

    let long = admit(Generation::FIRST, FrameSeq(0), 64, 64, bytes(64, 128));
    assert!(
        matches!(long, Err(FrameRefusal::Malformed(_))),
        "an over-long buffer is equally a disagreement, got {long:?}",
    );

    // Control: the exact length is admitted.
    assert!(admit(Generation::FIRST, FrameSeq(0), 64, 64, bytes(64, 64)).is_ok());
}
