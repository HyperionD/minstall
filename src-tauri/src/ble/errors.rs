//! 蓝牙层错误类型。
//!
//! 注：正式应用走 SPP 通道（协议笔记 4.5 节），但扫描/配对仍需 BLE 适配器，
//! 故错误类型保留 BleError 命名，覆盖 SPP 连接与认证/推送全流程。

use crate::i18n;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BleError {
    #[error("{}", i18n::adapter())]
    Adapter,
    #[error("{}", i18n::scan_timeout())]
    ScanTimeout,
    #[error("{}", i18n::connect_error(.0))]
    ConnectFailed(String),
    #[error("{}", i18n::auth_error(.0))]
    AuthFailed(String),
    #[error("{}", i18n::transfer_error(.chunk, .detail))]
    PushFailed { chunk: usize, detail: String },
    #[error("{}", i18n::file_error(.0))]
    FileError(String),
}
