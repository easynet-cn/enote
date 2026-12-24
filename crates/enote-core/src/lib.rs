//! ENote 核心业务逻辑（无 GUI 依赖）
//!
//! 承载配置、实体、迁移、模型、服务与存储抽象层，供 Tauri 桌面端与
//! 独立 MCP 进程共同使用；模块树与迁移前的 `enote_lib` 保持一致。

pub mod config;
pub mod entity;
pub mod error;
pub mod i18n;
pub mod migration;
pub mod model;
pub mod service;
pub mod store;
pub mod util;
