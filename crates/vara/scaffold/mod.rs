use std::{fs::File, io::{ErrorKind, Write}, path::PathBuf};

use tabled::builder::Builder as TabledBuilder;

mod console_template;
mod lib_template;
mod cli_template;
mod desktop_template;

pub fn deploy(template: &str,folder: &PathBuf) -> Result<bool,Box<dyn std::error::Error>> {
    let mut success = false;

    if folder.join("vara").with_extension("toml").exists() {
        return Err("A Vara project is already initialised for this directory.".into())
    }

    match template {
        "console" => {
            console_template::deploy(folder)?;
            success = true;
        },
        "library" => {
            lib_template::deploy(folder)?;
            success = true;
        },
        "cli" => {
            cli_template::deploy(folder)?;
            success = true;
        },
        "desktop" => {
            desktop_template::deploy(folder)?;
            success = true;
        },
        _ => {
            {
                println!("{} is not a valid template.", template);
                list_templates();
            }
        }
    }

    if success {
        println!("Successfully deployed template {}", template);
    }

    Ok(success)
} 

pub fn list_templates() {
    let mut builder = TabledBuilder::new();

    builder.push_record(["template","description"]);
    builder.push_record(["console","A basic console application."]);
    builder.push_record(["library","Template for developing libraries."]);
    builder.push_record(["cli","Template for developing CLI applications."]);
    builder.push_record(["desktop","Template for developing desktop apps with a MVC architecture."]);

    let mut table = builder.build();
    table.with(tabled::settings::Style::modern());
    println!("Available templates:");
    print!("{}",table)
}

pub(crate) fn write_file(file_path: &PathBuf,source: &str) -> Result<(),Box<dyn std::error::Error>> {
    match File::create_new(file_path) {
        Ok(mut file) => {
            file.write_all(source.as_bytes())?;

            Ok(())
        },

        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(err) => return Err(err.into())
    }

}
