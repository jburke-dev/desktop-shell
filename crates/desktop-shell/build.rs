use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    glib_build_tools::compile_resources(
        &["src/resources/"],
        "src/resources/resources.gresource.xml",
        "desktop-shell.gresource",
    );
    let src_dir = Path::new("src/styles");
    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("style.css");

    let scss_content =
        fs::read_to_string(src_dir.join("style.scss")).expect("Failed to read style.scss");

    let options = grass::Options::default().load_path(PathBuf::from("src/styles").as_path());

    let css = grass::from_string(scss_content, &options).expect("Failed to compile SCSS");

    fs::write(&dest_path, css).expect("Failed to write compiled CSS");

    println!("cargo:rerun-if-changed=src/styles");
}
