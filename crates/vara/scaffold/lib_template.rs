use std::path::PathBuf;

use crate::config;

// LIBRARY TEMPLATE

pub fn deploy(folder: &PathBuf) -> Result<(),Box<dyn std::error::Error>> {

    let src_path = folder.join("src");
    let lib_path = folder.join("lib");
    let test_path = folder.join("tests");

    std::fs::create_dir_all(&src_path)?;
    std::fs::create_dir_all(&lib_path)?;
    std::fs::create_dir_all(&test_path)?;

    super::write_file(&src_path.join("main").with_extension("luau"),r#"
const lib = require("../lib")
print(lib.add(1,1))"#)?;

    super::write_file(&lib_path.join("init").with_extension("luau"),r#"
const module = {}

function module.add(a: number, b: number): number
    return a + b
end

return module"#)?;

super::write_file(&test_path.join("test_lib").with_extension("spec.luau"),r#"
const unit = require("@vara/test/unit")
const lib = require("../lib")

const module = {}

module["addition"] = function()
    unit.AssertEquals(2,lib.add(1,1))
end

return module"#)?;

    let mut config_file = config::VaraConfig::default();
    config_file.project.bin = Some(PathBuf::from(".").join("src").join("main").with_extension("luau"));
    config_file.project.test = Some(PathBuf::from(".").join("tests"));

    config::write_configuration(config_file,folder)?;

    Ok(())
}