use super::*;

message!(
    no_vm,
    "JavaVM not initialized (BleRfcomm.init was not called)",
    "JavaVM nicht initialisiert (BleRfcomm.init wurde nicht aufgerufen)",
    "JavaVM 未初始化（BleRfcomm.init 未调用）"
);

message!(
    attach(e: impl Display),
    "JNI attach failed: {}",
    "JNI-Anbindung fehlgeschlagen: {}",
    "JNI attach 失败: {}"
);

message!(
    read_key(e: impl Display),
    "JNI AuthkeyReader.read failed: {}",
    "JNI AuthkeyReader.read fehlgeschlagen: {}",
    "JNI 调 AuthkeyReader.read 失败: {}"
);

message!(
    jni_result(e: impl Display),
    "Could not read JNI return value: {}",
    "JNI-Rückgabewert nicht lesbar: {}",
    "JNI 返回值失败: {}"
);

message!(
    read_saved(e: impl Display),
    "JNI AuthkeyReader.readSaved failed: {}",
    "JNI AuthkeyReader.readSaved fehlgeschlagen: {}",
    "JNI 调 AuthkeyReader.readSaved 失败: {}"
);

message!(
    key_string(e: impl Display),
    "Could not create JNI authentication key string: {}",
    "JNI-Zeichenfolge für Schlüssel konnte nicht erstellt werden: {}",
    "JNI 创建 authkey 字符串失败: {}"
);

message!(
    save_key(e: impl Display),
    "JNI AuthkeyReader.saveSaved failed: {}",
    "JNI AuthkeyReader.saveSaved fehlgeschlagen: {}",
    "JNI 调 AuthkeyReader.saveSaved 失败: {}"
);

message!(
    save_result(e: impl Display),
    "Could not parse JNI save result: {}",
    "JNI-Speicherergebnis ungültig: {}",
    "JNI 保存结果解析失败: {}"
);

message!(
    keystore_save,
    "Could not save key to Android Keystore",
    "Schlüssel konnte nicht im Android Keystore gespeichert werden",
    "Android Keystore 保存 authkey 失败"
);

message!(
    clear_key(e: impl Display),
    "JNI AuthkeyReader.clearSaved failed: {}",
    "JNI AuthkeyReader.clearSaved fehlgeschlagen: {}",
    "JNI 调 AuthkeyReader.clearSaved 失败: {}"
);

message!(
    clear_result(e: impl Display),
    "Could not parse JNI deletion result: {}",
    "JNI-Löschergebnis ungültig: {}",
    "JNI 清除结果解析失败: {}"
);

message!(
    keystore_remove,
    "Could not remove key from Android Keystore",
    "Schlüssel konnte nicht aus dem Android Keystore entfernt werden",
    "清除 Android Keystore authkey 失败"
);

message!(
    settings(e: impl Display),
    "JNI openStorageSettings failed: {}",
    "JNI openStorageSettings fehlgeschlagen: {}",
    "JNI 调 openStorageSettings 失败: {}"
);

message!(
    bad_address(address: impl Display),
    "Invalid Bluetooth address: {}",
    "Ungültige Bluetooth-Adresse: {}",
    "无效蓝牙地址: {}"
);

message!(
    agent(e: impl Display),
    "Could not register pairing agent: {}",
    "Kopplungsagent konnte nicht registriert werden: {}",
    "注册配对 agent 失败: {}"
);

message!(
    pair,
    "[minstall] Device not paired. Starting pairing. Confirm the prompt...",
    "[minstall] Gerät nicht gekoppelt. Bitte Kopplung bestätigen…",
    "[minstall] 设备未配对，发起配对（请在弹窗确认）..."
);

message!(
    profile(e: impl Display),
    "Could not register SPP profile: {}",
    "SPP-Profil konnte nicht registriert werden: {}",
    "注册 SPP Profile 失败: {}"
);

message!(
    device_connect(e: impl Display),
    "[minstall] Device.Connect() failed: {}",
    "[minstall] Device.Connect() fehlgeschlagen: {}",
    "[minstall] Device.Connect() 失败: {}"
);

message!(
    already_connected,
    "[minstall] Already connected. Skipping Connect()",
    "[minstall] Bereits verbunden. Connect() wird übersprungen.",
    "[minstall] 设备已连接，跳过 Connect()"
);

message!(
    profile_error(e: impl Display),
    "[minstall] ConnectProfile returned an error (ignored while waiting for ConnectRequest): {}",
    "[minstall] ConnectProfile-Fehler (beim Warten auf ConnectRequest ignoriert): {}",
    "[minstall] ConnectProfile 返回错误（忽略，等待 ConnectRequest）: {}"
);

message!(
    no_profile,
    "Missing SPP profile handle",
    "SPP-Profil fehlt",
    "SPP Profile 句柄丢失"
);

message!(
    spp_timeout,
    "Timed out waiting for the SPP connection",
    "Zeitüberschreitung beim Warten auf die SPP-Verbindung",
    "等待 SPP 连接建立超时"
);

message!(
    spp_end,
    "SPP profile connection stream ended",
    "Verbindungsstrom des SPP-Profils beendet",
    "SPP Profile 连接流已结束"
);

message!(
    spp_accept(e: impl Display),
    "Could not accept SPP connection: {}",
    "SPP-Verbindung konnte nicht angenommen werden: {}",
    "accept SPP 连接失败: {}"
);

message!(disconnected, "Disconnected", "Getrennt", "未连接");

message!(
    not_authenticated,
    "Not authenticated. Connect and enter your authentication key first.",
    "Nicht authentifiziert. Bitte zuerst verbinden und Schlüssel eingeben.",
    "尚未认证（请先连接并输入 authkey）"
);

message!(
    no_loader,
    "ClassLoader not cached (BleRfcomm.init was not called)",
    "ClassLoader nicht zwischengespeichert (BleRfcomm.init wurde nicht aufgerufen)",
    "ClassLoader 未缓存（BleRfcomm.init 未调用）"
);

message!(
    jni_string(e: impl Display),
    "JNI string operation failed: {}",
    "JNI-Zeichenfolgenoperation fehlgeschlagen: {}",
    "JNI 字符串失败: {}"
);

message!(
    load_class(e: impl Display),
    "JNI loadClass failed: {}",
    "JNI loadClass fehlgeschlagen: {}",
    "JNI loadClass 失败: {}"
);

message!(
    class_error(e: impl Display),
    "JNI loadClass returned an error: {}",
    "JNI loadClass meldet Fehler: {}",
    "JNI loadClass 返回失败: {}"
);

message!(
    loader_cache(value0: impl Display),
    "[minstall-jni] ClassLoader cache {}",
    "[minstall-jni] ClassLoader-Cache: {}",
    "[minstall-jni] ClassLoader 缓存 {}"
);

message!(ready, "Ready", "Bereit", "成功");

message!(
    cached,
    "Already cached",
    "Bereits gespeichert",
    "重复调用（已缓存）"
);

message!(
    loader_reference,
    "[minstall-jni] Could not create global ClassLoader reference",
    "[minstall-jni] Globale ClassLoader-Referenz konnte nicht erstellt werden",
    "[minstall-jni] ClassLoader global ref 失败"
);

message!(
    loader_result,
    "[minstall-jni] Could not parse getClassLoader result",
    "[minstall-jni] Ungültiges getClassLoader-Ergebnis",
    "[minstall-jni] getClassLoader 返回值解析失败"
);

message!(
    loader_call,
    "[minstall-jni] getClassLoader call failed",
    "[minstall-jni] getClassLoader fehlgeschlagen",
    "[minstall-jni] getClassLoader 调用失败"
);

message!(
    bad_fd,
    "Invalid Android Bluetooth file descriptor",
    "Ungültiger Android-Bluetooth-Dateideskriptor",
    "Android 蓝牙 fd 无效"
);

message!(
    jni_connect(e: impl Display),
    "JNI connect failed: {}",
    "JNI connect fehlgeschlagen: {}",
    "JNI 调 connect 失败: {}"
);

message!(
    adapter,
    "Bluetooth adapter unavailable",
    "Bluetooth-Adapter nicht verfügbar",
    "蓝牙适配器不可用"
);

message!(
    scan_timeout,
    "Scan timed out",
    "Zeitüberschreitung bei der Suche",
    "扫描超时"
);

message!(
    connect_error(value0: impl Display),
    "Connection failed: {}",
    "Verbindung fehlgeschlagen: {}",
    "连接失败: {}"
);

message!(
    auth_error(value0: impl Display),
    "Authentication failed: {}",
    "Authentifizierung fehlgeschlagen: {}",
    "认证失败: {}"
);

message!(
    transfer_error(chunk: impl Display, detail: impl Display),
    "Transfer failed (chunk {}): {}",
    "Übertragung fehlgeschlagen (Block {}): {}",
    "推送失败 (chunk {}): {}"
);

message!(
    file_error(value0: impl Display),
    "File error: {}",
    "Dateifehler: {}",
    "文件错误: {}"
);
