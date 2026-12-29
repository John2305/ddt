use std::{env, fs, path::PathBuf};
fn main() {
    let root = PathBuf::from("src/mechanics");
    println!("cargo:rerun-if-changed=src/mechanics");
    let mut names = fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s == "rs"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    names.sort();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(
        out.join("mechanic_names.rs"),
        format!("const MECHANICS: &[&str] = &{names:?};"),
    )
    .unwrap();
    let mut code = String::new();
    for name in &names {
        code += &format!(
            r#"mod {name} {{ include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/mechanics/{name}.rs")); }}"#
        );
    }
    code += "fn run(g:&mut Game,i:usize,m:&Move,phase:Phase){ match m.effect.as_str(){";
    for name in names {
        code += &format!(r#""{name}" => {name}::apply(g,i,m,phase),"#)
    }
    code += r#"other => panic!("unknown mechanic: {other}") } }"#;
    fs::write(out.join("registry.rs"), code).unwrap();
}
