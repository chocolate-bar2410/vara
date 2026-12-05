use std::{fs, path::{Path, PathBuf}};

use directories::UserDirs;
use crate::config;

const SERDE_TYPEDEF: &str = include_str!("../../typedef/api/serde.luau");
const FS_TYPEDEF: &str = include_str!("../../typedef/api/fs.luau");
const IO_TYPEDEF: &str = include_str!("../../typedef/api/io.luau");
const SYSTEM_TYPEDEF: &str = include_str!("../../typedef/api/system.luau");
const CHRONO_TYPEDEF: &str = include_str!("../../typedef/api/chrono.luau");
const MEDIA_TYPEDEF: &str = include_str!("../../typedef/api/media.luau");
const NET_TYPEDEF: &str = include_str!("../../typedef/api/net.luau");
const TASK_TYPEDEF: &str = include_str!("../../typedef/api/task.luau");
const PATH_TYPEDEF: &str = include_str!("../../typedef/api/path.luau");
const COLOUR_TYPEDEF: &str = include_str!("../../typedef/api/colour.luau");
const TERMINAL_TYPEDEF: &str = include_str!("../../typedef/api/terminal.luau");

const UNIT_TYPEDEF: &str = include_str!("../../typedef/api/test/unit.luau");

const MAIN_DEF: &str = include_str!("../../typedef/definitions/types.d.luau");
const NET_DEF: &str = include_str!("../../typedef/definitions/net.d.luau");
const FS_DEF: &str = include_str!("../../typedef/definitions/fs.d.luau");

pub async fn setup(folder: &PathBuf) -> Result<(), Box<dyn std::error::Error>>{

    generate_typedef().await.map_err(|_| "failed to generate type definitions")?;

    let mut luaurc_contents = get_luaurc_contents(folder).map_err(|_| "failed to read .luaurc")?;
    write_luaurc(&mut luaurc_contents,folder).map_err(|_| "failed to write to .luaurc")?;

    let mut vscode_contents = get_vscode_contents(folder).map_err(|_| "failed to read .vscode/settings.json")?;
    write_vscode(&mut vscode_contents,folder).map_err(|_| "failed to write to .vscode/settings.json")?;
    write_config(folder)?;

    println!("Type definitions for vara v{} have been created
You may have to restart your editor if the changes haven't taken affect.",env!("CARGO_PKG_VERSION"));

    Ok(())
}

fn get_luaurc_contents(folder: &PathBuf) -> Result<serde_json::Value, Box<dyn std::error::Error>>{
    let luaurc_path = folder.join(".luaurc");

    if luaurc_path.exists() {
        let contents = fs::read(luaurc_path)?;

        match serde_json::from_slice(&contents) {
            Ok(content) => Ok(content),
            Err(err) => Err(Box::new(err)),
        }
    } else {
        Ok(serde_json::Value::Object(serde_json::Map::new()))
    }
}

fn write_luaurc(contents : &mut serde_json::Value,folder: &PathBuf) -> Result<(), Box<dyn std::error::Error>>{
    let version_string = env!("CARGO_PKG_VERSION");
    let typedef_directory = serde_json::Value::String(format!("~/.vara/.typedefs/{}/api",version_string));

    let field = String::from("aliases");
    let alias = String::from("vara");

    if let Some(serde_json::Value::Object(aliases)) = contents.get_mut(&field) {
        if aliases.contains_key(&alias) {
            if aliases.get(&alias).unwrap() != &typedef_directory {
                aliases.insert(alias, typedef_directory);
            }
        } else {
            aliases.insert(alias, typedef_directory);
        }
    } else {
        let mut map = serde_json::Map::new();
        map.insert(alias, typedef_directory);
        contents[field] = serde_json::Value::Object(map);
    }

    let encoded = serde_json::to_vec_pretty(&contents)?;

    fs::write(folder.join(".luaurc"), encoded)?;

    Ok(())
}

// will probably add more integrations for neovim and zed
fn get_vscode_contents(folder: &PathBuf) -> Result<serde_json::Value, Box<dyn std::error::Error>>{
    let settings_path = folder.join(".vscode").join("settings").with_extension("json");

    if settings_path.exists() {
        let contents = fs::read_to_string(settings_path)?;

        match jsonc_parser::parse_to_serde_value(&contents,&jsonc_parser::ParseOptions::default()) {
            Ok(content) => Ok(content),
            Err(err) => Err(Box::new(err)),
        }
    } else {
        return Ok(serde_json::Value::Object(serde_json::Map::new()));
    }
}

fn write_vscode(contents : &mut serde_json::Value,folder: &PathBuf) -> Result<(), Box<dyn std::error::Error>>{
    let version_string = env!("CARGO_PKG_VERSION");

    let definition = String::from("luau-lsp.types.definitionFiles");

    let paths : [(String,String);3] = [
        (String::from("vara"),format!("~/.vara/.typedefs/{}/definitions/types.d.luau",version_string)),
        (String::from("vara/net"),format!("~/.vara/.typedefs/{}/definitions/net.d.luau",version_string)),
        (String::from("vara/fs"),format!("~/.vara/.typedefs/{}/definitions/fs.d.luau",version_string)),
    ];

    if let Some(serde_json::Value::Object(definition)) = contents.get_mut(&definition) {

        for pair in paths {
            let (key,value) = pair;

            let value_string = serde_json::Value::String(value);

            if definition.contains_key(&key) {
                if definition.get(&key).unwrap() != &value_string {
                    definition.insert(key, value_string);
                }
            } else {
                definition.insert(key, value_string);
            }
        }
    } else {
        let mut map = serde_json::Map::new();

        for(key,value) in paths{
            map.insert(key.to_string(), serde_json::Value::String(value.to_string()));
        }

        contents[definition] = serde_json::Value::Object(map);
    }

    let encoded = serde_json::to_vec_pretty(&contents)?;

    if !fs::exists(folder.join(".vscode"))? {
        fs::create_dir(folder.join(".vscode"))?;
    }

    fs::write(folder.join(".vscode").join("settings").with_extension("json"), encoded)?;

    Ok(())
}

fn write_config(folder: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    if std::fs::exists(folder.join("vara").with_extension("toml"))? {
        return Ok(());
    }

    let config_file = config::VaraConfig::default();
    config::write_configuration(config_file,folder)?;

    Ok(())
}

async fn generate_typedef() -> Result<(), Box<dyn std::error::Error>> {
    let version_string = env!("CARGO_PKG_VERSION");
    
    let typedef_directory = UserDirs::new()
        .ok_or("failed to load typedefs")?
        .home_dir()
        .join(".vara")
        .join(".typedefs")
        .join(version_string)
        .join("definitions");

    let api_directory = UserDirs::new()
        .ok_or("failed to load typedefs")?
        .home_dir()
        .join(".vara")
        .join(".typedefs")
        .join(version_string)
        .join("api");

    let test_api_directory = UserDirs::new()
        .ok_or("failed to load typedefs")?
        .home_dir()
        .join(".vara")
        .join(".typedefs")
        .join(version_string)
        .join("api")
        .join("test");

    async_fs::create_dir_all(&api_directory).await?;
    async_fs::create_dir_all(&test_api_directory).await?;
    async_fs::create_dir_all(&typedef_directory).await?;

    async_fs::write(api_directory.join("serde").with_extension("luau"), SERDE_TYPEDEF).await?;
    async_fs::write(api_directory.join("fs").with_extension("luau"), FS_TYPEDEF).await?;
    async_fs::write(api_directory.join("io").with_extension("luau"),IO_TYPEDEF).await?;
    async_fs::write(api_directory.join("system").with_extension("luau"),SYSTEM_TYPEDEF).await?;
    async_fs::write(api_directory.join("chrono").with_extension("luau"),CHRONO_TYPEDEF).await?;
    async_fs::write(api_directory.join("media").with_extension("luau"),MEDIA_TYPEDEF).await?;
    async_fs::write(api_directory.join("net").with_extension("luau"),NET_TYPEDEF).await?;
    async_fs::write(api_directory.join("task").with_extension("luau"),TASK_TYPEDEF).await?;
    async_fs::write(api_directory.join("path").with_extension("luau"),PATH_TYPEDEF).await?;
    async_fs::write(api_directory.join("colour").with_extension("luau"),COLOUR_TYPEDEF).await?;
    async_fs::write(api_directory.join("terminal").with_extension("luau"),TERMINAL_TYPEDEF).await?;

    async_fs::write(test_api_directory.join("unit").with_extension("luau"),UNIT_TYPEDEF).await?;

    async_fs::write(typedef_directory.join("types").with_extension("d.luau"),MAIN_DEF).await?;
    async_fs::write(typedef_directory.join("net").with_extension("d.luau"),NET_DEF).await?;
    async_fs::write(typedef_directory.join("fs").with_extension("d.luau"),FS_DEF).await?;
    Ok(())
}