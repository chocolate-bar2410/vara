use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug,Deserialize,Serialize)]
pub struct VaraConfig {
    #[serde(default)]
    pub permissions : ConfigPermissions,
    #[serde(default)]
    pub project : ConfigMain
}

#[derive(Default,Debug,Deserialize,Serialize)]
pub struct ConfigPermissions {
    #[serde(default)]
    pub ffi: bool,
    #[serde(default)]
    pub net: bool,
}

#[derive(Default,Debug,Deserialize,Serialize)]
pub struct ConfigMain{
    pub bin: Option<PathBuf>,
    pub test: Option<PathBuf>,
}

impl Default for VaraConfig {
    fn default() -> Self {
        Self { 
            permissions: ConfigPermissions::default(), 
            project: ConfigMain {
                bin: None,
                test: None,
            }
        }
    }
}

pub fn get_configuration() -> Result<VaraConfig,Box<dyn std::error::Error>> {
    let config_file = fs::read_to_string("vara.toml");

    let Ok(config_source) = config_file else {
        return Ok(VaraConfig::default());
    };

    let config: VaraConfig = toml::from_str(&config_source)?;

    Ok(config)
}

pub fn write_configuration(config_file: VaraConfig,folder: &PathBuf) -> Result<(),Box<dyn std::error::Error>> {
    let config_source = toml::to_string_pretty(&config_file)?;
    std::fs::write(folder.join("vara").with_extension("toml"), config_source)?;

    Ok(())
}