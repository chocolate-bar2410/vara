use std::path::PathBuf;

use tabled::builder::Builder as TabledBuilder;

mod console_template;
mod lib_template;

pub fn deploy(template: &str,folder: &PathBuf) -> Result<bool,Box<dyn std::error::Error>> {
    let mut success = false;

    match template {
        "console" => {
            console_template::deploy(folder)?;
            success = true;
        },
        "library" => {
            lib_template::deploy(folder)?;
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

    let mut table = builder.build();
    table.with(tabled::settings::Style::modern());
    println!("Available templates:");
    print!("{}",table)
}