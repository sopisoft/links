use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=dist");
    let dist = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("dist");
    let manifest = dist.join(".vite/manifest.json");
    let mut output = String::new();
    if manifest.is_file() {
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(manifest).unwrap()).unwrap();
        let entry = &manifest["src/web/main.ts"];
        let file = entry["file"].as_str().expect("missing Vite entry");
        let styles: Vec<_> = entry["css"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|value| value.as_str().unwrap())
            .collect();
        output.push_str(&format!(
            "pub const ENTRY: Option<&str> = Some({file:?});\n"
        ));
        output.push_str(&format!("pub const STYLES: &[&str] = &{styles:?};\n"));
    } else {
        output
            .push_str("pub const ENTRY: Option<&str> = None;\npub const STYLES: &[&str] = &[];\n");
    }
    output.push_str(
        "pub fn asset(name: &str) -> Option<(&'static str, &'static [u8])> { match name {\n",
    );
    if dist.is_dir() {
        for file in fs::read_dir(&dist).unwrap() {
            let path = file.unwrap().path();
            let mime = match path.extension().and_then(|ext| ext.to_str()) {
                Some("js") => "text/javascript; charset=utf-8",
                Some("css") => "text/css; charset=utf-8",
                Some("woff2") => "font/woff2",
                Some("woff") => "font/woff",
                Some("svg") => "image/svg+xml",
                _ => continue,
            };
            output.push_str(&format!(
                "{:?} => Some(({mime:?}, include_bytes!({path:?}))),\n",
                path.file_name().unwrap().to_str().unwrap()
            ));
        }
    }
    output.push_str("_ => None, } }");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("frontend.rs"),
        output,
    )
    .unwrap();
}
