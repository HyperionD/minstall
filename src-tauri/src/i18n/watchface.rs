use super::*;

message!(
    header,
    "Invalid watch face header. Expected 5A A5.",
    "Ungültiger Zifferblatt-Header. Erwartet: 5A A5.",
    "非法表盘文件：头部 magic 应为 5A A5"
);

message!(
    non_ascii(value0: impl Debug),
    "Non-ASCII watch face ID: {:?}",
    "Zifferblatt-ID enthält Nicht-ASCII-Zeichen: {:?}",
    "表盘 id 非 ASCII: {:?}"
);

message!(
    numeric(id_str: impl Debug),
    "Watch face ID must be numeric: {:?}",
    "Zifferblatt-ID muss numerisch sein: {:?}",
    "表盘 id 应为数字: {:?}"
);

message!(
    face_status(value0: impl Debug),
    "WatchFace prepare_status={:?} (expected READY)",
    "WatchFace prepare_status={:?} (READY erwartet)",
    "WatchFace prepare_status={:?}（非 READY）"
);

message!(
    mass_status(value0: impl Debug),
    "Mass prepare_status={:?} (expected READY)",
    "Mass prepare_status={:?} (READY erwartet)",
    "Mass prepare_status={:?}（非 READY）"
);

message!(
    storage_error,
    "Storage query timed out or returned an unexpected response",
    "Speicherabfrage abgelaufen oder unerwartete Antwort",
    "存储查询超时或响应异常"
);

message!(
    ack_timeout(seq_target: impl Display),
    "Timed out waiting for ACK seq={}",
    "Zeitüberschreitung beim Warten auf ACK seq={}",
    "等待 seq={} ACK 超时"
);

message!(
    ack_lost,
    "SPP disconnected while waiting for ACK",
    "SPP-Verbindung beim Warten auf ACK getrennt",
    "等待 ACK 期间 SPP 断开"
);

message!(
    face_response,
    "Watch face installation preparation response",
    "Antwort zur Vorbereitung der Zifferblattinstallation",
    "表盘安装准备响应"
);
