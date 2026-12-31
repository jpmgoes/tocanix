// Generate one typed accessor per message. Missing keys, wrong argument counts
// and invalid format strings fail the build, even for the inactive locale.
use std::{collections::BTreeMap, env, fs, path::PathBuf};

fn messages(locale: &str) -> BTreeMap<String, String> {
    let file = format!("locales/{locale}.json");
    println!("cargo:rerun-if-changed={file}");
    serde_json::from_slice(&fs::read(file).unwrap()).unwrap()
}
fn main() {
    let pt = messages("pt-BR");
    let en = messages("en");
    assert!(pt.keys().eq(en.keys()), "Locale keys differ");
    let mut code = String::new();
    for (key, br) in &pt {
        let us = &en[key];
        let count = br.matches("{}").count();
        assert_eq!(
            count,
            us.matches("{}").count(),
            "{key}: placeholder mismatch"
        );
        if count == 0 {
            code.push_str(&format!(
                "pub fn {key}() -> &'static str {{ current().select({br:?}, {us:?}) }}\n"
            ));
        } else {
            let args = (0..count)
                .map(|i| format!("v{i}: impl std::fmt::Display"))
                .collect::<Vec<_>>()
                .join(",");
            let values = (0..count)
                .map(|i| format!("v{i}"))
                .collect::<Vec<_>>()
                .join(",");
            code.push_str(&format!("pub fn {key}({args}) -> String {{ match current() {{ Language::PtBr => format!({br:?},{values}), Language::En => format!({us:?},{values}) }} }}\n"));
        }
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("messages.rs"),
        code,
    )
    .unwrap();
}
