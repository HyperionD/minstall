use super::*;

message!(
    retrieve_task(error: impl Display),
    "Key retrieval task failed: {}",
    "Schlüsselabruf fehlgeschlagen: {}",
    "读取 authkey 任务失败: {}"
);

message!(
    save_task(error: impl Display),
    "Key storage task failed: {}",
    "Speichern des Schlüssels fehlgeschlagen: {}",
    "保存 authkey 任务失败: {}"
);

message!(
    remove_task(error: impl Display),
    "Key removal task failed: {}",
    "Löschen des Schlüssels fehlgeschlagen: {}",
    "清除 authkey 任务失败: {}"
);

message!(
    face_task(e: impl Display),
    "Watch face read task failed: {}",
    "Lesen des Zifferblatts fehlgeschlagen: {}",
    "读取表盘任务失败: {}"
);

message!(
    read_face(e: impl Display),
    "Could not read watch face file: {}",
    "Zifferblattdatei nicht lesbar: {}",
    "读取表盘文件失败: {}"
);

message!(
    app_task(e: impl Display),
    "Quick App read task failed: {}",
    "Lesen der Quick App fehlgeschlagen: {}",
    "读取快应用任务失败: {}"
);

message!(
    read_app(e: impl Display),
    "Could not read Quick App file: {}",
    "Quick-App-Datei nicht lesbar: {}",
    "读取快应用文件失败: {}"
);

message!(
    launch_task(error: impl Display),
    "File picker launch task failed: {}",
    "Start der Dateiauswahl fehlgeschlagen: {}",
    "启动文件选择任务失败: {}"
);

message!(
    query_task(error: impl Display),
    "File picker query task failed: {}",
    "Abfrage der Dateiauswahl fehlgeschlagen: {}",
    "查询文件选择任务失败: {}"
);

message!(
    cleanup_task(error: impl Display),
    "File picker cleanup task failed: {}",
    "Bereinigen der Dateiauswahl fehlgeschlagen: {}",
    "清理文件选择任务失败: {}"
);

message!(
    key_task(e: impl Display),
    "Key retrieval task failed: {}",
    "Schlüsselabruf fehlgeschlagen: {}",
    "authkey 读取任务失败: {}"
);

message!(
    settings_task(e: impl Display),
    "Settings launch task failed: {}",
    "Öffnen der Einstellungen fehlgeschlagen: {}",
    "打开设置页任务失败: {}"
);

message!(
    startup,
    "Could not start Tauri application",
    "Tauri-Anwendung konnte nicht gestartet werden",
    "无法启动 Tauri 应用"
);
