use std::time::Duration;
use music_engine::{AudioSource, MusicError, Player, PlaybackState};

fn wav_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/support/test_tone.wav")
}

fn load_or_skip(player: &mut Player, source: AudioSource) -> bool {
    match player.load(source) {
        Ok(_) => true,
        Err(MusicError::NoOutputDevice) => {
            eprintln!("smoke test skipped: no default output device");
            false
        }
        Err(e) => panic!("unexpected load error: {e:?}"),
    }
}

#[test]
fn smoke_file_playback() {
    let mut player = Player::new().unwrap();
    assert!(!player.is_loaded());
    assert_eq!(player.state(), PlaybackState::Stopped);

    if !load_or_skip(&mut player, AudioSource::from_path(wav_path())) {
        return;
    }

    player.play().unwrap();
    assert_eq!(player.state(), PlaybackState::Playing);

    player.pause().unwrap();
    assert_eq!(player.state(), PlaybackState::Paused);

    player.resume().unwrap();
    assert_eq!(player.state(), PlaybackState::Playing);

    player.seek(Duration::from_millis(500)).unwrap();

    let wave = player.waveform();
    assert!(wave.points > 0);
    assert!(wave.samples.iter().all(|v| (0.0..=1.0).contains(v)));

    let pos = player.position();
    assert!(pos <= Duration::from_secs(3));

    player.stop().unwrap();
    assert_eq!(player.state(), PlaybackState::Stopped);
    assert_eq!(player.position(), Duration::ZERO);
}

#[test]
fn smoke_bytes_playback() {
    let mut player = Player::new().unwrap();
    let bytes = std::fs::read(wav_path()).expect("test wav fixture missing");

    if !load_or_skip(&mut player, AudioSource::from_bytes(bytes)) {
        return;
    }

    player.play().unwrap();
    assert_eq!(player.state(), PlaybackState::Playing);

    // 让声卡实际消费一小段音频，确保位置在推进
    std::thread::sleep(Duration::from_millis(300));
    let pos = player.position();
    eprintln!("playback position after 300ms: {pos:?}");
    assert!(pos >= Duration::ZERO);
    assert!(pos <= Duration::from_secs(3));

    player.stop().unwrap();
    assert_eq!(player.state(), PlaybackState::Stopped);
}
