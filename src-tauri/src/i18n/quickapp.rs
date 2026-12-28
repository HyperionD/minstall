use super::*;

message!(
    zip(error: impl Display),
    "Invalid RPK ZIP archive: {}",
    "Ungültiges RPK-ZIP-Archiv: {}",
    "无效的 RPK ZIP 包: {}"
);

message!(
    manifest_missing(error: impl Display),
    "RPK is missing manifest.json: {}",
    "manifest.json fehlt im RPK: {}",
    "RPK 缺少 manifest.json: {}"
);

message!(
    manifest_large,
    "RPK manifest.json is too large",
    "manifest.json im RPK ist zu groß",
    "RPK manifest.json 过大"
);

message!(
    manifest_read(error: impl Display),
    "Could not read RPK manifest.json: {}",
    "manifest.json im RPK nicht lesbar: {}",
    "读取 RPK manifest.json 失败: {}"
);

message!(
    manifest_parse(error: impl Display),
    "Could not parse RPK manifest.json: {}",
    "manifest.json im RPK ungültig: {}",
    "解析 RPK manifest.json 失败: {}"
);

message!(
    manifest_name,
    "RPK manifest is missing the package or app name",
    "Paket- oder App-Name fehlt im RPK-Manifest",
    "RPK manifest 缺少应用包名或名称"
);

message!(
    manifest_version,
    "RPK manifest is missing the version name",
    "Versionsname fehlt im RPK-Manifest",
    "RPK manifest 缺少版本名称"
);

message!(
    not_watch,
    "RPK is not a watch Quick App",
    "RPK ist keine Quick App für Uhren (watch)",
    "RPK 不是 watch 快应用"
);

message!(empty_file, "File is empty", "Datei ist leer", "文件为空");

message!(
    app_prepare,
    "Quick App installation preparation response",
    "Antwort zur Vorbereitung der Quick-App-Installation",
    "快应用安装准备响应"
);

message!(
    app_prepare_error(value0: impl Debug),
    "Quick App installation preparation failed: {:?}",
    "Vorbereitung der Quick-App-Installation fehlgeschlagen: {:?}",
    "快应用安装准备失败: {:?}"
);

message!(
    mass_response,
    "MASS preparation response",
    "Antwort zur MASS-Vorbereitung",
    "MASS 准备响应"
);

message!(
    mass_failed(value0: impl Debug),
    "MASS preparation failed: {:?}",
    "MASS-Vorbereitung fehlgeschlagen: {:?}",
    "MASS 准备失败: {:?}"
);

message!(
    app_result,
    "Quick App installation result",
    "Ergebnis der Quick-App-Installation",
    "快应用安装结果"
);

message!(
    app_failed(code: impl Display),
    "Quick App installation failed with device code={}",
    "Quick-App-Installation fehlgeschlagen mit Gerätecode {}",
    "快应用安装失败，设备返回 code={}"
);

message!(
    app_no_code,
    "Missing Quick App installation result code",
    "Ergebniscode der Quick-App-Installation fehlt",
    "快应用安装结果缺少 code"
);
