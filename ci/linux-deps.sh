#!/usr/bin/env bash
# CI 辅助脚本：安装 Tauri Linux 系统依赖（Ubuntu）
# 默认只装测试门禁（fmt / clippy / cargo test）编译所需的 libwebkit2gtk-4.1-dev；
# 传 --bundle 时额外安装安装包打包（release.yml）所需的 librsvg2-dev、patchelf、libayatana-appindicator3-dev。
set -euo pipefail

export DEBIAN_FRONTEND=noninteractive

# ForceIPv4 避免 IPv6 路由超时挂起；--no-install-recommends 跳过大量推荐包（LLVM/文档等）
# 缩短 apt 下载与解压时间；网络超时 20 秒便于快速重试
APT_OPTS=(-o Acquire::ForceIPv4=true -o Acquire::http::Timeout=20 -o Acquire::https::Timeout=20)

PACKAGES=(libwebkit2gtk-4.1-dev)
if [[ "${1:-}" == "--bundle" ]]; then
	PACKAGES+=(librsvg2-dev patchelf libayatana-appindicator3-dev)
fi

sudo apt-get "${APT_OPTS[@]}" update

for attempt in 1 2 3; do
	if sudo apt-get "${APT_OPTS[@]}" install -y --no-install-recommends "${PACKAGES[@]}"; then
		exit 0
	fi
	echo "apt-get install 第 ${attempt} 次失败，5 秒后重试…" >&2
	sleep 5
done

echo "apt-get install 多次重试仍失败" >&2
exit 1
