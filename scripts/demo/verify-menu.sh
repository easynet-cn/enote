#!/usr/bin/env bash
# 单独验证：ENote 主界面下，点击 TAGS 行的 ☰ 菜单是否真的展开。
# 用法：在已授权的终端运行（脚本会自己激活并恢复窗口）：
#   bash /Users/terry/work/gitee/enote/scripts/demo/verify-menu.sh
# 输出：窗口状态 + 点击前后截图 + AX 树摘要

set -uo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

echo "==> 激活 ENote 并恢复窗口"
open -a /Applications/ENote.app
sleep 1.2
osascript -e 'tell application "ENote" to activate' 2>&1
sleep 0.6

# 恢复最小化窗口（之前 maximize 曾误点最小化按钮）
osascript <<'AS' 2>&1
tell application "System Events"
    tell process "ENote"
        try
            set win to window 1
            if (value of attribute "AXMinimized" of win) is true then
                set value of attribute "AXMinimized" of win to false
                return "restored from minimized"
            end if
            return "window visible"
        on error errMsg
            return "no window: " & errMsg
        end try
    end tell
end tell
AS
sleep 0.8

echo "==> 确保窗口全屏（坐标按 2560x1440 全屏测算）"
zoom_mode=$(osascript "$SCRIPT_DIR/maximize.applescript" 2>&1 || true)
echo "    窗口状态: $zoom_mode"
sleep 0.5

echo "==> 前置状态截图 → /tmp/enote-menu-before.png"
screencapture -x /tmp/enote-menu-before.png

echo "==> 当前 AX 树（点击前）"
osascript -l JavaScript "$ROOT/scripts/demo/inspect-ax.js" > /tmp/enote-ax-before.txt 2>&1
head -30 /tmp/enote-ax-before.txt

echo "==> 点击 TAGS ☰ (233,537) [CoreGraphics]"
osascript -l JavaScript "$SCRIPT_DIR/click-at.js" 233 537
sleep 1.0

echo "==> 截图 → /tmp/enote-menu-test.png"
screencapture -x /tmp/enote-menu-test.png

echo "==> AX 树摘要（含 Add 项则菜单已展开）"
osascript -l JavaScript "$ROOT/scripts/demo/inspect-ax.js" > /tmp/enote-ax.txt 2>&1
grep -iE 'add|添加|button|AXButton' /tmp/enote-ax.txt | head -40 || echo "(未找到相关元素)"

echo "==> 完整 AX 树 → /tmp/enote-ax.txt ($(wc -l < /tmp/enote-ax.txt | tr -d ' ') 行)"
