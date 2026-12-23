#[path = "src/pet/manifest.rs"]
pub mod manifest;

use manifest::Manifest;
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::PathBuf,
};

fn main() {
    for path in ["assets", "ui", "src/pet/manifest.rs"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets/pet")
        .canonicalize()
        .unwrap();
    let manifest: Manifest = Manifest::parse(&fs::read(root.join("manifest.json")).unwrap())
        .expect("invalid assets/pet/manifest.json");

    let mut paths = BTreeSet::from([&manifest.image]);
    for action in manifest.actions.values() {
        paths.extend(&action.frames);
    }
    let mut code = String::from("&[");
    let mut sizes = HashMap::new();
    for path in paths {
        let file = root.join(path);
        assert!(
            file.is_file() && file.canonicalize().unwrap().starts_with(&root),
            "invalid image {path}"
        );
        let image =
            image::load_from_memory_with_format(&fs::read(&file).unwrap(), image::ImageFormat::Png)
                .unwrap_or_else(|e| panic!("invalid PNG {path}: {e}"));
        sizes.insert(path, (image.width(), image.height()));
        code.push_str(&format!("({path:?}, include_bytes!({file:?}) as &[u8]),"));
    }
    for (name, action) in &manifest.actions {
        let size = sizes[&action.frames[0]];
        assert!(
            action.frames.iter().all(|frame| sizes[frame] == size),
            "inconsistent frame dimensions for {name}"
        );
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
    let config = slint_build::CompilerConfiguration::new()
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/pet.slint", config).unwrap();
}
