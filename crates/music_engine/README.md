# music_engine

基于 [cpal](https://crates.io/crates/cpal) + [symphonia](https://crates.io/crates/symphonia) 的 Rust 音频播放引擎库。

- `cpal`：把 PCM 数据送到声卡（跨平台输出流）
- `symphonia`：把音频文件/字节解码成 `f32` PCM（MP3、FLAC、OGG、WAV、AAC/.aac、M4A/.m4a 等常见格式）

## 功能

- 从**磁盘文件**或**内存 `Vec<u8>`** 加载音频
- 播放 / 暂停 / 继续 / 停止
- **Seek** 到任意时间点
- 读取当前播放位置与总时长
- 读取**波形振幅包络**（0.0 ~ 1.0，用于音频可视化）

## 快速开始

```toml
# Cargo.toml
music_engine = { path = "../crates/music_engine" }
```

```rust
use std::time::Duration;
use music_engine::{AudioSource, Player};

let mut player = Player::new()?;

// 1. 从文件加载
let info = player.load(AudioSource::from_path("song.mp3"))?;
println!("{:?} Hz, {} 声道, 时长 {:?}", info.sample_rate, info.channels, info.duration);

// 2. 从内存字节加载（例如网络下载后的 Vec<u8>）
// let info = player.load(AudioSource::from_bytes(download_bytes))?;

// 3. 播放
player.play()?;

// 4. 暂停 / 继续
player.pause()?;
player.resume()?;

// 5. Seek
player.seek(Duration::from_secs(30))?;

// 6. 位置与波形（用于可视化）
let pos = player.position();           // std::time::Duration
let waveform = player.waveform();      // WaveformSnapshot { samples: Vec<f32>, ... }

// 7. 停止
player.stop()?;
```

注意：`play`/`pause`/`resume`/`seek`/`stop` 需要 `&mut self`。

## 架构

```
AudioSource  ->  Decoder(symphonia)  ->  PCM 缓冲区  ->  cpal 输出流 -> 声卡
                                          ^
                                  后台解码线程（按需解码，缓冲满时等待）
```

波形数据在 cpal 回调中每块采一次混声峰值，存入固定容量的环形缓冲，`waveform()` 导出快照，适合 UI 线程按帧读取。

## 示例

```bash
cargo run --example play <音频文件路径>
```

> **注意**：本环境中 `~/.cargo` 是只读的，cargo 需要一个可写的 `CARGO_HOME` 来解压依赖。工作区内已预置 `.cargo_home`，使用前请先导出：
> ```bash
> export CARGO_HOME="$PWD/.cargo_home"
> cargo run --example play <音频文件路径>
> ```
> 在普通可写的系统环境中，直接使用 `cargo` 即可，无需此设置。

## 许可

同工作区（MIT / Apache-2.0，见根目录 LICENSE）。
