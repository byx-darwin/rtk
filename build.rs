use std::collections::HashSet;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rustc-link-arg=/STACK:8388608");
    }

    let filters_dir = Path::new("src/filters");
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR must be set by Cargo");
    let dest = Path::new(&out_dir).join("builtin_filters.toml");

    println!("cargo:rerun-if-changed=src/filters");

    let mut files: Vec<_> = fs::read_dir(filters_dir)
        .expect("src/filters/ directory must exist")
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "toml"))
        .collect();

    files.sort_by_key(std::fs::DirEntry::file_name);

    let mut combined = String::from("schema_version = 1\n\n");

    for entry in &files {
        let content = fs::read_to_string(entry.path())
            .unwrap_or_else(|e| panic!("Failed to read {}: {e}", entry.path().display()));
        let _ = writeln!(
            combined,
            "# --- {} ---",
            entry.file_name().to_string_lossy()
        );
        combined.push_str(&content);
        combined.push_str("\n\n");
    }

    let parsed: toml::Value = combined.parse().unwrap_or_else(|e| {
        panic!(
            "TOML validation failed for combined filters:\n{e}\n\nCheck src/filters/*.toml files"
        )
    });

    if let Some(filters) = parsed.get("filters").and_then(|f| f.as_table()) {
        let mut seen: HashSet<String> = HashSet::new();
        for key in filters.keys() {
            assert!(
                seen.insert(key.clone()),
                "Duplicate filter name '{key}' found across src/filters/*.toml files"
            );
        }
    }

    fs::write(&dest, combined).expect("Failed to write combined builtin_filters.toml");
}
