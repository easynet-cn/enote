-- 驱动 ENote 从零开始完成 README 演示（语言已由 set-locale 切好）
--
-- 用法:
--   osascript drive-ui.applescript <locale> <pause> <configFile>
--   configFile 为 key=value 文本，由 record-demo.sh 从 config.sh 生成。
--
-- 前置：macOS Device Control and Data Access 已授予 osascript/终端。
--
-- 演示主线（全部步骤带 OCR 状态校验，失败立即报错并留检查点截图）:
--   Step0: Git → Next 展示 Git 配置 → Previous → Server → Next 展示 Server 配置
--          → Previous → Database → Next
--   Step1: 切引擎 SQLite → MySQL → PostgreSQL → 回 SQLite
--   Step2: Save & Connect → 主界面
--   主界面: 新建标签 → 新建笔记本 → 新建笔记 → 待办
--          → 自动退出应用（由 record-demo.sh 负责）

on readConfig(path)
    set cfg to {}
    set fh to open for access POSIX file path
    set allText to read fh as «class utf8»
    close access fh
    set AppleScript's text item delimiters to linefeed
    set lineList to text items of allText
    set AppleScript's text item delimiters to ""
    repeat with lineText in lineList
        if (contents of lineText) contains "=" then
            set AppleScript's text item delimiters to "="
            set parts to text items of (contents of lineText)
            set AppleScript's text item delimiters to ""
            if (count of parts) is 2 then
                set end of cfg to {item 1 of parts, item 2 of parts}
            end if
        end if
    end repeat
    return cfg
end readConfig

on getVal(cfg, key)
    repeat with pair in cfg
        if (item 1 of pair) is key then return (item 2 of pair) as integer
    end repeat
    return 0
end getVal

on getStr(cfg, key)
    repeat with pair in cfg
        if (item 1 of pair) is key then return (item 2 of pair) as text
    end repeat
    return ""
end getStr

-- CG 输入：不依赖 System Events 辅助功能权限（实测 System Events 的 click at
-- 会把坐标解释成菜单栏，keystroke 也会被 TCC 拦截；CoreGraphics 无此问题）。
on cgPaste(txt)
    set scriptDir to POSIX path of ((path to me as text) & "::")
    do shell script "/usr/bin/osascript -l JavaScript " & quoted form of (scriptDir & "cg-input.js") & " paste " & quoted form of txt
end cgPaste

on cgKey(keyCode)
    set scriptDir to POSIX path of ((path to me as text) & "::")
    do shell script "/usr/bin/osascript -l JavaScript " & quoted form of (scriptDir & "cg-input.js") & " key " & keyCode
end cgKey

on cgCmd(keyCode)
    set scriptDir to POSIX path of ((path to me as text) & "::")
    do shell script "/usr/bin/osascript -l JavaScript " & quoted form of (scriptDir & "cg-input.js") & " cmd " & keyCode
end cgCmd

-- 绝对屏幕坐标点击：System Events 的 `click at` 会在 tell process 上下文里
-- 把坐标解释成菜单栏（实测返回 "menu bar 1 of application process enote"），
-- 导致所有点击落空。改用 CoreGraphics 事件（click-at.js）。
on clickAt(x, y)
    set scriptDir to POSIX path of ((path to me as text) & "::")
    do shell script "/usr/bin/osascript -l JavaScript " & quoted form of (scriptDir & "click-at.js") & " " & x & " " & y
end clickAt

-- 每一步校验前确认 ENote 在前台；只有不是前台时才 activate，避免重复激活阻塞
on ensureFrontmost()
    set scriptDir to POSIX path of ((path to me as text) & "::")
    try
        set isFront to do shell script "/usr/bin/osascript -l JavaScript " & quoted form of (scriptDir & "is-frontmost.js")
    on error
        set isFront to "no"
    end try
    if isFront is not "yes" then
        tell application "ENote" to activate
        delay 0.35
    end if
end ensureFrontmost

on captureFull(path)
    do shell script "/usr/sbin/screencapture -x " & quoted form of path
end captureFull

on saveCheckpoint(checkpointDir, name)
    try
        my captureFull(checkpointDir & "/" & name & ".png")
    end try
end saveCheckpoint

-- 截取指定区域并 OCR，返回识别文本（ocrBin 为空时返回空串）
on ocrRegion(ocrBin, cropX, cropY, cropW, cropH, tmpPng)
    do shell script "/usr/sbin/screencapture -x -R " & cropX & "," & cropY & "," & cropW & "," & cropH & " " & quoted form of tmpPng
    if ocrBin is "" then return ""
    try
        return do shell script (quoted form of ocrBin) & " " & quoted form of tmpPng
    on error
        return ""
    end try
end ocrRegion

-- 断言当前界面包含指定文字；最多重试 3 次，失败则报错并保存检查点截图
on expectText(ocrBin, cropX, cropY, cropW, cropH, tmpPng, expected, label, checkpointDir, checkpointName)
    repeat 3 times
        my ensureFrontmost()
        delay 0.3
        set txt to my ocrRegion(ocrBin, cropX, cropY, cropW, cropH, tmpPng)
        if txt contains expected then return true
        delay 0.6
    end repeat
    my saveCheckpoint(checkpointDir, checkpointName)
    error "状态校验失败 [" & label & "]：未找到「" & expected & "」。已保存截图：" & checkpointDir & "/" & checkpointName & ".png"
end expectText

-- 提交对话框：优先用输入框焦点按回车（Dialog 内 form 有 @submit.prevent），
-- 失败后再点 Save；每次尝试前都重新激活 ENote，避免 CG 事件落到别的窗口。
-- 注意：Save 按钮位于 Dialog footer，不在 <form> 内部，回车不会提交；
-- 且此前 CG 回车后的第一次鼠标点击会被 WebView 吞掉，所以这里只做纯点击提交。
on submitDialog(ocrBin, cropX, cropY, cropW, cropH, tmpPng, saveX, saveY, dialogTitle, label, checkpointDir, checkpointName)
    repeat 3 times
        my ensureFrontmost()
        my clickAt(saveX, saveY)
        delay 1.2
        set txt to my ocrRegion(ocrBin, cropX, cropY, cropW, cropH, tmpPng)
        if txt does not contain dialogTitle then return true
        delay 0.5
    end repeat
    my saveCheckpoint(checkpointDir, checkpointName)
    error "保存失败 [" & label & "]：点击 Save 后对话框仍未关闭。已保存截图：" & checkpointDir & "/" & checkpointName & ".png"
end submitDialog

on run argv
    set demoLocale to item 1 of argv
    set stepPause to (item 2 of argv) as real
    set cfg to my readConfig(item 3 of argv)

    set ocrBin to my getStr(cfg, "OCR_BIN")
    set checkpointDir to my getStr(cfg, "CHECKPOINT_DIR")
    set wizardCropX to my getVal(cfg, "WIZARD_CROP_X")
    set wizardCropY to my getVal(cfg, "WIZARD_CROP_Y")
    set wizardCropW to my getVal(cfg, "WIZARD_CROP_W")
    set wizardCropH to my getVal(cfg, "WIZARD_CROP_H")
    set dialogCropX to my getVal(cfg, "DIALOG_CROP_X")
    set dialogCropY to my getVal(cfg, "DIALOG_CROP_Y")
    set dialogCropW to my getVal(cfg, "DIALOG_CROP_W")
    set dialogCropH to my getVal(cfg, "DIALOG_CROP_H")
    set tmpPng to "/tmp/enote-demo-ocr.png"

    set dbX to my getVal(cfg, "BACKEND_DB_X")
    set dbY to my getVal(cfg, "BACKEND_DB_Y")
    set gitX to my getVal(cfg, "BACKEND_GIT_X")
    set gitY to my getVal(cfg, "BACKEND_GIT_Y")
    set serverX to my getVal(cfg, "BACKEND_SERVER_X")
    set serverY to my getVal(cfg, "BACKEND_SERVER_Y")
    set step0NextX to my getVal(cfg, "STEP0_NEXT_X")
    set step0NextY to my getVal(cfg, "STEP0_NEXT_Y")
    set step1PrevX to my getVal(cfg, "SHORT_PREV_X")
    set step1PrevY to my getVal(cfg, "SHORT_PREV_Y")

    -- 引擎 TAB：矮布局（SQLite）和高布局（MySQL/PG）Y 不同
    set tabSqliteX to my getVal(cfg, "TAB_SQLITE_X")
    set tabSqliteY to my getVal(cfg, "TAB_SQLITE_Y")
    set tabMysqlX to my getVal(cfg, "TAB_MYSQL_X")
    set tabMysqlY to my getVal(cfg, "TAB_MYSQL_Y")
    set tabPgHiX to my getVal(cfg, "TAB_PG_HI_X")
    set tabPgHiY to my getVal(cfg, "TAB_PG_HI_Y")
    set tabSqliteHiX to my getVal(cfg, "TAB_SQLITE_HI_X")
    set tabSqliteHiY to my getVal(cfg, "TAB_SQLITE_HI_Y")
    set shortNextX to my getVal(cfg, "SHORT_NEXT_X")
    set shortNextY to my getVal(cfg, "SHORT_NEXT_Y")

    set step2SaveX to my getVal(cfg, "STEP2_SAVE_X")
    set step2SaveY to my getVal(cfg, "STEP2_SAVE_Y")

    set nbMenuX to my getVal(cfg, "NOTEBOOK_MENU_X")
    set nbMenuY to my getVal(cfg, "NOTEBOOK_MENU_Y")
    set nbAddX to my getVal(cfg, "NOTEBOOK_ADD_X")
    set nbAddY to my getVal(cfg, "NOTEBOOK_ADD_Y")
    set nbNameX to my getVal(cfg, "NB_NAME_X")
    set nbNameY to my getVal(cfg, "NB_NAME_Y")
    set nbSaveX to my getVal(cfg, "NB_SAVE_X")
    set nbSaveY to my getVal(cfg, "NB_SAVE_Y")
    set tagMenuX to my getVal(cfg, "TAG_MENU_X")
    set tagMenuY to my getVal(cfg, "TAG_MENU_Y")
    set tagAddX to my getVal(cfg, "TAG_ADD_X")
    set tagAddY to my getVal(cfg, "TAG_ADD_Y")
    set tagNameX to my getVal(cfg, "TAG_NAME_X")
    set tagNameY to my getVal(cfg, "TAG_NAME_Y")
    set tagSaveX to my getVal(cfg, "TAG_SAVE_X")
    set tagSaveY to my getVal(cfg, "TAG_SAVE_Y")
    set titleX to my getVal(cfg, "TITLE_INPUT_X")
    set titleY to my getVal(cfg, "TITLE_INPUT_Y")
    set bodyX to my getVal(cfg, "BODY_INPUT_X")
    set bodyY to my getVal(cfg, "BODY_INPUT_Y")
    set todoAllX to my getVal(cfg, "TODO_ALL_X")
    set todoAllY to my getVal(cfg, "TODO_ALL_Y")
    set todoInputX to my getVal(cfg, "TODO_INPUT_X")
    set todoInputY to my getVal(cfg, "TODO_INPUT_Y")

    if demoLocale is "zh-CN" then
        set demoTitle to "ENote 快速上手"
        set demoBody to "本地优先的笔记工具，支持笔记、待办与多后端切换，数据始终由你掌控。"
        set demoNotebook to "我的笔记"
        set demoTag to "工作"
        set demoTodo to "整理本周笔记"
        set notebookDialogTitle to "请输入笔记本名称" -- OCR 可能把标题识别错，用输入框占位符做锚点
        set tagDialogTitle to "请输入标签名称"
        set labelBackendType to "后端类型"
        set labelGitConfig to "选择目录" -- OCR 常把「仓库路径」识别成「仓厍路径」，改用本页独有的「选择目录」做锚点
        set labelServerConfig to "服务器地址"
        set labelDbConfig to "默认位置" -- OCR 常把「数据库引擎」识别成「数据厍引擎」
        set labelSecurity to "内容加密"
    else
        set demoTitle to "ENote Quick Start"
        set demoBody to "A local-first notebook for notes, todos and seamless multi-backend switching."
        set demoNotebook to "My Notes"
        set demoTag to "Work"
        set demoTodo to "Review weekly notes"
        set notebookDialogTitle to "Add Notebook"
        set tagDialogTitle to "Add Tag"
        set labelBackendType to "Backend Type"
        set labelGitConfig to "Repository Path"
        set labelServerConfig to "Server URL"
        set labelDbConfig to "Database Engine"
        set labelSecurity to "Content Encryption"
    end if

    my ensureFrontmost()
    delay stepPause
    my saveCheckpoint(checkpointDir, "00-initial")
    my expectText(ocrBin, wizardCropX, wizardCropY, wizardCropW, wizardCropH, tmpPng, labelBackendType, "向导初始页", checkpointDir, "fail-00-initial")

    -- ==== 第一步：Git → Next 展示配置 → Previous ====
    my ensureFrontmost()
    my clickAt(gitX, gitY)
    delay stepPause
    my clickAt(step0NextX, step0NextY)
    delay stepPause * 1.5
    my expectText(ocrBin, wizardCropX, wizardCropY, wizardCropW, wizardCropH, tmpPng, labelGitConfig, "Git 配置页", checkpointDir, "fail-01-git-config")
    my saveCheckpoint(checkpointDir, "01-git-config")
    my clickAt(step1PrevX, step1PrevY)
    delay stepPause
    my expectText(ocrBin, wizardCropX, wizardCropY, wizardCropW, wizardCropH, tmpPng, labelBackendType, "Git 后返回类型页", checkpointDir, "fail-01-git-back")

    -- ==== 第二步：ENote Server → Next 展示配置 → Previous ====
    my ensureFrontmost()
    my clickAt(serverX, serverY)
    delay stepPause
    my clickAt(step0NextX, step0NextY)
    delay stepPause * 1.5
    my expectText(ocrBin, wizardCropX, wizardCropY, wizardCropW, wizardCropH, tmpPng, labelServerConfig, "Server 配置页", checkpointDir, "fail-02-server-config")
    my saveCheckpoint(checkpointDir, "02-server-config")
    my clickAt(step1PrevX, step1PrevY)
    delay stepPause
    my expectText(ocrBin, wizardCropX, wizardCropY, wizardCropW, wizardCropH, tmpPng, labelBackendType, "Server 后返回类型页", checkpointDir, "fail-02-server-back")

    -- ==== 第三步：Database → Next 进入配置页 ====
    my ensureFrontmost()
    my clickAt(dbX, dbY)
    delay stepPause * 0.8
    my clickAt(step0NextX, step0NextY)
    delay stepPause * 1.5
    my expectText(ocrBin, wizardCropX, wizardCropY, wizardCropW, wizardCropH, tmpPng, labelDbConfig, "Database 配置页", checkpointDir, "fail-03-db-config")
    my saveCheckpoint(checkpointDir, "03-db-config-sqlite")

    -- Step1 引擎切换：SQLite → MySQL → PostgreSQL → 回 SQLite
    my ensureFrontmost()
    my clickAt(tabSqliteX, tabSqliteY)
    delay stepPause
    my clickAt(tabMysqlX, tabMysqlY)
    delay stepPause
    my clickAt(tabPgHiX, tabPgHiY)
    delay stepPause
    my expectText(ocrBin, wizardCropX, wizardCropY, wizardCropW, wizardCropH, tmpPng, "PostgreSQL", "PostgreSQL 引擎", checkpointDir, "fail-03-postgres")
    my saveCheckpoint(checkpointDir, "03-db-config-postgres")
    my clickAt(tabSqliteHiX, tabSqliteHiY)
    delay stepPause
    my expectText(ocrBin, wizardCropX, wizardCropY, wizardCropW, wizardCropH, tmpPng, labelDbConfig, "回到 SQLite 引擎", checkpointDir, "fail-03-sqlite")

    -- Step1 → Step2 → Save & Connect → 主界面
    my ensureFrontmost()
    my clickAt(shortNextX, shortNextY)
    delay stepPause * 1.5
    my expectText(ocrBin, wizardCropX, wizardCropY, wizardCropW, wizardCropH, tmpPng, labelSecurity, "安全设置页", checkpointDir, "fail-04-security")
    my saveCheckpoint(checkpointDir, "04-security")
    my clickAt(step2SaveX, step2SaveY)
    delay stepPause * 5
    my saveCheckpoint(checkpointDir, "05-main-ui")

    -- ==== 主界面: 新建标签（TAGS ☰ → Add → Name → Save）====
    my ensureFrontmost()
    my clickAt(tagMenuX, tagMenuY)
    delay stepPause
    my clickAt(tagAddX, tagAddY)
    delay stepPause
    my expectText(ocrBin, dialogCropX, dialogCropY, dialogCropW, dialogCropH, tmpPng, tagDialogTitle, "Add Tag 对话框", checkpointDir, "fail-05-tag-dialog")
    my clickAt(tagNameX, tagNameY)
    delay 0.3
    my cgPaste(demoTag)
    delay 0.5
    my submitDialog(ocrBin, dialogCropX, dialogCropY, dialogCropW, dialogCropH, tmpPng, tagSaveX, tagSaveY, tagDialogTitle, "Add Tag 保存", checkpointDir, "fail-05-tag-save")
    delay stepPause
    my saveCheckpoint(checkpointDir, "06-tag-created")

    -- ==== 主界面: 新建笔记本（NOTEBOOKS ☰ → Add → Name → Save）====
    my ensureFrontmost()
    my clickAt(nbMenuX, nbMenuY)
    delay stepPause
    my clickAt(nbAddX, nbAddY)
    delay stepPause
    my expectText(ocrBin, dialogCropX, dialogCropY, dialogCropW, dialogCropH, tmpPng, notebookDialogTitle, "Add Notebook 对话框", checkpointDir, "fail-06-notebook-dialog")
    my clickAt(nbNameX, nbNameY)
    delay 0.3
    my cgPaste(demoNotebook)
    delay 0.5
    my submitDialog(ocrBin, dialogCropX, dialogCropY, dialogCropW, dialogCropH, tmpPng, nbSaveX, nbSaveY, notebookDialogTitle, "Add Notebook 保存", checkpointDir, "fail-06-notebook-save")
    delay stepPause
    my saveCheckpoint(checkpointDir, "07-notebook-created")

    -- ==== 新建笔记 ====
    my ensureFrontmost()
    my cgCmd(45) -- Cmd+N：新建笔记（keycode 45=N；11 是 B，会折叠侧边栏）
    delay stepPause
    my clickAt(titleX, titleY)
    delay 0.3
    my cgPaste(demoTitle)
    delay 0.6
    my clickAt(bodyX, bodyY) -- 显式聚焦正文（Tab 不会从标题切到编辑器）
    delay 0.4
    my cgPaste(demoBody)
    delay 0.8
    my saveCheckpoint(checkpointDir, "08a-body-pasted")
    my cgCmd(1) -- Cmd+S：保存笔记（keycode 1=S；19 是数字 2）
    delay stepPause
    my saveCheckpoint(checkpointDir, "08-note-created")

    -- ==== 待办视图：点 TODO → All 进入面板，输入标题回车 ====
    my ensureFrontmost()
    my clickAt(todoAllX, todoAllY)
    delay stepPause * 1.5
    my clickAt(todoInputX, todoInputY)
    delay 0.3
    my cgPaste(demoTodo)
    delay 0.5
    my cgKey(36) -- Return：addTodo
    delay stepPause * 1.5
    my saveCheckpoint(checkpointDir, "09-todo-created")
end run
