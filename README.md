# ShenEternity_Music

[![Rust](https://img.shields.io/badge/language-Rust_2024-orange.svg)](https://www.rust-lang.org/)
[![License: AGPL v3](https://img.shields.io/badge/License-AGPL_v3-blue.svg)](https://www.gnu.org/licenses/agpl-3.0)
[![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20Windows-lightgrey.svg)]()

**ShenEternity_Music** 是一款基于 Rust 开发的轻量级跨平台本地音乐播放器。
---
## 技术栈
  * **GUI 框架**：[Iced](https://github.com/iced-rs/iced) (0.14)
  * **音频引擎**：cpal + symphonia

## 运行图
![home](./photo/Home.png)
![play](./photo/Play.png)

## 使用
### 本地音乐库结构
```tree
shen@EternityArch ~/Music> tree
.
├── K歌之王 (粤语版)-陈奕迅
│   ├── 陈奕迅 - K歌之王.flac
│   └── 陈奕迅 - K歌之王.lrc
├── 一路向北-周杰伦
│   ├── 周杰伦 - 一路向北.flac
│   └── 周杰伦 - 一路向北.lrc
├── 七里香-周杰伦
│   ├── 周杰伦 - 七里香.flac
│   └── 周杰伦 - 七里香.lrc
├── 兰亭序-周杰伦
│   ├── 周杰伦 - 兰亭序.flac
│   └── 周杰伦 - 兰亭序.lrc
├── 其实-薛之谦
│   ├── 薛之谦 - 其实.flac
│   └── 薛之谦 - 其实.lrc
├── 十面埋伏-陈奕迅
│   ├── 陈奕迅 - 十面埋伏.flac
│   └── 陈奕迅 - 十面埋伏.lrc
```

## 赞助
![zz_wechat](./crates/shen_eternity_music/assets/zz_wechat.png) ![zz_zfb](./crates/shen_eternity_music/assets/zz_zfb.jpg)

## 开源许可

本项目使用 **GNU Affero General Public License v3.0 (AGPL-3.0)** 协议开源。
完整协议文本请参阅项目根目录下的 [LICENSE](LICENSE) 文件。
