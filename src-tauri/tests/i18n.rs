use minstall_lib::{ble::errors::BleError, i18n};

// Isolate the global language from the library tests in a separate process.
#[test]
fn command_changes_nested_errors_across_threads() {
    for (locale, expected) in [
        ("de", "Dateifehler: Datei ist leer"),
        ("zh", "文件错误: 文件为空"),
        ("fr", "Erreur de fichier : Le fichier est vide"),
        ("es", "Error de archivo: El archivo está vacío"),
        ("zz", "File error: File is empty"),
    ] {
        i18n::set_language(locale.into());
        let message =
            std::thread::spawn(|| BleError::FileError(i18n::empty_file().into()).to_string())
                .join()
                .unwrap();
        assert_eq!(message, expected);
    }
}
