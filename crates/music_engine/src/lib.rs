pub mod decoder;
pub mod error;
pub mod player;
pub mod source;
pub mod waveform;

pub use decoder::{AudioInfo, DecodedFrame, Decoder};
pub use error::{MusicError, Result};
pub use player::{PlaybackState, Player};
pub use source::{AudioSource, MediaSource};
pub use waveform::{WaveformRing, WaveformSnapshot, WaveformWriter};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_source_constructors() {
        let bytes = b"fake-audio-bytes".to_vec();
        let from_bytes = AudioSource::from_bytes(bytes.clone());
        let from_slice = AudioSource::from_slice(b"fake-audio-bytes");

        match from_bytes {
            AudioSource::Bytes(b) => assert_eq!(b, bytes),
            _ => panic!("expected Bytes variant"),
        }
        match from_slice {
            AudioSource::Bytes(b) => assert_eq!(b, bytes),
            _ => panic!("expected Bytes variant"),
        }
    }

    #[test]
    fn playback_state_transitions() {
        assert_eq!(PlaybackState::Stopped as u8, 0);
        assert_eq!(PlaybackState::Playing as u8, 1);
        assert_eq!(PlaybackState::Paused as u8, 2);
        assert_eq!(PlaybackState::from(1), PlaybackState::Playing);
        assert_eq!(PlaybackState::from(99), PlaybackState::Stopped);
    }

    #[test]
    fn waveform_ring_snapshot_order() {
        let mut ring = WaveformRing::new(8);
        ring.push(0.25);
        ring.push(0.75);
        let snap = ring.snapshot();
        assert_eq!(snap.len(), 8);
        // 最旧的在开头，最新的在它后面
        assert_eq!(snap[0], 0.25);
        assert_eq!(snap[1], 0.75);
        assert!(snap[2..].iter().all(|&v| v == 0.0));

        // 填满后环绕覆盖
        for v in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8] {
            ring.push(v);
        }
        let snap = ring.snapshot();
        assert_eq!(snap, vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8]);
    }

    #[test]
    fn waveform_writer_snapshot() {
        let writer = WaveformWriter::new(16, 44100);
        writer.push(0.5);
        let snap = writer.snapshot();
        assert_eq!(snap.points, 16);
        assert_eq!(snap.sample_rate, 44100);
        assert_eq!(snap.samples[0], 0.5);
    }

    #[test]
    fn player_new_is_stopped() {
        let player = Player::new().unwrap();
        assert_eq!(player.state(), PlaybackState::Stopped);
        assert!(!player.is_loaded());
        assert_eq!(player.position(), std::time::Duration::ZERO);
        assert_eq!(player.duration(), None);
    }
}
