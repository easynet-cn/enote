-- 录制前预热 UI：在录屏开始之前完成第一次 CG 点击，避免录制后首次点击延迟 30 秒才生效。
-- 用法: osascript warmup.applescript <gitX> <gitY> <dbX> <dbY>
-- 流程: 点 Git → 点 Database（恢复默认值），都不做状态断言，仅预热事件通道。

on run argv
    set gitX to (item 1 of argv) as integer
    set gitY to (item 2 of argv) as integer
    set dbX to (item 3 of argv) as integer
    set dbY to (item 4 of argv) as integer
    set scriptDir to POSIX path of ((path to me as text) & "::")
    set clickScript to scriptDir & "click-at.js"

    tell application "ENote" to activate
    delay 0.5

    do shell script "/usr/bin/osascript -l JavaScript " & quoted form of clickScript & " " & gitX & " " & gitY
    delay 0.8
    do shell script "/usr/bin/osascript -l JavaScript " & quoted form of clickScript & " " & dbX & " " & dbY
    delay 0.5
    return "warmed"
end run
