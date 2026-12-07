#!/usr/bin/env bash
# 一键录制 README 动态演示（双语）
#
# 用法:
#   bash scripts/demo/record-demo.sh              # 录制 en + zh 两套
#   bash scripts/demo/record-demo.sh --locale en  # 只录英文
#   bash scripts/demo/record-demo.sh --locale zh  # 只录中文
#   bash scripts/demo/record-demo.sh --calibrate  # 校准模式：每 2 秒打印鼠标坐标
#
# 前置条件（需用户手动完成一次，脚本不代为配置）:
#   1. 系统设置 → 隐私与安全性 → 屏幕录制：勾选运行本脚本的终端
#   2. 系统设置 → 隐私与安全性 → Device Control and Data Access（macOS 27 的旧「辅助功能」）：
#      勾选运行本脚本的终端（授权后需重启该终端才生效；未授权时点击/最大化都会失败）
#   3. 应用已安装到 /Applications/ENote.app；配置目录已清空，首次启动进 SetupWizard
#   4. 屏幕 2560x1440，ENote 全屏无菜单栏（config.sh 坐标基于此布局）
#   5. 首次运行前用 --calibrate 校准 config.sh 里的坐标

set -euo pipefail

cd "$(dirname "$0")/../.."
ROOT="$(pwd)"
SCRIPT_DIR="$ROOT/scripts/demo"

# shellcheck source=config.sh
source "$SCRIPT_DIR/config.sh"

FFMPEG="${FFMPEG:-/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg}"
RAW_DIR="$ROOT/.demo-raw"
LOCALES=("en-US" "zh-CN")
CALIBRATE=0

usage() { sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'; }

while [[ $# -gt 0 ]]; do
  case "$1" in
    --locale)
      case "${2:-}" in
        en|en-US) LOCALES=("en-US") ;;
        zh|zh-CN) LOCALES=("zh-CN") ;;
        *) echo "未知语言: ${2:-}（可用 en / zh）" >&2; exit 1 ;;
      esac
      shift 2 ;;
    --calibrate) CALIBRATE=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "未知参数: $1" >&2; usage; exit 1 ;;
  esac
done

if [[ $CALIBRATE -eq 1 ]]; then
  echo "校准模式：移动鼠标到目标位置，每 2 秒打印一次坐标；Ctrl+C 退出。"
  echo "（用 CoreGraphics 读取，无需辅助功能权限）"
  while true; do
    osascript -l JavaScript -e \
      'ObjC.import("CoreGraphics"); var e = $.CGEventCreate(null); var p = $.CGEventGetLocation(e); Math.round(p.x) + "," + Math.round(p.y)'
    sleep 2
  done
fi

echo "==> 检查依赖"
[[ -x "$FFMPEG" ]] || { echo "ffmpeg 不存在: $FFMPEG" >&2; exit 1; }
[[ -d "$APP_PATH" ]] || { echo "应用不存在: $APP_PATH" >&2; exit 1; }
command -v osascript >/dev/null || { echo "osascript 不可用" >&2; exit 1; }

mkdir -p "$RAW_DIR" "$ROOT/$ASSET_DIR" "$CHECKPOINT_DIR"

echo "==> 编译 UI 状态校验辅助程序（首次约 10 秒）"
if command -v swiftc >/dev/null 2>&1; then
  swiftc -O "$SCRIPT_DIR/ocr.swift" -o "$OCR_BIN"
  for lang in en-US zh-Hans; do
    wrapper="$RAW_DIR/ocr-${lang%%-*}"
    printf '#!/bin/sh\nENOTE_OCR_LANG=%s exec "%s" "$@"\n' "$lang" "$OCR_BIN" > "$wrapper"
    chmod +x "$wrapper"
  done
else
  echo "swiftc 不可用，UI 状态校验将跳过（失败时只能看检查点截图）" >&2
fi

ENOTE_BIN="$APP_PATH/Contents/MacOS/enote"
ENOTE_CFG="$HOME/Library/Application Support/net.easycloudcn.enote"

enote_pids() {
  pgrep -f "^$ENOTE_BIN( |$)" || true
}

wait_enote_exit() {
  local timeout="${1:-6}" i
  for ((i = 0; i < timeout * 2; i++)); do
    if [[ -z "$(enote_pids)" ]]; then return 0; fi
    sleep 0.5
  done
  return 1
}

# 必须先确保进程彻底退出，否则删掉的 db 会被残留进程重新打开/锁住。
stop_enote() {
  local pids
  pids=$(enote_pids)
  if [[ -z "$pids" ]]; then
    echo "    ENote 未运行"
    return 0
  fi
  echo "    ENote 正在运行（PID: $(echo "$pids" | tr '\n' ' ')）"

  echo "    方式1: AppleScript 优雅退出"
  osascript -e 'tell application "ENote" to quit' 2>/dev/null || true
  if wait_enote_exit 5; then return 0; fi

  echo "    方式2: SIGTERM"
  pkill -f "^$ENOTE_BIN( |$)" 2>/dev/null || true
  if wait_enote_exit 5; then return 0; fi

  echo "    方式3: SIGKILL"
  pkill -9 -f "^$ENOTE_BIN( |$)" 2>/dev/null || true
  if wait_enote_exit 5; then return 0; fi

  echo "    无法退出 ENote（PID: $(enote_pids | tr '\n' ' ')），终止录制" >&2
  return 1
}

clean_enote_data() {
  if [[ -n "$(enote_pids)" ]]; then
    echo "    ENote 仍在运行，拒绝清理数据（避免进程重写 db）" >&2
    return 1
  fi
  echo "    清理 $ENOTE_CFG 下的 profiles.yml / profiles/ / enote.db*"
  if [[ -e "$ENOTE_CFG/profiles.yml" || -d "$ENOTE_CFG/profiles" || -e "$ENOTE_CFG/enote.db" ]]; then
    local backup="$RAW_DIR/config-backup-$(date +%Y%m%d-%H%M%S)"
    mkdir -p "$backup"
    cp -a "$ENOTE_CFG"/profiles.yml "$ENOTE_CFG"/profiles "$ENOTE_CFG"/enote.db* "$backup"/ 2>/dev/null || true
    echo "    旧配置/数据库已备份到 $backup"
  fi
  rm -f "$ENOTE_CFG/profiles.yml"
  rm -rf "$ENOTE_CFG/profiles"
  rm -f "$ENOTE_CFG/enote.db" "$ENOTE_CFG/enote.db-wal" "$ENOTE_CFG/enote.db-shm"

  local leftover=""
  [[ -e "$ENOTE_CFG/profiles.yml" ]] && leftover="$leftover profiles.yml"
  [[ -d "$ENOTE_CFG/profiles" ]] && leftover="$leftover profiles/"
  [[ -e "$ENOTE_CFG/enote.db" || -e "$ENOTE_CFG/enote.db-wal" || -e "$ENOTE_CFG/enote.db-shm" ]] && leftover="$leftover enote.db*"
  if [[ -n "$leftover" ]]; then
    echo "    清理失败，仍存在:$leftover" >&2
    return 1
  fi
  echo "    清理完成（配置与数据库均已移除）"
}

prepare_clean_start() {
  stop_enote || return 1
  clean_enote_data || return 1
}

activate_enote() {
  if [[ "$(osascript -l JavaScript "$SCRIPT_DIR/is-frontmost.js" 2>/dev/null || true)" == "yes" ]]; then
    return 0
  fi
  osascript -e 'tell application "ENote" to activate' >/dev/null 2>&1 || true
  sleep 0.8
}

# 真全屏判定：同时检查左上角菜单栏和底部 Dock。有菜单栏/Dock 时取样为深色
# （实测左上角 142+119+107=368、底部 134+124+116=374）；真全屏时为应用浅色背景
# （247+249+251=747 / 255+255+255=765）。弹窗遮罩会把全屏画面压暗到 ~450，
# 因此阈值取 410：既能识别遮罩下的全屏，也不会把菜单栏/Dock 误判为全屏。
is_fullscreen() {
  local top="$RAW_DIR/fullscreen-top.png" bottom="$RAW_DIR/fullscreen-bottom.png"
  /usr/sbin/screencapture -x -R 0,0,8,8 "$top" >/dev/null 2>&1 || return 1
  /usr/sbin/screencapture -x -R 1276,1432,8,8 "$bottom" >/dev/null 2>&1 || return 1
  local png sum
  for png in "$top" "$bottom"; do
    sum=$("$FFMPEG" -v error -y -i "$png" -frames:v 1 -f rawvideo -pix_fmt rgb24 - \
      | od -An -tu1 -N3 | awk 'NF {print $1+$2+$3; exit}')
    [[ -n "$sum" && "$sum" -gt 410 ]] || return 1
  done
  return 0
}

# 不再依赖 System Events 的 AXFullScreen 判定（权限被拒时会误判为未全屏）：
# 先用 AX 尝试放大窗口，再用 CG 点击绿色全屏按钮，每一步都用像素校验真全屏。
ensure_fullscreen() {
  local attempt
  for attempt in 1 2 3; do
    activate_enote
    if is_fullscreen; then
      echo "already-fullscreen"
      return 0
    fi
    if [[ $attempt -eq 1 ]]; then
      local ax_mode
      ax_mode=$(osascript "$SCRIPT_DIR/maximize.applescript" 2>&1 || true)
      echo "    AX 最大化尝试: $ax_mode"
      activate_enote
      if is_fullscreen; then
        echo "fullscreen-via-ax"
        return 0
      fi
    fi
    osascript -l JavaScript "$SCRIPT_DIR/click-at.js" \
      "$FULLSCREEN_ZOOM_X" "$FULLSCREEN_ZOOM_Y" >/dev/null 2>&1 || true
    sleep 1.5
    if is_fullscreen; then
      echo "fullscreen-via-cg-zoom"
      return 0
    fi
  done
  echo "无法进入真全屏：菜单栏或 Dock 仍可见，后续绝对坐标点击会全部落空" >&2
  return 1
}

# 语言切换不再依赖 System Events 的 AX 树（权限被拒会失败）：
# 直接 OCR 向导卡片，判断是否为英文；不是目标语言就点右上角语言按钮。
wizard_is_english() {
  local png="$RAW_DIR/locale-check.png" txt
  /usr/sbin/screencapture -x -R \
    "$WIZARD_CROP_X,$WIZARD_CROP_Y,$WIZARD_CROP_W,$WIZARD_CROP_H" \
    "$png" >/dev/null 2>&1 || return 1
  txt=$("$OCR_BIN" "$png" 2>/dev/null || true)
  [[ "$txt" == *"Backend Type"* ]]
}

ensure_locale() {
  local target="$1" i
  for i in 1 2 3; do
    if wizard_is_english; then
      if [[ "$target" == "en-US" ]]; then echo "english"; return 0; fi
    else
      if [[ "$target" == "zh-CN" ]]; then echo "chinese"; return 0; fi
    fi
    osascript -l JavaScript "$SCRIPT_DIR/click-at.js" \
      "$LANG_BTN_X" "$LANG_BTN_Y" >/dev/null 2>&1 || true
    sleep 1
  done
  echo "无法切换界面语言到 $target" >&2
  return 1
}

# 首次执行前先做一次全局清理，避免上一轮遗留的前台进程/旧数据。
echo "==> 预检：确保 ENote 已退出且数据已清空"
prepare_clean_start || exit 1

record_one() {
  local locale="$1"
  local suffix fallback
  if [[ "$locale" == "zh-CN" ]]; then
    suffix="zh-CN"; fallback="$FALLBACK_CLICKS_ZH"
  else
    suffix="en"; fallback="$FALLBACK_CLICKS_EN"
  fi
  local raw="$RAW_DIR/demo-$suffix.mov"

  echo "==> [$locale] 退出残留进程并清空配置（确保从 SetupWizard 开始）"
  prepare_clean_start || exit 1
  open -a "$APP_PATH"
  sleep 5

  echo "==> [$locale] 确保真全屏（菜单栏/Dock 消失）"
  local zoom_mode
  if ! zoom_mode=$(ensure_fullscreen); then
    stop_enote || true
    exit 1
  fi
  echo "    窗口状态: $zoom_mode"
  sleep 1

  # 预热必须在语言切换之前：进入全屏后的第一次 CG 点击会被吞掉，
  # 若先切语言，这次无效点击会落到语言按钮上，导致界面语言没切换。
  echo "==> [$locale] 预热 UI 点击通道（录制前完成，不进入视频）"
  osascript "$SCRIPT_DIR/warmup.applescript" \
    "$BACKEND_GIT_X" "$BACKEND_GIT_Y" "$BACKEND_DB_X" "$BACKEND_DB_Y" || true
  sleep 1

  echo "==> [$locale] 切换界面语言（OCR 判断 + CG 点击，不依赖辅助功能）"
  local lang_mode
  if ! lang_mode=$(ensure_locale "$locale"); then
    stop_enote || true
    exit 1
  fi
  echo "    界面语言: $lang_mode"
  sleep 0.5

  echo "==> [$locale] 开始录屏 → $raw"
  "$FFMPEG" -y -f avfoundation -framerate "$FPS" -i "$SCREEN_DEVICE:none" \
    -t "$MAX_DURATION" -c:v libx264 -preset ultrafast -pix_fmt yuv420p \
    "$raw" 2>"$RAW_DIR/ffmpeg-$suffix.log" &
  local rec_pid=$!
  sleep 1.5

  echo "==> [$locale] 驱动界面操作（SetupWizard 全流程）"
  # 生成坐标配置文件传给 AppleScript（参数多，避免 argv 错位）
  local cfg_file="$RAW_DIR/drive-ui-$suffix.cfg"
  : > "$cfg_file"
  local key ocr_for_locale="$OCR_BIN"
  if [[ "$locale" == "zh-CN" && -x "$RAW_DIR/ocr-zh" ]]; then
    ocr_for_locale="$RAW_DIR/ocr-zh"
  fi
  for key in "${DRIVE_UI_KEYS[@]}"; do
    if [[ "$key" == "OCR_BIN" ]]; then
      printf '%s=%s\n' "$key" "$ocr_for_locale" >> "$cfg_file"
    else
      printf '%s=%s\n' "$key" "${!key}" >> "$cfg_file"
    fi
  done
  if ! osascript "$SCRIPT_DIR/drive-ui.applescript" \
    "$locale" "$STEP_PAUSE" "$cfg_file"; then
    echo "==> [$locale] 界面驱动失败，停止录制并退出 ENote（保留检查点截图用于排查）" >&2
    kill -INT "$rec_pid" 2>/dev/null || true
    wait "$rec_pid" 2>/dev/null || true
    stop_enote || true
    exit 1
  fi

  kill -INT "$rec_pid" 2>/dev/null || true
  wait "$rec_pid" 2>/dev/null || true
  echo "==> [$locale] 录制完成: $raw"
}

for locale in "${LOCALES[@]}"; do
  record_one "$locale"
done

echo "==> 生成 GIF / MP4 并写入 README"
node "$SCRIPT_DIR/build-assets.mjs" "$RAW_DIR" "$ROOT/$ASSET_DIR"

echo "==> 退出 ENote"
stop_enote || echo "    警告：ENote 未能完全退出，请手动检查" >&2

echo "==> 完成。资产位于 $ASSET_DIR/，README 已更新。"
echo "==> 原始录屏保留在 $RAW_DIR/，确认效果后可手动删除。"
