use super::*;

message!(
    list_usage,
    "Usage: list_faces <addr> <authkey>",
    "Aufruf: list_faces <addr> <authkey>",
    "用法: list_faces <addr> <authkey>"
);

message!(
    list_connect(value0: impl Display),
    "[list] Connecting to {} ...",
    "[list] Verbinde mit {} …",
    "[list] 连接 {} ..."
);

message!(
    connect_failed,
    "Connection failed",
    "Verbindung fehlgeschlagen",
    "连接失败"
);

message!(
    list_connected(value0: impl Debug),
    "[list] ✅ Connected ({:?})",
    "[list] ✅ Verbunden ({:?})",
    "[list] ✅ 连接成功 ({:?})"
);

message!(connection, "Connection", "Verbindung", "连接");

message!(
    auth_failed,
    "Authentication failed",
    "Authentifizierung fehlgeschlagen",
    "认证失败"
);

message!(
    list_auth(value0: impl Debug),
    "[list] ✅ Authenticated ({:?})",
    "[list] ✅ Authentifiziert ({:?})",
    "[list] ✅ 认证成功 ({:?})"
);

message!(
    write_failed,
    "Write failed",
    "Schreiben fehlgeschlagen",
    "写入失败"
);

message!(
    list_timeout,
    "[list] ❌ Response timed out",
    "[list] ❌ Zeitüberschreitung beim Warten auf Antwort",
    "[list] ❌ 等待响应超时"
);

message!(
    list_end,
    "[list] SPP disconnected",
    "[list] SPP getrennt",
    "[list] SPP 断开"
);

message!(
    list_read(e: impl Display),
    "[list] Read error: {}",
    "[list] Lesefehler: {}",
    "[list] 读取错误: {}"
);

message!(
    list_frame(pt: impl Display, seq: impl Display, value2: impl Display),
    "[list] V2 frame pt={} seq={} payload({}B)",
    "[list] V2-Rahmen pt={} seq={} Nutzdaten ({} B)",
    "[list] V2帧 pt={} seq={} payload({}B)"
);

message!(
    list_plain(value0: impl Display, value1: impl Display),
    "[list]   Plaintext ({}B): {}",
    "[list] Klartext ({} B): {}",
    "[list]   明文({}B): {}"
);

message!(speed_usage, "Usage: speedtest <addr> <authkey> <bin> (set MINSTALL_MASS_BATCH to change batch size, default 2)", "Aufruf: speedtest <addr> <authkey> <bin> (Blockgröße mit MINSTALL_MASS_BATCH ändern, Standard 2)", "用法: speedtest <addr> <authkey> <bin>  （BATCH 由 MINSTALL_MASS_BATCH 环境变量控制，默认 2）");

message!(
    speed_connect(addr: impl Display),
    "[speedtest] Connecting to {} ...",
    "[speedtest] Verbinde mit {} …",
    "[speedtest] 连接 {} ..."
);

message!(
    speed_connected(value0: impl Debug),
    "[speedtest] ✅ Connected ({:?})",
    "[speedtest] ✅ Verbunden ({:?})",
    "[speedtest] ✅ 连接成功 ({:?})"
);

message!(
    speed_auth(value0: impl Debug),
    "[speedtest] ✅ Authenticated ({:?})",
    "[speedtest] ✅ Authentifiziert ({:?})",
    "[speedtest] ✅ 认证成功 ({:?})"
);

message!(
    no_session,
    "Could not retrieve session",
    "Sitzung nicht abrufbar",
    "取会话失败"
);

message!(
    face_read,
    "Could not read watch face file",
    "Zifferblattdatei nicht lesbar",
    "读表盘文件失败"
);

message!(
    speed_progress(sent: impl Display, total: impl Display),
    "[speedtest] Progress: {} / {} bytes",
    "[speedtest] Fortschritt: {} / {} Byte",
    "[speedtest] 进度: {} / {} 字节"
);

message!(
    speed_installed(value0: impl Debug, outcome: impl Debug),
    "[speedtest] ✅ Installed ({:?}) outcome={:?}",
    "[speedtest] ✅ Installiert ({:?}) Ergebnis={:?}",
    "[speedtest] ✅ 安装成功 ({:?}) outcome={:?}"
);

message!(
    speed_failed(e: impl Display),
    "[speedtest] ❌ Installation failed: {}",
    "[speedtest] ❌ Installation fehlgeschlagen: {}",
    "[speedtest] ❌ 安装失败: {}"
);

message!(
    storage_usage,
    "Usage: storage_info <addr> <authkey>",
    "Aufruf: storage_info <addr> <authkey>",
    "用法: storage_info <addr> <authkey>"
);

message!(
    storage_connect(value0: impl Display),
    "[storage] Connecting to {} ...",
    "[storage] Verbinde mit {} …",
    "[storage] 连接 {} ..."
);

message!(
    storage_auth(value0: impl Debug),
    "[storage] ✅ Authenticated ({:?})",
    "[storage] ✅ Authentifiziert ({:?})",
    "[storage] ✅ 认证成功 ({:?})"
);

message!(
    storage_timeout,
    "[storage] ❌ Response timed out",
    "[storage] ❌ Zeitüberschreitung beim Warten auf Antwort",
    "[storage] ❌ 等待响应超时"
);

message!(
    storage_end,
    "[storage] SPP disconnected",
    "[storage] SPP getrennt",
    "[storage] SPP 断开"
);

message!(
    storage_read(e: impl Display),
    "[storage] Read error: {}",
    "[storage] Lesefehler: {}",
    "[storage] 读取错误: {}"
);

message!(
    storage_plain(value0: impl Display, value1: impl Display),
    "[storage] Plaintext ({}B): {}",
    "[storage] Klartext ({} B): {}",
    "[storage] 明文({}B): {}"
);

message!(
    storage_parse(e: impl Display),
    "[storage] Parsing failed: {}",
    "[storage] Auswertung fehlgeschlagen: {}",
    "[storage] 解析失败: {}"
);

message!(
    storage_free(value0: impl Display),
    "[storage] ★ Available = {:.2} MB",
    "[storage] ★ Verfügbar: {:.2} MB",
    "[storage] ★ 可用 = {:.2} MB"
);

message!(
    storage_used(
        value0: impl Display,
        value1: impl Display,
        value2: impl Display,
        value3: impl Display,
    ),
    "[storage] ★ used={} bytes ({:.2} MB)  total={} bytes ({:.2} MB)",
    "[storage] ★ Belegt: {} Byte ({:.2} MB)  Gesamt: {} Byte ({:.2} MB)",
    "[storage] ★ 已用 {} 字节 ({:.2} MB)  共 {} 字节 ({:.2} MB)"
);
