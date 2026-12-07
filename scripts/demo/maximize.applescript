-- 确保 ENote 窗口处于全屏状态（若已全屏则不动）
-- macOS 红绿灯：button 1=关闭 / 2=全屏(AXFullScreenButton) / 3=最小化
-- 之前误点 button 3 把窗口最小化，改为按 AX 子角色找全屏按钮。
-- 加强：点击后验证 AXFullScreen，未生效则用 Ctrl+Cmd+F 快捷键兜底。

tell application "ENote" to activate
delay 0.5

tell application "System Events"
    tell process "ENote"
        try
            set win to window 1

            -- 恢复被最小化的窗口
            if (value of attribute "AXMinimized" of win) is true then
                set value of attribute "AXMinimized" of win to false
                delay 0.6
            end if

            -- 已全屏：按钮会从无障碍树消失，先判断再找按钮
            if (value of attribute "AXFullScreen" of win) is true then
                return "already-maximized"
            end if

            -- 方式1：点击绿色全屏按钮
            set zoomButton to missing value
            repeat with btn in buttons of win
                if (subrole of btn) is "AXFullScreenButton" then
                    set zoomButton to contents of btn
                    exit repeat
                end if
            end repeat
            if zoomButton is not missing value then
                click zoomButton
                delay 1
                if (value of attribute "AXFullScreen" of win) is true then
                    return "maximized-via-button"
                end if
            end if

            -- 方式2：快捷键 Ctrl+Cmd+F（macOS 原生全屏）
            keystroke "f" using {control down, command down}
            delay 1.2
            if (value of attribute "AXFullScreen" of win) is true then
                return "maximized-via-shortcut"
            end if

            -- 方式3：再点一次按钮（首次可能被权限弹窗吞掉）
            set zoomButton to missing value
            repeat with btn in buttons of win
                if (subrole of btn) is "AXFullScreenButton" then
                    set zoomButton to contents of btn
                    exit repeat
                end if
            end repeat
            if zoomButton is not missing value then
                click zoomButton
                delay 1
                if (value of attribute "AXFullScreen" of win) is true then
                    return "maximized-via-retry"
                end if
            end if

            return "error: failed to maximize"
        on error errMsg
            return "error: " & errMsg
        end try
    end tell
end tell
