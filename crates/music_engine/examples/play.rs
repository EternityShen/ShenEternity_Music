use std::time::Duration;
use music_engine::{AudioSource, Player, PlaybackState};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "song.mp3".into());

    let mut player = Player::new()?;
    let info = player.load(AudioSource::from_path(&path))?;
    println!(
        "loaded: {} Hz, {} channels, duration {:?}",
        info.sample_rate, info.channels, info.duration
    );

    player.play()?;
    println!("playing ...");

    // 模拟一个可视化/控制循环：每 100 ms 读一次位置与波形
    for _ in 0..50 {
        std::thread::sleep(Duration::from_millis(100));
        let pos = player.position();
        let wave = player.waveform();
        let peak = wave.samples.iter().copied().fold(0.0f32, f32::max);
        println!("pos={:?} peak_waveform={peak:.2} state={:?}", pos, player.state());
        if player.state() == PlaybackState::Stopped {
            println!("playback finished");
            break;
        }
    }

    player.pause()?;
    println!("paused. press enter to resume...");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;

    player.resume()?;
    std::thread::sleep(Duration::from_secs(1));
    player.stop()?;
    println!("stopped.");
    Ok(())
}
