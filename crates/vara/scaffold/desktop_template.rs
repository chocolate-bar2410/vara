use std::path::PathBuf;

use crate::config;

// DESKTOP APP VARA TEMPLATE

pub fn deploy(folder: &PathBuf) -> Result<(),Box<dyn std::error::Error>> {

    let src_path = folder.join("src");

    std::fs::create_dir_all(&src_path)?;

    super::write_file(&PathBuf::from(".").join("src").join("main").with_extension("luau"), "--!strict")?;
    super::write_file(&PathBuf::from(".").join("src").join("model").with_extension("luau"), "--!strict")?;
    super::write_file(&PathBuf::from(".").join("src").join("view").with_extension("luau"), "--!strict")?;
    super::write_file(&PathBuf::from(".").join("src").join("controller").with_extension("luau"), "--!strict")?;

    let mut config_file = config::VaraConfig::default();
    config_file.project.bin = Some(PathBuf::from(".").join("src").join("main").with_extension("luau"));

    config::write_configuration(config_file,folder)?;

    Ok(())
}