#!/usr/bin/env bash
# =============================================================================
# ShenEternityMusic deb 打包脚本
# 用法：./package.sh [版本号]
# 示例：./package.sh 0.1.0
# =============================================================================
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CRATE_NAME="shen_eternity_music"
BINARY_NAME="shen_eternity_music"

# 默认版本号，可通过参数覆盖
VERSION="${1:-0.1.0}"
ARCH="amd64"

DEB_NAME="${CRATE_NAME}_${VERSION}_${ARCH}.deb"
DEB_PATH="${PROJECT_DIR}/${DEB_NAME}"

BUILD_DIR="/tmp/${CRATE_NAME}-deb"

echo "============================================================="
echo "  ShenEternityMusic deb 打包脚本"
echo "  版本: ${VERSION}"
echo "  架构: ${ARCH}"
echo "============================================================="

# 检查必要工具
echo "[1/6] 检查必要工具..."
for tool in cargo ar tar gzip; do
    if ! command -v "$tool" &>/dev/null; then
        echo "  错误: 未找到命令 '$tool'，请先安装"
        exit 1
    fi
done

# 清理旧构建目录
echo "[2/6] 准备构建目录..."
rm -rf "${BUILD_DIR}"
mkdir -p "${BUILD_DIR}/DEBIAN"
mkdir -p "${BUILD_DIR}/usr/bin"
mkdir -p "${BUILD_DIR}/usr/share/applications"
mkdir -p "${BUILD_DIR}/usr/share/icons/hicolor/256x256/apps"
mkdir -p "${BUILD_DIR}/usr/share/pixmaps"

# 编译 release 版本
echo "[3/6] 编译 release 版本..."
cd "${PROJECT_DIR}"
cargo build --release -p "${CRATE_NAME}"

# 复制二进制文件
echo "[4/6] 复制文件..."
cp "${PROJECT_DIR}/target/release/${BINARY_NAME}" "${BUILD_DIR}/usr/bin/${BINARY_NAME}"
chmod 755 "${BUILD_DIR}/usr/bin/${BINARY_NAME}"

# 复制图标
if [ -f "${PROJECT_DIR}/crates/${CRATE_NAME}/assets/icon.png" ]; then
    cp "${PROJECT_DIR}/crates/${CRATE_NAME}/assets/icon.png" \
        "${BUILD_DIR}/usr/share/icons/hicolor/256x256/apps/${CRATE_NAME}.png"
    cp "${PROJECT_DIR}/crates/${CRATE_NAME}/assets/icon.png" \
        "${BUILD_DIR}/usr/share/pixmaps/${CRATE_NAME}.png"
    chmod 644 "${BUILD_DIR}/usr/share/icons/hicolor/256x256/apps/${CRATE_NAME}.png"
    chmod 644 "${BUILD_DIR}/usr/share/pixmaps/${CRATE_NAME}.png"
else
    echo "  警告: 未找到 icon.png，跳过图标复制"
fi

# 生成 desktop 文件
echo "[5/6] 生成 desktop 文件..."
cat > "${BUILD_DIR}/usr/share/applications/${CRATE_NAME}.desktop" << DESKTOP
[Desktop Entry]
Name=ShenEternityMusic
Comment=Shen Eternity Music Player
Exec=${BINARY_NAME}
Icon=${CRATE_NAME}
Type=Application
Categories=Audio;AudioVideo;Player;
Terminal=false
StartupNotify=true
Keywords=music;audio;player;
MimeType=audio/mpeg;audio/flac;audio/ogg;audio/wav;audio/x-wav;audio/mp4;audio/aac;
DESKTOP
chmod 644 "${BUILD_DIR}/usr/share/applications/${CRATE_NAME}.desktop"

# 生成 control 文件（放在 DEBIAN/ 目录下）
echo "[6/6] 生成 control 文件..."
cat > "${BUILD_DIR}/DEBIAN/control" << CONTROL
Package: ${CRATE_NAME}
Version: ${VERSION}
Section: sound
Priority: optional
Architecture: ${ARCH}
Maintainer: Shen <shen@shen.com>
Description: ShenEternityMusic - A Rust-based music player
 A modern music player built with Rust and iced GUI framework.
 Supports MP3, FLAC, M4A, OGG, WAV, AAC, OPUS, WMA formats.
 Features music library scanning, album art display, lyrics display,
 playback control, play/pause, seek, play mode (single/list cycle),
 keyboard shortcuts, and configurable background image.
Homepage: https://github.com/EternityShen/ShenEternity_Music
CONTROL
chmod 644 "${BUILD_DIR}/DEBIAN/control"

# debian-binary
echo "2.0" > "${BUILD_DIR}/debian-binary"
chmod 644 "${BUILD_DIR}/debian-binary"

# 打包控制文件：控制文件应直接在归档根目录下（不带 DEBIAN/ 前缀）
# dpkg 期望 control.tar.gz 解压后直接看到 control 文件
echo ""
echo "正在打包 deb..."
cd "${BUILD_DIR}"
tar czf control.tar.gz -C DEBIAN control
tar czf data.tar.gz -C . usr/
ar r "${DEB_PATH}" debian-binary control.tar.gz data.tar.gz

echo ""
echo "============================================================="
echo "  打包完成！"
echo "  deb 包路径: ${DEB_PATH}"
echo "  文件大小:   $(du -h "${DEB_PATH}" | cut -f1)"
echo "============================================================="
echo ""
echo "安装命令:"
echo "  sudo dpkg -i ${DEB_PATH}"
echo ""
echo "卸载命令:"
echo "  sudo dpkg -r ${CRATE_NAME}"
echo ""
