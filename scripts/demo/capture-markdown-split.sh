#!/usr/bin/env bash
# 截取 Markdown 分屏编辑器的使用手册 / 公众号配图
#
# 用法:
#   bash scripts/demo/capture-markdown-split.sh
#
# 前置条件（需用户手动完成一次，脚本不代为配置）:
#   1. 系统设置 → 隐私与安全性 → 屏幕录制：勾选运行本脚本的终端
#   2. 系统设置 → 隐私与安全性 → Device Control and Data Access：
#      勾选运行本脚本的终端（授权后需重启终端才生效）
#   3. 应用已安装到 /Applications/ENote.app
#   4. 屏幕 2560x1440，ENote 全屏无菜单栏/Dock
#
# 注意：本脚本不清理任何用户数据；如需从 SetupWizard 开始的干净流程，
#       请另行使用 record-demo.sh（它会删除 profiles 与数据库）。

set -euo pipefail

cd "$(dirname "$0")/../.."
ROOT="$(pwd)"
SCRIPT_DIR="$ROOT/scripts/demo"
OUT="$ROOT/doc/wechat/assets/markdown-split.png"
FFMPEG="${FFMPEG:-/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg}"

# ---- 实测坐标（2560x1440 真全屏，2026-12-20 校准）----
FULLSCREEN_ZOOM_X=62
FULLSCREEN_ZOOM_Y=45
TYPE_DROPDOWN_X=705
TYPE_DROPDOWN_Y=42
MARKDOWN_OPTION_X=665
MARKDOWN_OPTION_Y=64
TITLE_INPUT_X=900
TITLE_INPUT_Y=99
SOURCE_PANE_X=900
SOURCE_PANE_Y=260
LAYOUT_HORIZONTAL_X=835
LAYOUT_HORIZONTAL_Y=44

MARKDOWN_SAMPLE='# 本地优先的笔记工具

数据存在自己的设备上，用 Markdown 写，随时能导出。

- 富文本 + Markdown 双模式
- Git 仓库存纯文本
- AES-256-GCM 加密'

click() {
  osascript -l JavaScript "$SCRIPT_DIR/click-at.js" "$1" "$2" >/dev/null
}
key() {
  osascript -l JavaScript "$SCRIPT_DIR/cg-input.js" key "$1" >/dev/null
}
cmd() {
  osascript -l JavaScript "$SCRIPT_DIR/cg-input.js" cmd "$1" >/dev/null
}
paste_text() {
  osascript -l JavaScript "$SCRIPT_DIR/cg-input.js" paste "$1" >/dev/null
}

echo "==> 前置检查"
[[ -d /Applications/ENote.app ]] || { echo "ENote.app 不存在" >&2; exit 1; }
command -v osascript >/dev/null || { echo "osascript 不可用" >&2; exit 1; }
mkdir -p "$(dirname "$OUT")"

echo "==> 激活 ENote"
open -a /Applications/ENote.app
sleep 4

echo "==> 确保真全屏"
if osascript -l JavaScript "$SCRIPT_DIR/is-frontmost.js" 2>/dev/null | grep -q yes; then
  echo "    已在前台"
else
  osascript -e 'tell application "ENote" to activate' >/dev/null
  sleep 0.5
fi

# 真全屏判定：取样左上角与底部，真全屏时两处都是应用浅色背景；
# 有菜单栏/Dock 时会取到深色像素。阈值沿用 record-demo.sh 的 410。
is_fullscreen() {
  local top=/tmp/enote-fs-top.png bottom=/tmp/enote-fs-bottom.png png sum
  /usr/sbin/screencapture -x -R 0,0,8,8 "$top" >/dev/null 2>&1 || return 1
  /usr/sbin/screencapture -x -R 1276,1432,8,8 "$bottom" >/dev/null 2>&1 || return 1
  for png in "$top" "$bottom"; do
    sum=$("$FFMPEG" -v error -y -i "$png" -frames:v 1 -f rawvideo -pix_fmt rgb24 - \
      | od -An -tu1 -N3 | awk 'NF {print $1+$2+$3; exit}')
    [[ -n "$sum" && "$sum" -gt 410 ]] || return 1
  done
  return 0
}

if is_fullscreen; then
  echo "    已经真全屏"
else
  click "$FULLSCREEN_ZOOM_X" "$FULLSCREEN_ZOOM_Y"
  sleep 2
fi

echo "==> 新建笔记"
cmd 45
sleep 1.5

echo "==> 切换内容类型为 Markdown"
click "$TYPE_DROPDOWN_X" "$TYPE_DROPDOWN_Y"
sleep 0.8
click "$MARKDOWN_OPTION_X" "$MARKDOWN_OPTION_Y"
sleep 1.2

echo "==> 填写标题"
click "$TITLE_INPUT_X" "$TITLE_INPUT_Y"
sleep 0.3
cmd 0
paste_text "本地优先笔记"
sleep 0.5

echo "==> 切换到水平分屏"
# 分屏时左侧源码面板为深色（RGB 和 < 300），单面板为白色（> 700）。
# 用像素采样判断，比 OCR 稳定；未生效则继续点，最多 4 次。
is_horizontal_split() {
  local png=/tmp/enote-split-probe.png sum
  /usr/sbin/screencapture -x -R 1500,500,8,8 "$png" >/dev/null 2>&1 || return 1
  sum=$("$FFMPEG" -v error -y -i "$png" -frames:v 1 -f rawvideo -pix_fmt rgb24 - \
    | od -An -tu1 -N3 | awk 'NF {print $1+$2+$3; exit}')
  [[ -n "$sum" && "$sum" -lt 300 ]]
}

for attempt in 1 2 3 4; do
  if is_horizontal_split; then
    echo "    分屏已生效（第 $attempt 次检测）"
    break
  fi
  click "$LAYOUT_HORIZONTAL_X" "$LAYOUT_HORIZONTAL_Y"
  sleep 1.2
done

echo "==> 在源码区填写示例内容"
click "$SOURCE_PANE_X" "$SOURCE_PANE_Y"
sleep 0.3
cmd 0
paste_text "$MARKDOWN_SAMPLE"
sleep 1.5

echo "==> 保存"
cmd 1
sleep 1

# 保存会触发编辑器重渲染，可能退回单面板；截图前再次确保分屏。
echo "==> 截图前确认分屏状态"
for attempt in 1 2 3 4; do
  if is_horizontal_split; then
    echo "    分屏已生效"
    break
  fi
  click "$LAYOUT_HORIZONTAL_X" "$LAYOUT_HORIZONTAL_Y"
  sleep 1.2
done

/usr/sbin/screencapture -x "$OUT"

echo "==> 完成：$OUT"
echo "    提示：脚本不退出 ENote，也不清理数据。"
