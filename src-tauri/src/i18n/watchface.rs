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
    uploaded(total: impl Display, value1: impl Debug),
    "[minstall] MASS uploaded {} chunks in {:?}",
    "[minstall] MASS hat {} Blöcke in {:?} übertragen",
    "[minstall] MASS 上传完成 {} 块 耗时 {:?}"
);

message!(
    ack_average(avg_wait: impl Display, value1: impl Display),
    "[minstall] Average ACK wait per batch {:.3}s ({} batches)",
    "[minstall] Mittlere ACK-Wartezeit pro Gruppe {:.3} s ({} Gruppen)",
    "[minstall] 平均每批 ACK 等待 {:.3}s（共 {} 批）"
);

message!(
    unsuccessful(code: impl Display),
    "[minstall] InstallResult code={} (unsuccessful)",
    "[minstall] InstallResult code={} (fehlgeschlagen)",
    "[minstall] InstallResult code={}（非成功）"
);

message!(no_result, "[minstall] No InstallResult after 10 seconds. The band often omits it. Ending wait.", "[minstall] Kein InstallResult nach 10 Sekunden. Das Band sendet es häufig nicht. Warten beendet.", "[minstall] InstallResult 10s 未收到（手环常不推），不再等待");

message!(
    face_count(value0: impl Display),
    "[minstall] Found {} watch faces",
    "[minstall] {} Zifferblätter gefunden",
    "[minstall] 列表查询：{} 个表盘"
);

message!(
    face_confirm(wp_id: impl Display),
    "[minstall] ★ Watch face list confirms installation of {}",
    "[minstall] ★ Zifferblattliste bestätigt Installation von {}",
    "[minstall] ★ 表盘列表确认：{} 已安装"
);

message!(face_unconfirmed(wp_id: impl Display), "[minstall] {} is not listed yet. The band may still be saving it. Marked as transferred.", "[minstall] {} noch nicht gelistet. Das Band speichert eventuell noch. Als übertragen markiert.", "[minstall] 列表未见 {}（可能仍在写入），按已传输处理");

message!(
    list_send(value0: impl Display),
    "[minstall] Sending GET_INSTALLED_LIST seq={}",
    "[minstall] Sende GET_INSTALLED_LIST seq={}",
    "[minstall] GET_INSTALLED_LIST 发送 seq={}"
);

message!(
    list_write,
    "[minstall] GET_INSTALLED_LIST write failed",
    "[minstall] Schreiben von GET_INSTALLED_LIST fehlgeschlagen",
    "[minstall] GET_INSTALLED_LIST 写入失败"
);

message!(
    list_wait,
    "[minstall] GET_INSTALLED_LIST response timed out",
    "[minstall] Zeitüberschreitung bei GET_INSTALLED_LIST",
    "[minstall] GET_INSTALLED_LIST 等待响应超时"
);

message!(
    list_failed,
    "[minstall] GET_INSTALLED_LIST read failed or connection closed",
    "[minstall] Lesefehler bei GET_INSTALLED_LIST oder Verbindung geschlossen",
    "[minstall] GET_INSTALLED_LIST 读取失败/断开"
);

message!(
    packet(value0: impl Debug, value1: impl Debug),
    "[minstall] Received WearPacket typ={:?} id={:?}",
    "[minstall] WearPacket empfangen typ={:?} id={:?}",
    "[minstall] 收到 WearPacket typ={:?} id={:?}"
);

message!(
    parsed(value0: impl Display, value1: impl Debug),
    "[minstall] Parsed {} watch faces: {:?}",
    "[minstall] {} Zifferblätter ausgewertet: {:?}",
    "[minstall] 解析到 {} 个表盘: {:?}"
);

message!(
    raw(value0: impl Display),
    "[minstall] Raw response body in hex (first 256 bytes): {}",
    "[minstall] Rohantwort in Hex (erste 256 Byte): {}",
    "[minstall] 原始响应 body hex (前 256B): {}"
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
    ack_received(seq_target: impl Display),
    "[minstall] Received ACK seq={}",
    "[minstall] ACK empfangen seq={}",
    "[minstall] ACK seq={} 已收到"
);

message!(
    face_response,
    "Watch face installation preparation response",
    "Antwort zur Vorbereitung der Zifferblattinstallation",
    "表盘安装准备响应"
);
