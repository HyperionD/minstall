use super::*;

message!(
    key_format,
    "The key must contain 32 hexadecimal characters (optional 0x prefix)",
    "Der Schlüssel muss 32 Hexadezimalzeichen enthalten (optional mit 0x-Präfix)",
    "authkey 应为 32 位 hex 字符（可带 0x 前缀）"
);

message!(
    secret_service(error: impl Display),
    "Could not initialize Linux Secret Service: {}",
    "Linux Secret Service konnte nicht initialisiert werden: {}",
    "无法初始化 Linux Secret Service: {}"
);

message!(
    secure_init(error: impl Display),
    "Could not initialize secure system storage: {}",
    "Sicherer Systemspeicher konnte nicht initialisiert werden: {}",
    "无法初始化系统安全存储: {}"
);

message!(
    secure_read(error: impl Display),
    "Could not read secure system storage: {}",
    "Sicherer Systemspeicher nicht lesbar: {}",
    "读取系统安全存储失败: {}"
);

message!(
    secure_save(error: impl Display),
    "Could not save key to secure system storage: {}",
    "Schlüssel konnte nicht im sicheren Systemspeicher gespeichert werden: {}",
    "保存 authkey 到系统安全存储失败: {}"
);

message!(
    secure_remove(error: impl Display),
    "Could not remove key from secure system storage: {}",
    "Schlüssel konnte nicht aus dem sicheren Systemspeicher entfernt werden: {}",
    "清除系统安全存储中的 authkey 失败: {}"
);
