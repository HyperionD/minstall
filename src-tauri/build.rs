use std::{collections::BTreeMap, env, fmt::Write, fs, path::PathBuf};

use serde_json::Value;

fn main() {
    println!("cargo:rerun-if-changed=../locales");
    let mut catalogs = BTreeMap::new();
    for entry in fs::read_dir("../locales").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let code = path.file_stem().unwrap().to_str().unwrap().to_owned();
        let data = fs::read_to_string(&path).unwrap();
        let catalog: Value =
            serde_json::from_str(&data).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        catalogs.insert(code, catalog);
    }

    // Emit literals so rustc checks every translated format string, including
    // Android-only messages when compiling on Linux. No files are read at runtime.
    let codes: Vec<_> = catalogs.keys().collect();
    let mut output = format!("const LANGUAGES: &[&str] = &{codes:?};\n");
    output.push_str("macro_rules! translate {\n");
    for key in catalogs["en"]["backend"].as_object().unwrap().keys() {
        assert!(key
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_'));
        writeln!(
            output,
            "({key}, $render:ident $(, $arg:expr)*) => {{ match current() {{"
        )
        .unwrap();
        for (index, (code, catalog)) in catalogs.iter().enumerate() {
            let text = catalog["backend"][key]
                .as_str()
                .unwrap_or_else(|| panic!("{code}.json: missing backend.{key}"));
            writeln!(output, "{index} => $render!({text:?} $(, $arg)*),").unwrap();
        }
        output.push_str("_ => unreachable!(), } };\n");
    }
    output.push_str("}\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("translations.rs"), output).unwrap();
    tauri_build::build()
}
