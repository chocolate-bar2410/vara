use std::fs::File;
use std::io::ErrorKind;
use std::io::Write;
use std::path::PathBuf;

// CONSOLE VARA TEMPLATE
use crate::config;

pub fn deploy(folder: &PathBuf) -> Result<(),Box<dyn std::error::Error>> {

    let src_path = folder.join("src");

    std::fs::create_dir_all(&src_path)?;

    match File::create_new(src_path.join("main").with_extension("luau")) {
        Ok(mut file) => {
            file.write_all(b"print(\"hello world\")")?
        },

        Err(e) if e.kind() == ErrorKind::AlreadyExists => {},
        Err(err) => return Err(err.into())
    }

    let mut config_file = config::VaraConfig::default();
    config_file.project.bin = Some(PathBuf::from(".").join("src").join("main").with_extension("luau"));

    config::write_configuration(config_file,folder)?;

    Ok(())
}