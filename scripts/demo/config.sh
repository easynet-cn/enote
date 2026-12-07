#!/usr/bin/env bash
# README 动态演示录制配置
#
# 演示主线（从零开始）:
#   SetupWizard → Git→Next 展示配置→Previous → Server→Next 展示配置→Previous
#   → Database→Next → 切换引擎类型 → 回 Database+SQLite → Next → Save & Connect
#   → 主界面新建标签/笔记本 → 新建笔记 → 编辑 → 待办
#
# 屏幕: 2560x1440；ENote 必须真正全屏（无菜单栏/Dock），由 record-demo.sh 通过 CG 点击绿灯实现。
# SetupWizard 卡片固定 680px 宽、水平垂直居中 → 横向 940~1620。
# 坐标来自 2026-12-05 实测截图分析。卡片垂直居中：内容多时整体上移。

# ---- 应用 ----
APP_NAME="ENote"
APP_PATH="/Applications/ENote.app"
SCREEN_DEVICE="0"            # ffmpeg avfoundation 主屏索引

# ---- 全屏（2560x1440 窗口最大化后红灯 x≈15 / 黄灯 x≈38 / 绿灯 x≈62, y≈45）----
# 未真全屏时菜单栏/Dock 会让所有绝对坐标偏移，后续点击全部落空。
FULLSCREEN_ZOOM_X=62
FULLSCREEN_ZOOM_Y=45

# ---- 录制参数 ----
FPS=30
STEP_PAUSE=1.2
MAX_DURATION=75              # 流程变长，放宽硬上限（脚本会提前结束录制）

# ---- 输出 ----
ASSET_DIR="doc/assets"

# ---- 语言切换 ----
LANG_BTN_X=1540
LANG_BTN_Y=490               # 实测：全屏 Step0 右上角语言按钮

# ---- Step0: 后端类型卡片（中心点）----
BACKEND_DB_X=1280
BACKEND_DB_Y=640
BACKEND_GIT_X=1280
BACKEND_GIT_Y=733
BACKEND_SERVER_X=1280
BACKEND_SERVER_Y=825
STEP0_NEXT_X=1562
STEP0_NEXT_Y=955

# ---- Step1 引擎 TAB ----
# 矮布局（SQLite，卡片内容少）：TAB y=735
TAB_SQLITE_X=1077
TAB_SQLITE_Y=735
TAB_MYSQL_X=1280
TAB_MYSQL_Y=735
# 高布局（MySQL/PG，卡片内容多、整体上移）：TAB y=645
TAB_PG_HI_X=1480
TAB_PG_HI_Y=645
TAB_SQLITE_HI_X=1077
TAB_SQLITE_HI_Y=645

# ---- Step1 底部按钮 ----
# 矮布局：Previous / Next
SHORT_PREV_X=1023
SHORT_PREV_Y=961
SHORT_NEXT_X=1562
SHORT_NEXT_Y=955

# ---- Step2: Save & Connect ----
STEP2_SAVE_X=1523
STEP2_SAVE_Y=955

# ---- 主界面：新建笔记本 / 标签 / 笔记 / 待办 ----
# 注意：顶部「Add Notebook」按钮文案有误导——它实际绑定 createNewNote（新建笔记），
# 不能用于新建笔记本。正确入口是 NOTEBOOKS / TAGS 行的 ☰ 菜单 → Add。
# NOTEBOOKS 行右侧菜单图标（☰），下拉 Add 项
NOTEBOOK_MENU_X=233
NOTEBOOK_MENU_Y=97
NOTEBOOK_ADD_X=150
NOTEBOOK_ADD_Y=138
# Add Notebook 对话框：Name 输入框 / Save 按钮（实测 2026-12-05，坐标有效）
NB_NAME_X=1280
NB_NAME_Y=530
NB_SAVE_X=1467
NB_SAVE_Y=1015
# TAGS 行右侧菜单图标（☰），下拉 Add 项
TAG_MENU_X=233
TAG_MENU_Y=537
TAG_ADD_X=150
TAG_ADD_Y=578
# Add Tag 对话框：Name 输入框 / Save 按钮
TAG_NAME_X=1280
TAG_NAME_Y=574
TAG_SAVE_X=1467
TAG_SAVE_Y=977
# 笔记标题输入（新建后在编辑器顶部；实测 2560x1440 全屏下 y≈100）
TITLE_INPUT_X=700
TITLE_INPUT_Y=100
# 笔记正文区域（标题下方；Tab 不会自动聚焦，需显式点击）
BODY_INPUT_X=700
BODY_INPUT_Y=165
# TODO 区块（实测：All 在 y≈1019，标题行 + 在 y≈977）
TODO_ALL_X=70
TODO_ALL_Y=1019
# TodoPanel 输入框在左侧笔记列顶部（替换笔记列表），非右侧编辑区
TODO_INPUT_X=420
TODO_INPUT_Y=80

# ---- 语言切换兜底点击次数 ----
FALLBACK_CLICKS_EN=0
FALLBACK_CLICKS_ZH=1

# ---- UI 状态校验（OCR + 检查点截图）----
# 由 record-demo.sh 编译一次；路径不含空格，便于 key=value 配置传递。
OCR_BIN="$ROOT/.demo-raw/ocr"
CHECKPOINT_DIR="$ROOT/.demo-raw/checkpoints"
# 校验截取区域：SetupWizard 卡片（x=900,y=340,w=760,h=700）
WIZARD_CROP_X=900
WIZARD_CROP_Y=340
WIZARD_CROP_W=760
WIZARD_CROP_H=700
# 校验截取区域：主界面弹窗（x=1000,y=380,w=700,h=620）
DIALOG_CROP_X=1000
DIALOG_CROP_Y=380
DIALOG_CROP_W=700
DIALOG_CROP_H=620

# ---- 供 drive-ui.applescript 使用的键值表 ----
DRIVE_UI_KEYS=(
  OCR_BIN CHECKPOINT_DIR
  WIZARD_CROP_X WIZARD_CROP_Y WIZARD_CROP_W WIZARD_CROP_H
  DIALOG_CROP_X DIALOG_CROP_Y DIALOG_CROP_W DIALOG_CROP_H
  BACKEND_DB_X BACKEND_DB_Y
  BACKEND_GIT_X BACKEND_GIT_Y
  BACKEND_SERVER_X BACKEND_SERVER_Y
  STEP0_NEXT_X STEP0_NEXT_Y
  TAB_SQLITE_X TAB_SQLITE_Y
  TAB_MYSQL_X TAB_MYSQL_Y
  TAB_PG_HI_X TAB_PG_HI_Y
  TAB_SQLITE_HI_X TAB_SQLITE_HI_Y
  SHORT_PREV_X SHORT_PREV_Y
  SHORT_NEXT_X SHORT_NEXT_Y
  STEP2_SAVE_X STEP2_SAVE_Y
  NOTEBOOK_MENU_X NOTEBOOK_MENU_Y
  NOTEBOOK_ADD_X NOTEBOOK_ADD_Y
  NB_NAME_X NB_NAME_Y
  NB_SAVE_X NB_SAVE_Y
  TAG_MENU_X TAG_MENU_Y
  TAG_ADD_X TAG_ADD_Y
  TAG_NAME_X TAG_NAME_Y
  TAG_SAVE_X TAG_SAVE_Y
  TITLE_INPUT_X TITLE_INPUT_Y
  BODY_INPUT_X BODY_INPUT_Y
  TODO_ALL_X TODO_ALL_Y
  TODO_INPUT_X TODO_INPUT_Y
)
