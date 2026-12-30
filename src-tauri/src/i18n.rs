//! Application-wide language for the single Tauri window and its worker threads.
use std::fmt::{Debug, Display};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;

include!(concat!(env!("OUT_DIR"), "/translations.rs"));

fn parse(locale: &str) -> usize {
    let normalized = locale
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .replace('_', "-")
        .to_ascii_lowercase();
    let mut tag = normalized.as_str();
    loop {
        if let Some(index) = LANGUAGES
            .iter()
            .position(|code| code.eq_ignore_ascii_case(tag))
        {
            return index;
        }
        match tag.rsplit_once('-') {
            Some((parent, _)) => tag = parent,
            None => return LANGUAGES.iter().position(|code| *code == "en").unwrap(),
        }
    }
}

// Standalone CLI tools have no WebView to supply a preference.
static LANGUAGE: LazyLock<AtomicUsize> = LazyLock::new(|| {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default();
    AtomicUsize::new(parse(&locale))
});

#[tauri::command]
pub fn set_language(language: String) {
    LANGUAGE.store(parse(&language), Ordering::Relaxed);
}

// Only log-only operations opt in. Never change the global UI language
// while an async operation is suspended or running on another worker.
tokio::task_local! { static LOG_LANGUAGE: usize; }

pub(crate) async fn for_log<T>(operation: impl std::future::Future<Output = T>) -> T {
    LOG_LANGUAGE.scope(parse("en"), operation).await
}

fn current() -> usize {
    LOG_LANGUAGE
        .try_with(|language| *language)
        .unwrap_or_else(|_| LANGUAGE.load(Ordering::Relaxed))
}

// The declarations below fix the Rust API independently of the number of locales.
macro_rules! message {
    ($name:ident) => {
        pub fn $name() -> &'static str {
            translate!($name, concat)
        }
    };
    ($name:ident($($arg:ident: $ty:ty),+ $(,)?)) => {
        pub fn $name($($arg: $ty),+) -> String {
            translate!($name, format, $($arg),+)
        }
    };
}

// bluetooth
message!(no_vm);
message!(attach(e: impl Display));
message!(read_key(e: impl Display));
message!(jni_result(e: impl Display));
message!(read_saved(e: impl Display));
message!(key_string(e: impl Display));
message!(save_key(e: impl Display));
message!(save_result(e: impl Display));
message!(keystore_save);
message!(clear_key(e: impl Display));
message!(clear_result(e: impl Display));
message!(keystore_remove);
message!(settings(e: impl Display));
message!(bad_address(address: impl Display));
message!(agent(e: impl Display));
message!(profile(e: impl Display));
message!(no_profile);
message!(spp_timeout);
message!(spp_end);
message!(spp_accept(e: impl Display));
message!(disconnected);
message!(not_authenticated);
message!(no_loader);
message!(jni_string(e: impl Display));
message!(load_class(e: impl Display));
message!(class_error(e: impl Display));
message!(bad_fd);
message!(jni_connect(e: impl Display));
message!(adapter);
message!(scan_timeout);
message!(connect_error(value0: impl Display));
message!(auth_error(value0: impl Display));
message!(transfer_error(chunk: impl Display, detail: impl Display));
message!(file_error(value0: impl Display));

// cli
message!(list_usage);
message!(list_connect(value0: impl Display));
message!(connect_failed);
message!(list_connected(value0: impl Debug));
message!(connection);
message!(auth_failed);
message!(list_auth(value0: impl Debug));
message!(write_failed);
message!(list_timeout);
message!(list_end);
message!(list_read(e: impl Display));
message!(list_frame(pt: impl Display, seq: impl Display, value2: impl Display));
message!(list_plain(value0: impl Display, value1: impl Display));
message!(speed_usage);
message!(speed_connect(addr: impl Display));
message!(speed_connected(value0: impl Debug));
message!(speed_auth(value0: impl Debug));
message!(no_session);
message!(face_read);
message!(speed_progress(sent: impl Display, total: impl Display));
message!(speed_installed(value0: impl Debug, outcome: impl Debug));
message!(speed_failed(e: impl Display));
message!(storage_usage);
message!(storage_connect(value0: impl Display));
message!(storage_auth(value0: impl Debug));
message!(storage_timeout);
message!(storage_end);
message!(storage_read(e: impl Display));
message!(storage_plain(value0: impl Display, value1: impl Display));
message!(storage_parse(e: impl Display));
message!(storage_free(value0: impl Display));
message!(
    storage_used(
        value0: impl Display,
        value1: impl Display,
        value2: impl Display,
        value3: impl Display,
    )
);

// commands
message!(retrieve_task(error: impl Display));
message!(save_task(error: impl Display));
message!(remove_task(error: impl Display));
message!(face_task(e: impl Display));
message!(read_face(e: impl Display));
message!(app_task(e: impl Display));
message!(read_app(e: impl Display));
message!(launch_task(error: impl Display));
message!(query_task(error: impl Display));
message!(cleanup_task(error: impl Display));
message!(key_task(e: impl Display));
message!(settings_task(e: impl Display));
message!(startup);

// picker
message!(picker_parse(error: impl Display));
message!(request_limit);
message!(picker_attach(error: impl Display));
message!(picker_open(error: impl Display));
message!(picker_start(error: impl Display));
message!(picker_busy);
message!(picker_query(error: impl Display));
message!(picker_read(error: impl Display));
message!(picker_convert(error: impl Display));
message!(picker_clear(error: impl Display));
message!(filename(error: impl Display));
message!(selected_read(error: impl Display));
message!(byte_array(error: impl Display));
message!(file_bytes(error: impl Display));
message!(jni_scan(e: impl Display));
message!(jni_array(e: impl Display));
message!(array_length(e: impl Display));
message!(array_element(e: impl Display));
message!(picker_save(detail: impl Display));
message!(picker_context);
message!(picker_timeout);

// protocol
message!(timeout(label: impl Display));
message!(spp_lost(label: impl Display));
message!(key_length(authkey_len: impl Display));
message!(nonce_parse);
message!(nonce_missing);
message!(hmac_missing);
message!(nonce_length(value0: impl Display));
message!(hmac_failed);
message!(auth_complete);
message!(preamble(value0: impl Debug));
message!(crc(given_crc: impl std::fmt::LowerHex));
message!(spp_write(e: impl Display));
message!(spp_read(e: impl Display));
message!(field_bounds);
message!(wire_type(other: impl Display));
message!(varint_short);
message!(varint_long);
message!(hmac_length);
message!(aes_length);
message!(ccm);

// quickapp
message!(zip(error: impl Display));
message!(manifest_missing(error: impl Display));
message!(manifest_large);
message!(manifest_read(error: impl Display));
message!(manifest_parse(error: impl Display));
message!(manifest_name);
message!(manifest_version);
message!(not_watch);
message!(empty_file);
message!(app_prepare);
message!(app_prepare_error(value0: impl Debug));
message!(mass_response);
message!(mass_failed(value0: impl Debug));
message!(app_result);
message!(app_failed(code: impl Display));
message!(app_no_code);

// storage
message!(key_format);
message!(secret_service(error: impl Display));
message!(secure_init(error: impl Display));
message!(secure_read(error: impl Display));
message!(secure_save(error: impl Display));
message!(secure_remove(error: impl Display));

// watchface
message!(header);
message!(non_ascii(value0: impl Debug));
message!(numeric(id_str: impl Debug));
message!(face_status(value0: impl Debug));
message!(mass_status(value0: impl Debug));
message!(storage_error);
message!(ack_timeout(seq_target: impl Display));
message!(ack_lost);
message!(face_response);

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn logs_use_english_without_changing_ui_messages() {
        LOG_LANGUAGE
            .scope(parse("de"), async {
                assert_eq!(empty_file(), "Datei ist leer");
                let text = for_log(async {
                    tokio::task::yield_now().await;
                    file_error(empty_file())
                })
                .await;
                assert_eq!(text, "File error: File is empty");
                assert_eq!(empty_file(), "Datei ist leer");
            })
            .await;
    }

    #[test]
    fn regional_locales_and_fallback() {
        assert_eq!(parse("DE_test.UTF-8"), parse("de"));
        assert_eq!(parse("ZH-test"), parse("zh"));
        assert_eq!(LANGUAGES[parse("fr_test.UTF-8")], "fr");
        assert_eq!(LANGUAGES[parse("es-test")], "es");
        assert_eq!(LANGUAGES[parse("zz")], "en");
        assert_eq!(parse(""), parse("en"));
    }
}
