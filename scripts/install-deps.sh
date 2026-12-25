#!/usr/bin/env bash
# NiceIME 运行时依赖安装脚本（Debian 系 / RedHat 系）
#
# 应用内“一键部署”会自动完成同样的依赖安装；此脚本供离线环境、
# 首次手动部署或构建打包前准备主机环境使用。
#
# 用法：
#   ./scripts/install-deps.sh                 安装 Rime 运行时依赖
#   ./scripts/install-deps.sh --with-fcitx4   额外安装 Fcitx 4 + Rime（旧桌面环境）
#   ./scripts/install-deps.sh --build-deps    额外安装 Tauri 2 构建与打包依赖
#   ./scripts/install-deps.sh --dry-run       仅打印将执行的命令
set -euo pipefail

WITH_FCITX4=0
BUILD_DEPS=0
DRY_RUN=0

usage() {
  sed -n '2,14p' "$0" | sed 's/^# \{0,1\}//'
}

for arg in "$@"; do
  case "$arg" in
    --with-fcitx4) WITH_FCITX4=1 ;;
    --build-deps) BUILD_DEPS=1 ;;
    --dry-run) DRY_RUN=1 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "未知参数：$arg" >&2; usage >&2; exit 2 ;;
  esac
done

if [ ! -r /etc/os-release ]; then
  echo "无法读取 /etc/os-release，无法识别发行版。" >&2
  exit 1
fi

# shellcheck disable=SC1091
. /etc/os-release
ID_LC="$(printf '%s' "${ID:-}" | tr '[:upper:]' '[:lower:]')"
ID_LIKE_LC="$(printf '%s' "${ID_LIKE:-}" | tr '[:upper:]' '[:lower:]')"
TOKENS="$ID_LC $ID_LIKE_LC"

FAMILY="unknown"
for token in $TOKENS; do
  case "$token" in
    debian|ubuntu|linuxmint|pop|elementary|zorin|kali|raspbian|deepin|devuan|neon|trisquel|mx|parrot)
      FAMILY="debian"; break ;;
    rhel|fedora|centos|rocky|almalinux|ol|oracle|eurolinux|scientific|springdale|circle|navy|tencentos)
      FAMILY="rhel"; break ;;
  esac
done

if [ "$FAMILY" = "unknown" ]; then
  echo "当前发行版（${PRETTY_NAME:-$ID_LC}）不属于 Debian 系或 RedHat 系，脚本无法继续。" >&2
  exit 1
fi

if [ "$(id -u)" -eq 0 ]; then
  SUDO=""
elif command -v sudo >/dev/null 2>&1; then
  SUDO="sudo"
else
  echo "需要 root 权限（未找到 sudo）。请以 root 身份运行本脚本。" >&2
  exit 1
fi

run() {
  if [ "$DRY_RUN" -eq 1 ]; then
    printf '[dry-run]'
    printf ' %q' "$@"
    printf '\n'
  else
    "$@"
  fi
}

# 逐个安装可选包：缺失时给出提示但不中断。
run_optional() {
  local mgr="$1"; shift
  local pkg
  for pkg in "$@"; do
    if [ "$DRY_RUN" -eq 1 ]; then
      run "$mgr" install -y "$pkg"
    elif ! "$SUDO" "$mgr" install -y "$pkg" >/dev/null 2>&1; then
      echo "  · 可选包 $pkg 安装失败，已跳过（不影响核心功能）。" >&2
    else
      echo "  · 已安装可选包 $pkg"
    fi
  done
}

echo "检测到 ${PRETTY_NAME:-$ID_LC}（$FAMILY 系）。"

if [ "$FAMILY" = "debian" ]; then
  PM="apt-get"
  CORE_PKGS=(
    librime-bin rime-prelude rime-data-luna-pinyin
    fcitx5 fcitx5-rime
    ibus ibus-rime
    librime-plugin-lua libopencc-data
  )
  OPTIONAL_PKGS=(
    fcitx5-frontend-gtk3 fcitx5-frontend-gtk4
    fcitx5-frontend-qt5 fcitx5-frontend-qt6 fcitx5-config-qt
  )
  FCITX4_PKGS=(fcitx fcitx-rime fcitx-frontend-gtk3 fcitx-frontend-gtk4 fcitx-frontend-qt5)
  BUILD_PKGS=(
    build-essential curl wget file
    libwebkit2gtk-4.1-dev libxdo-dev libssl-dev
    libayatana-appindicator3-dev librsvg2-dev patchelf rpm
  )
else
  if command -v dnf >/dev/null 2>&1; then PM="dnf"; else PM="yum"; fi
  CORE_PKGS=(
    librime librime-tools librime-lua
    fcitx5 fcitx5-rime
    ibus ibus-rime
    opencc
  )
  OPTIONAL_PKGS=(fcitx5-gtk fcitx5-qt fcitx5-autostart fcitx5-configtool)
  FCITX4_PKGS=(fcitx fcitx-rime)
  BUILD_PKGS=(
    gcc gcc-c++ make curl wget file openssl-devel
    webkit2gtk4.1-devel libappindicator-gtk3-devel librsvg2-devel patchelf rpm
  )

  # RHEL / Rocky / Alma 等需要 EPEL 与 CRB 才能找到 fcitx5-rime、librime-lua 等包。
  if [ "$ID_LC" != "fedora" ]; then
    echo "==> 启用 EPEL 与 CRB（尽力而为）"
    run "$SUDO" "$PM" install -y epel-release || echo "  · epel-release 安装失败，继续尝试。" >&2
    run "$SUDO" "$PM" install -y dnf-plugins-core || echo "  · dnf-plugins-core 安装失败，继续尝试。" >&2
    if [ "$PM" = "dnf" ]; then
      run "$SUDO" dnf config-manager --set-enabled crb || echo "  · 启用 CRB 失败（Fedora 或旧版本可能无此仓库）。" >&2
    fi
  fi
fi

echo "==> 刷新软件源索引"
if [ "$FAMILY" = "debian" ]; then
  run "$SUDO" apt-get update
fi

echo "==> 安装核心运行时依赖"
if [ "$FAMILY" = "debian" ]; then
  run "$SUDO" apt-get install -y --no-install-recommends "${CORE_PKGS[@]}"
else
  run "$SUDO" "$PM" install -y "${CORE_PKGS[@]}"
fi

echo "==> 安装桌面输入法前端与配置工具（可选）"
if [ "$FAMILY" = "debian" ]; then
  run_optional apt-get "${OPTIONAL_PKGS[@]}"
else
  run_optional "$PM" "${OPTIONAL_PKGS[@]}"
fi

if [ "$WITH_FCITX4" -eq 1 ]; then
  echo "==> 安装 Fcitx 4 + Rime（可选）"
  if [ "$FAMILY" = "debian" ]; then
    run "$SUDO" apt-get install -y --no-install-recommends "${FCITX4_PKGS[@]}"
  else
    run_optional "$PM" "${FCITX4_PKGS[@]}"
  fi
fi

if [ "$BUILD_DEPS" -eq 1 ]; then
  echo "==> 安装 Tauri 2 构建 / 打包依赖"
  if [ "$FAMILY" = "debian" ]; then
    run "$SUDO" apt-get install -y --no-install-recommends "${BUILD_PKGS[@]}"
  else
    if [ "$PM" = "dnf" ] && [ "$DRY_RUN" -eq 0 ]; then
      "$SUDO" dnf group install -y "Development Tools" || true
    elif [ "$DRY_RUN" -eq 1 ]; then
      run "$SUDO" "$PM" group install -y "Development Tools"
    fi
    run "$SUDO" "$PM" install -y "${BUILD_PKGS[@]}"
  fi
fi

echo
echo "完成。现在可以在 NiceIME 中点击“一键部署”，或运行以下命令核对："
echo "  rime_deployer --build --version    # 应输出版本信息"
echo "  fc-list :lang=zh | head            # 确认中文字体可用"
