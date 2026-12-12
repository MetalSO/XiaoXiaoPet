use std::{collections::BTreeSet, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=ui");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/pets/xiaoxiao");
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("manifest.json")).unwrap()).unwrap();
    let mut paths = BTreeSet::from([manifest["image"].as_str().expect("missing idle image")]);
    for key in ["bubbleLines", "idleActions"] {
        assert!(
            manifest[key]
                .as_array()
                .is_some_and(|lines| lines.iter().all(|line| line.is_string())),
            "invalid {key}"
        );
    }
    for key in ["actions", "on"] {
        assert!(
            manifest.get(key).is_none_or(|value| value.is_object()),
            "invalid {key}"
        );
    }
    if let Some(bindings) = manifest["on"].as_object() {
        for (event, name) in bindings {
            assert!(
                matches!(event.as_str(), "click" | "drag"),
                "unknown event {event}"
            );
            assert!(
                manifest["actions"][name.as_str().unwrap()].is_object(),
                "unknown action {name}"
            );
        }
    }
    if let Some(actions) = manifest["actions"].as_object() {
        for (name, action) in actions {
            let frames = action["frames"].as_array().expect("expected frames array");
            let fps = action["fps"].as_f64().unwrap_or_default() as f32;
            assert!(
                !frames.is_empty()
                    && fps.is_finite()
                    && fps > 0.
                    && action.get("loop").is_none_or(|flag| flag.is_boolean()),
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
    let mut sizes = std::collections::HashMap::new();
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
        let image =
            image::load_from_memory_with_format(&fs::read(&file).unwrap(), image::ImageFormat::Png)
                .unwrap_or_else(|e| panic!("invalid PNG {path}: {e}"));
        sizes.insert(path, (image.width(), image.height()));
        code.push_str(&format!("({path:?}, include_bytes!({file:?}) as &[u8]),"));
    }
    if let Some(actions) = manifest["actions"].as_object() {
        for (name, action) in actions {
            let frames = action["frames"].as_array().unwrap();
            let size = sizes[frames[0].as_str().unwrap()];
            assert!(
                frames
                    .iter()
                    .all(|frame| sizes[frame.as_str().unwrap()] == size),
                "inconsistent frame dimensions for {name}"
            );
        }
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
