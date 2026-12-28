use super::*;

message!(
    picker_parse(error: impl Display),
    "Could not parse file picker status: {}",
    "Status der Dateiauswahl ungültig: {}",
    "解析文件选择状态失败: {}"
);

message!(
    request_limit,
    "File picker request ID exceeds the Android limit",
    "Anfrage-ID der Dateiauswahl überschreitet das Android-Limit",
    "文件选择请求 ID 超出 Android 支持范围"
);

message!(
    picker_attach(error: impl Display),
    "JNI attach failed: {}",
    "JNI-Anbindung fehlgeschlagen: {}",
    "JNI attach 失败: {}"
);

message!(
    picker_open(error: impl Display),
    "Could not open file picker: {}",
    "Dateiauswahl konnte nicht geöffnet werden: {}",
    "启动文件选择器失败: {}"
);

message!(
    picker_start(error: impl Display),
    "Could not read file picker startup status: {}",
    "Startstatus der Dateiauswahl nicht lesbar: {}",
    "读取文件选择启动状态失败: {}"
);

message!(
    picker_busy,
    "File selection already in progress",
    "Dateiauswahl läuft bereits",
    "已有文件选择请求进行中"
);

message!(
    picker_query(error: impl Display),
    "Could not query file picker result: {}",
    "Ergebnis der Dateiauswahl nicht abrufbar: {}",
    "查询文件选择结果失败: {}"
);

message!(
    picker_read(error: impl Display),
    "Could not read file picker result: {}",
    "Ergebnis der Dateiauswahl nicht lesbar: {}",
    "读取文件选择结果失败: {}"
);

message!(
    picker_convert(error: impl Display),
    "Could not convert file picker result: {}",
    "Ergebnis der Dateiauswahl konnte nicht konvertiert werden: {}",
    "转换文件选择结果失败: {}"
);

message!(
    picker_clear(error: impl Display),
    "Could not clear file picker result: {}",
    "Ergebnis der Dateiauswahl konnte nicht gelöscht werden: {}",
    "清理文件选择结果失败: {}"
);

message!(
    filename(error: impl Display),
    "Could not convert file name: {}",
    "Dateiname konnte nicht konvertiert werden: {}",
    "转换文件名失败: {}"
);

message!(
    selected_read(error: impl Display),
    "Could not read selected file: {}",
    "Ausgewählte Datei nicht lesbar: {}",
    "读取所选文件失败: {}"
);

message!(
    byte_array(error: impl Display),
    "Could not read file byte array: {}",
    "Byte-Array der Datei nicht lesbar: {}",
    "读取文件字节数组失败: {}"
);

message!(
    file_bytes(error: impl Display),
    "Could not convert file bytes: {}",
    "Dateibytes konnten nicht konvertiert werden: {}",
    "转换文件字节失败: {}"
);

message!(
    jni_scan(e: impl Display),
    "JNI scan failed: {}",
    "JNI-Suche fehlgeschlagen: {}",
    "JNI 调 scan 失败: {}"
);

message!(
    jni_array(e: impl Display),
    "JNI array return failed: {}",
    "JNI-Array-Rückgabe fehlgeschlagen: {}",
    "JNI 返回数组失败: {}"
);

message!(
    array_length(e: impl Display),
    "Could not read array length: {}",
    "Array-Länge nicht lesbar: {}",
    "数组长度失败: {}"
);

message!(
    array_element(e: impl Display),
    "Could not read array element: {}",
    "Array-Element nicht lesbar: {}",
    "数组元素失败: {}"
);

message!(
    picker_save(detail: impl Display),
    "Could not save selected file: {}",
    "Ausgewählte Datei konnte nicht gespeichert werden: {}",
    "保存所选文件失败: {}"
);

message!(
    picker_context,
    "AppContext not initialized",
    "AppContext nicht initialisiert",
    "AppContext 未初始化"
);

message!(
    picker_timeout,
    "File selection timed out",
    "Zeitüberschreitung bei der Dateiauswahl",
    "文件选择请求已超时"
);
