-- 将 ENote 界面语言切换到目标语言（SetupWizard 右上角语言按钮）
--
-- 用法: osascript set-locale.applescript <target: en-US|zh-CN> <langX> <langY> <fallbackClicks>
--
-- 策略：
--   1. 向导右上角语言按钮，显示当前语言（点击切到另一种）
--   2. 通过 AX 读取按钮标题判断当前语言；读不到时退化到 fallbackClicks 次点击
--   3. 切换完成后停留当前页面，交由调用方继续演示
--
-- 前置：macOS「辅助功能」权限已授予运行本脚本的终端。

on run argv
    set targetLocale to item 1 of argv
    set langX to (item 2 of argv) as integer
    set langY to (item 3 of argv) as integer
    set fallbackClicks to (item 4 of argv) as integer

    tell application "System Events"
        tell process "ENote"
            set frontmost to true
            delay 0.5

            set didResolve to false
            set clickNeeded to false

            -- 尝试从 AX 树读取语言按钮标题
            try
                set allButtons to entire contents of window 1
                repeat with uiElem in allButtons
                    try
                        set elemName to name of uiElem as text
                        if elemName is "English" then
                            set clickNeeded to (targetLocale is "zh-CN")
                            set didResolve to true
                            exit repeat
                        else if elemName is "简体中文" then
                            set clickNeeded to (targetLocale is "en-US")
                            set didResolve to true
                            exit repeat
                        end if
                    end try
                end repeat
            end try

            if didResolve then
                if clickNeeded then
                    click at {langX, langY}
                    delay 0.8
                end if
            else
                repeat fallbackClicks times
                    click at {langX, langY}
                    delay 0.8
                end repeat
            end if
        end tell
    end tell

    if didResolve then
        return "resolved"
    else
        return "fallback:" & fallbackClicks
    end if
end run
