use super::*;

message!(
    timeout(label: impl Display),
    "Timed out waiting for {}",
    "Zeitüberschreitung beim Warten auf {}",
    "等待 {} 超时"
);

message!(
    spp_lost(label: impl Display),
    "SPP disconnected while waiting for {}",
    "SPP-Verbindung beim Warten auf {} getrennt",
    "等待 {} 期间 SPP 断开"
);

message!(
    key_length(authkey_len: impl Display),
    "The key must contain {} hexadecimal characters (optional 0x prefix)",
    "Der Schlüssel muss {} Hexadezimalzeichen enthalten (optional mit 0x-Präfix)",
    "authkey 应为 {} hex 字符（可带 0x 前缀）"
);

message!(
    nonce_parse,
    "Could not parse WatchNonce",
    "WatchNonce konnte nicht ausgewertet werden",
    "WatchNonce 解析失败"
);

message!(
    nonce_missing,
    "WatchNonce is missing the nonce",
    "Nonce fehlt in WatchNonce",
    "WatchNonce 缺 nonce"
);

message!(
    hmac_missing,
    "WatchNonce is missing the HMAC",
    "HMAC fehlt in WatchNonce",
    "WatchNonce 缺 hmac"
);

message!(
    nonce_length(value0: impl Display),
    "Unexpected WatchNonce length: {}",
    "Unerwartete WatchNonce-Länge: {}",
    "WatchNonce 长度异常: {}"
);

message!(
    hmac_failed,
    "Band HMAC verification failed. Check your authentication key.",
    "HMAC-Prüfung des Bands fehlgeschlagen. Bitte Schlüssel prüfen.",
    "watch HMAC 验证失败（authkey 可能不正确）"
);

message!(
    hmac_ok,
    "Band HMAC verified",
    "HMAC des Bands geprüft",
    "watch HMAC 验证通过"
);

message!(
    auth_complete,
    "Authentication complete",
    "Abschluss der Authentifizierung",
    "认证完成"
);

message!(
    auth_ok,
    "Authentication successful",
    "Authentifizierung erfolgreich",
    "认证成功"
);

message!(
    preamble(value0: impl Debug),
    "Preamble mismatch: {:02x?}",
    "Falsche Präambel: {:02x?}",
    "preamble 不匹配: {:02x?}"
);

message!(
    crc(given_crc: impl std::fmt::LowerHex),
    "CRC16 check failed. Expected {:#06x}",
    "CRC16-Prüfung fehlgeschlagen. Erwartet: {:#06x}",
    "crc16 校验失败: 期望 {:#06x}"
);

message!(
    spp_write(e: impl Display),
    "SPP write failed: {}",
    "SPP-Schreibfehler: {}",
    "SPP 写入失败: {}"
);

message!(
    spp_read(e: impl Display),
    "SPP read failed: {}",
    "SPP-Lesefehler: {}",
    "SPP 读取失败: {}"
);

message!(
    field_bounds,
    "Length-delimited field out of bounds",
    "Längenbegrenztes Feld außerhalb des gültigen Bereichs",
    "length-delimited 越界"
);

message!(
    wire_type(other: impl Display),
    "Unsupported wire type {}",
    "Nicht unterstützter Wire-Typ {}",
    "不支持的 wire type {}"
);

message!(
    varint_short,
    "Truncated varint",
    "Unvollständiger Varint",
    "varint 截断"
);

message!(
    varint_long,
    "Varint too long",
    "Varint zu lang",
    "varint 过长"
);

message!(
    hmac_length,
    "HMAC accepts keys of any length",
    "HMAC akzeptiert beliebige Schlüssellängen",
    "HMAC key 任意长度"
);

message!(
    aes_length,
    "AES-128 requires a 16-byte key",
    "AES-128 erfordert einen 16-Byte-Schlüssel",
    "AES-128 key 16 字节"
);

message!(ccm, "CCM encryption", "CCM-Verschlüsselung", "CCM 加密");
