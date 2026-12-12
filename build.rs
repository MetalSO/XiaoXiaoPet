use std::{collections::BTreeSet, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=ui");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/pets/xiaoxiao");
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("manifest.json")).unwrap()).unwrap();
    let mut paths = BTreeSet::from([manifest["image"].as_str().expect("missing idle image")]);
    if let Some(bindings) = manifest["on"].as_object() {
        for name in bindings.values() {
            assert!(
                manifest["actions"][name.as_str().unwrap()].is_object(),
                "unknown action {name}"
            );
        }
    }
    if let Some(actions) = manifest["actions"].as_object() {
        for (name, action) in actions {
            let frames = action["frames"].as_array().expect("expected frames array");
            assert!(
                !frames.is_empty() && action["fps"].as_f64().unwrap_or_default() > 0.,
                "invalid action {name}"
            );
            paths.extend(
                frames
                    .iter()
                    .map(|f| f.as_str().expect("expected frame path")),
            );
        }
    }
    let mut code = String::from("&[");
    for path in paths {
        let file = root.join(path);
        assert!(
            file.is_file()
                && file
                    .canonicalize()
                    .unwrap()
                    .starts_with(root.canonicalize().unwrap()),
            "invalid image {path}"
        );
        code.push_str(&format!("({path:?}, include_bytes!({file:?}) as &[u8]),"));
    }
    code.push(']');
    fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("frames.rs"),
        code,
    )
    .unwrap();
    winresource::WindowsResource::new()
        .set_icon("assets/icons/app.ico")
        .compile()
        .unwrap();
    slint_build::compile("ui/pet.slint").unwrap();
}
