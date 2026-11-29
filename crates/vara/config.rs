use std::fs;

use serde::Deserialize;

#[derive(Debug,Deserialize)]
pub struct VaraConfig {
    #[serde(default)]
    pub permissions : ConfigPermissions
}

#[derive(Default,Debug,Deserialize)]
pub struct ConfigPermissions {
    #[serde(default)]
    pub ffi: bool,
    #[serde(default)]
    pub net: bool,
}

fn get_default_config() -> VaraConfig {
    VaraConfig { permissions: ConfigPermissions { ffi: false, net: false } }
}


pub fn get_configuration() -> Result<VaraConfig,Box<dyn std::error::Error>> {
    let config_file = fs::read_to_string("vara.toml");

    let Ok(config_source) = config_file else {
        return Ok(get_default_config());
    };

    println!("found config file");
    let config: VaraConfig = toml::from_str(&config_source)?;

    Ok(config)
}