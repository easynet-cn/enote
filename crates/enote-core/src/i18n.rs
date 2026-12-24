//! 国际化模块
//!
//! 提供基于系统语言的国际化支持，用于启动时的错误提示等场景

use std::collections::HashMap;
use sys_locale::get_locale;

/// 支持的语言代码
const SUPPORTED_LOCALES: &[&str] = &["zh-CN", "en-US"];

/// 获取当前系统语言
///
/// 优先返回系统语言，如果不支持则返回英文
pub fn get_system_locale() -> &'static str {
    if let Some(locale) = get_locale() {
        // 提取语言代码（如 zh-CN -> zh, en-US -> en）
        let lang_code = locale.split('-').next().unwrap_or("");

        // 匹配支持的语言
        for supported in SUPPORTED_LOCALES {
            if supported.starts_with(lang_code) || *supported == locale {
                return supported;
            }
        }
    }
    // 默认返回英文
    "en-US"
}

/// 中文语言包
fn zh_cn_messages() -> HashMap<String, String> {
    let mut messages = HashMap::new();

    // 数据库相关错误
    messages.insert(
        "database.connection.failed.title".to_string(),
        "数据库连接失败".to_string(),
    );
    messages.insert(
        "database.connection.failed.message".to_string(),
        "无法连接到数据库，请检查数据库服务是否已启动。\n\n错误详情：{}".to_string(),
    );
    messages.insert(
        "database.migration.failed.title".to_string(),
        "数据库迁移失败".to_string(),
    );
    messages.insert(
        "database.migration.failed.message".to_string(),
        "数据库迁移失败，请检查数据库配置。\n\n错误详情：{}".to_string(),
    );

    // 服务器相关错误
    messages.insert(
        "server.connection.failed.title".to_string(),
        "服务器连接失败".to_string(),
    );
    messages.insert(
        "server.connection.failed.message".to_string(),
        "无法连接到远程服务器，请检查服务器地址和网络连接。\n\n错误详情：{}".to_string(),
    );

    // Git 后端相关错误
    messages.insert(
        "git.unavailable.title".to_string(),
        "Git 不可用".to_string(),
    );
    messages.insert(
        "git.unavailable.message".to_string(),
        "未检测到系统中安装 Git，Git 仓库后端无法使用。\n\n请先安装 Git，然后重新连接该配置。"
            .to_string(),
    );

    // 配置相关错误
    messages.insert(
        "config.load.failed.title".to_string(),
        "配置加载失败".to_string(),
    );
    messages.insert(
        "config.load.failed.message".to_string(),
        "应用配置加载失败，请检查应用数据目录权限。\n\n错误详情：{}".to_string(),
    );

    // 配置文件相关错误
    messages.insert(
        "config.get_app_data_dir.failed".to_string(),
        "无法获取应用数据目录".to_string(),
    );
    messages.insert(
        "config.create_app_data_dir.failed".to_string(),
        "无法创建应用数据目录".to_string(),
    );
    messages.insert(
        "config.invalid_config_path".to_string(),
        "配置文件路径包含无效字符".to_string(),
    );
    messages.insert(
        "config.load_file.failed".to_string(),
        "无法加载配置文件，请确保 application.yml 存在且格式正确".to_string(),
    );
    messages.insert(
        "config.invalid_db_path".to_string(),
        "数据库路径包含无效字符".to_string(),
    );
    messages.insert(
        "config.write_file.failed".to_string(),
        "无法写入配置文件".to_string(),
    );
    messages.insert(
        "config.missing_datasource_url".to_string(),
        "配置文件中缺少 datasource.url".to_string(),
    );
    messages.insert(
        "config.database.connect.failed".to_string(),
        "无法连接数据库，请检查数据库配置和网络连接".to_string(),
    );
    messages.insert(
        "config.database.pragma.failed".to_string(),
        "SQLite PRAGMA 设置失败".to_string(),
    );

    // 系统托盘
    messages.insert("tray.show".to_string(), "显示窗口".to_string());
    messages.insert("tray.quit".to_string(), "退出".to_string());
    messages.insert("tray.ssPause".to_string(), "暂停护眼".to_string());
    messages.insert("tray.ssReset".to_string(), "重置倒计时".to_string());
    messages.insert("tray.ssStop".to_string(), "停止护眼".to_string());
    messages.insert("tray.ssPaused".to_string(), "已暂停".to_string());
    messages.insert("tray.ssResting".to_string(), "休息中".to_string());

    // 帮助菜单
    messages.insert("help.menuTitle".to_string(), "帮助".to_string());
    messages.insert("help.menuItem".to_string(), "帮助手册".to_string());
    messages.insert("profile.menuItem".to_string(), "切换笔记库".to_string());
    messages.insert("help.checkUpdate".to_string(), "检查更新".to_string());

    // 同步进度
    messages.insert(
        "sync.progress.clearTarget".to_string(),
        "清空目标数据".to_string(),
    );
    messages.insert(
        "sync.progress.sourceNoteNotFound".to_string(),
        "源端笔记未找到".to_string(),
    );
    messages.insert(
        "sync.progress.settingsCount".to_string(),
        "{} 项设置".to_string(),
    );
    messages.insert("sync.progress.settings".to_string(), "设置".to_string());

    // 通用错误
    messages.insert("error.common.title".to_string(), "错误".to_string());
    messages.insert(
        "error.databaseError".to_string(),
        "数据库操作失败，请稍后重试".to_string(),
    );
    messages.insert(
        "error.internalError".to_string(),
        "系统内部错误，请稍后重试".to_string(),
    );
    messages.insert(
        "error.invalidNoteId".to_string(),
        "笔记 ID 必须大于 0".to_string(),
    );
    messages.insert(
        "error.appStartFailed".to_string(),
        "启动应用失败".to_string(),
    );

    // 验证相关
    messages.insert(
        "validation.pageIndexMin".to_string(),
        "页码必须大于等于 1".to_string(),
    );
    messages.insert(
        "validation.pageSizeMin".to_string(),
        "每页数量必须大于等于 1".to_string(),
    );
    messages.insert(
        "validation.pageSizeMax".to_string(),
        "每页数量不能超过 {}".to_string(),
    );
    messages.insert(
        "validation.keywordTooLong".to_string(),
        "搜索关键词不能超过 {} 个字符".to_string(),
    );
    messages.insert(
        "validation.nameRequired".to_string(),
        "名称不能为空".to_string(),
    );
    messages.insert(
        "validation.nameTooLong".to_string(),
        "名称不能超过 {} 个字符".to_string(),
    );
    messages.insert(
        "validation.titleTooLong".to_string(),
        "标题不能超过 {} 个字符".to_string(),
    );

    messages
}

/// 英文语言包
fn en_us_messages() -> HashMap<String, String> {
    let mut messages = HashMap::new();

    // Database related errors
    messages.insert(
        "database.connection.failed.title".to_string(),
        "Database Connection Failed".to_string(),
    );
    messages.insert(
        "database.connection.failed.message".to_string(),
        "Failed to connect to the database. Please check if the database service is running.\n\nError details: {}".to_string()
    );
    messages.insert(
        "database.migration.failed.title".to_string(),
        "Database Migration Failed".to_string(),
    );
    messages.insert(
        "database.migration.failed.message".to_string(),
        "Database migration failed. Please check the database configuration.\n\nError details: {}"
            .to_string(),
    );

    // Server related errors
    messages.insert(
        "server.connection.failed.title".to_string(),
        "Server Connection Failed".to_string(),
    );
    messages.insert(
        "server.connection.failed.message".to_string(),
        "Failed to connect to the remote server. Please check the server URL and network connection.\n\nError details: {}"
            .to_string(),
    );

    // Git backend related errors
    messages.insert(
        "git.unavailable.title".to_string(),
        "Git Unavailable".to_string(),
    );
    messages.insert(
        "git.unavailable.message".to_string(),
        "Git is not installed on this system. The Git repository backend cannot be used.\n\nPlease install Git and reconnect this profile.".to_string(),
    );

    // Configuration related errors
    messages.insert(
        "config.load.failed.title".to_string(),
        "Configuration Load Failed".to_string(),
    );
    messages.insert(
        "config.load.failed.message".to_string(),
        "Failed to load application configuration. Please check app data directory permissions.\n\nError details: {}".to_string()
    );

    // Configuration file related errors
    messages.insert(
        "config.get_app_data_dir.failed".to_string(),
        "Failed to get app data directory".to_string(),
    );
    messages.insert(
        "config.create_app_data_dir.failed".to_string(),
        "Failed to create app data directory".to_string(),
    );
    messages.insert(
        "config.invalid_config_path".to_string(),
        "Config file path contains invalid characters".to_string(),
    );
    messages.insert(
        "config.load_file.failed".to_string(),
        "Failed to load configuration file".to_string(),
    );
    messages.insert(
        "config.invalid_db_path".to_string(),
        "Database path contains invalid characters".to_string(),
    );
    messages.insert(
        "config.write_file.failed".to_string(),
        "Failed to write configuration file".to_string(),
    );
    messages.insert(
        "config.missing_datasource_url".to_string(),
        "Missing datasource.url in configuration".to_string(),
    );
    messages.insert(
        "config.database.connect.failed".to_string(),
        "Failed to connect to database".to_string(),
    );
    messages.insert(
        "config.database.pragma.failed".to_string(),
        "Failed to set SQLite PRAGMA".to_string(),
    );

    // System tray
    messages.insert("tray.show".to_string(), "Show Window".to_string());
    messages.insert("tray.quit".to_string(), "Quit".to_string());
    messages.insert("tray.ssPause".to_string(), "Pause Eye Care".to_string());
    messages.insert("tray.ssReset".to_string(), "Reset Countdown".to_string());
    messages.insert("tray.ssStop".to_string(), "Stop Eye Care".to_string());
    messages.insert("tray.ssPaused".to_string(), "Paused".to_string());
    messages.insert("tray.ssResting".to_string(), "Resting".to_string());

    // Help menu
    messages.insert("help.menuTitle".to_string(), "Help".to_string());
    messages.insert("help.menuItem".to_string(), "Help Manual".to_string());
    messages.insert(
        "profile.menuItem".to_string(),
        "Switch Note Library".to_string(),
    );
    messages.insert(
        "help.checkUpdate".to_string(),
        "Check for Updates".to_string(),
    );

    // Sync progress
    messages.insert(
        "sync.progress.clearTarget".to_string(),
        "Clear target data".to_string(),
    );
    messages.insert(
        "sync.progress.sourceNoteNotFound".to_string(),
        "Source note not found".to_string(),
    );
    messages.insert(
        "sync.progress.settingsCount".to_string(),
        "{} settings".to_string(),
    );
    messages.insert("sync.progress.settings".to_string(), "Settings".to_string());

    // Common errors
    messages.insert("error.common.title".to_string(), "Error".to_string());
    messages.insert(
        "error.databaseError".to_string(),
        "Database operation failed, please try again later".to_string(),
    );
    messages.insert(
        "error.internalError".to_string(),
        "Internal system error, please try again later".to_string(),
    );
    messages.insert(
        "error.invalidNoteId".to_string(),
        "Note ID must be greater than 0".to_string(),
    );
    messages.insert(
        "error.appStartFailed".to_string(),
        "Failed to start application".to_string(),
    );

    // Validation
    messages.insert(
        "validation.pageIndexMin".to_string(),
        "Page index must be at least 1".to_string(),
    );
    messages.insert(
        "validation.pageSizeMin".to_string(),
        "Page size must be at least 1".to_string(),
    );
    messages.insert(
        "validation.pageSizeMax".to_string(),
        "Page size cannot exceed {}".to_string(),
    );
    messages.insert(
        "validation.keywordTooLong".to_string(),
        "Search keyword cannot exceed {} characters".to_string(),
    );
    messages.insert(
        "validation.nameRequired".to_string(),
        "Name is required".to_string(),
    );
    messages.insert(
        "validation.nameTooLong".to_string(),
        "Name cannot exceed {} characters".to_string(),
    );
    messages.insert(
        "validation.titleTooLong".to_string(),
        "Title cannot exceed {} characters".to_string(),
    );

    messages
}

/// 获取指定语言的消息映射
fn get_language_pack(locale: &str) -> HashMap<String, String> {
    match locale {
        "zh-CN" => zh_cn_messages(),
        _ => en_us_messages(),
    }
}

/// 翻译文本
///
/// # Arguments
/// * `key` - 翻译键
/// * `args` - 格式化参数（使用 {} 占位符）
///
/// # Examples
/// ```
/// use enote_core::i18n::t;
///
/// let text = t("database.connection.failed.title", &[]);
/// let text_with_args = t("database.connection.failed.message", &["Connection timeout"]);
/// ```
pub fn t(key: &str, args: &[&str]) -> String {
    let locale = get_system_locale();
    let messages = get_language_pack(locale);

    if let Some(mut message) = messages.get(key).cloned() {
        for arg in args {
            message = message.replacen("{}", arg, 1);
        }
        message
    } else {
        // 如果找不到翻译，返回 key 本身
        key.to_string()
    }
}

/// 翻译文本（无参数版本）
pub fn t_simple(key: &str) -> String {
    t(key, &[])
}
