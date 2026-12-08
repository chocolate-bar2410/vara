use std::path::PathBuf;

// CLI VARA TEMPLATE
use crate::config;

pub fn deploy(folder: &PathBuf) -> Result<(),Box<dyn std::error::Error>> {

    let src_path = folder.join("src");

    std::fs::create_dir_all(&src_path)?;

    super::write_file(&src_path.join("main").with_extension("luau"),r#"--!strict
local system = require("@vara/system")
const cli = require("./cli")
const commands = require("./commands")

const args = system.Args

cli.name = "my_cli"
cli.version = "v0.1.0"

cli.define_command("echo","Prints out the message you give it.",commands.echo)
cli.define_command("now","Gets the current date.",commands.now)

cli.define_option("--version", "Displays the version.", "-v", commands.version)
cli.define_option("--help", "Displays this usage message.", "-h", commands.help)

if #args == 0 then
	cli.print_help()
	return
end

cli.parse_args(args)
"#)?;

    super::write_file(&src_path.join("cli").with_extension("luau"),r#"--!strict
local terminal = require("@vara/terminal")
local system = require("@vara/system")

const ANSI_COLOUR = terminal.Colour
const ANSI_STYLE = terminal.Style

local module = {}

type command = {
	description: string,
	callback: (arguments: { string }) -> (),
	[number]: string,
}

type option = {
	description: string,
	alias: string?,
	callback: (arguments: { string }) -> (),
}

local commands: { [string]: command } = {}
local options: { [string]: option } = {}

local error_string = `{ANSI_COLOUR.BrightRed}error:{ANSI_STYLE.Reset} %s '{ANSI_COLOUR.BrightYellow}%s{ANSI_STYLE.Reset}'`
local internal_error_string = `{ANSI_COLOUR.BrightRed}internal error:{ANSI_STYLE.Reset} %s '{ANSI_COLOUR.BrightYellow}%s{ANSI_STYLE.Reset}'`

module.version = ""
module.name = ""

local function from_alias(alias: string): string?
	for i, v in options do
		if v.alias == nil then continue end
		if v.alias == alias then return i end
	end

	return nil
end

local function isvalidoption(argument: string)
	if options[argument] then return true end

	return from_alias(argument) ~= nil
end

local function dispatch_command(command: string, arguments: { string })
	if commands[command].callback == nil then
		print(internal_error_string:format("could not find callback for command", command))
		return
	end

	commands[command].callback(arguments)
end

local function dispatch_option(command: string, arguments: { string })
	local option_string = if options[command] then command else from_alias(command)

	if option_string == nil or options[option_string] == nil then
		print(internal_error_string:format("could not find callback for command", command))
		return
	end

	options[option_string].callback(arguments)
end

module.parse_args = function(arguments: { string })
	local command: string = arguments[1]

	if commands[command] == nil and isvalidoption(command) == false then
		print(error_string:format("could not find command", command))
		module.print_help()
		return
	end

	if commands[command] then
		dispatch_command(command, table.move(arguments, 2, #arguments, 1, {}))
	else
		dispatch_option(command, table.move(arguments, 2, #arguments, 1, {}))
	end

end

module.get_args = function(): { string }
	local arguments: { string } = system.Args

	return table.move(arguments, 2, #arguments, 1, {})
end

module.print_help = function()
	local result =
		`{ANSI_STYLE.Bold}Usage: {module.name}{ANSI_STYLE.Reset} <command>\n`

	result ..= `{ANSI_STYLE.Bold}Commands:{ANSI_STYLE.Reset}\n`

	for i in commands do
		result ..= `\t{ANSI_STYLE.Bold}{i}{ANSI_STYLE.Reset}\t{commands[i]["description"]}\n`
	end

	result ..= `{ANSI_STYLE.Bold}Options:{ANSI_STYLE.Reset}\n`

	for i, option in options do
		if option.alias then
			result ..= `\t{ANSI_STYLE.Bold}{option.alias}, {i}{ANSI_STYLE.Reset}\t{option.description}\n`
		else
			result ..= `\t    {ANSI_STYLE.Bold}{i}{ANSI_STYLE.Reset}\t{option.description}\n`
		end
	end

	print(result)
end

module.define_command = function(
	command_name: string,
	description: string,
	callback: (arguments: { string }) -> (),
	...: string
)
	if commands[command_name] then error(`internal error: already defined command {command_name}`) end

	commands[command_name] = {
		["description"] = description,
		["callback"] = callback,
		...,
	}
end

module.define_option = function(
	option_name: string,
	description: string,
	alias: string?,
	callback: (arguments: { string }) -> ()
)
	if options[option_name] then error(`internal error: already defined option {option_name}`) end

	options[option_name] = {
		["description"] = description,
		["alias"] = alias,
		["callback"] = callback,
	}
end

return module
"#)?;

    super::write_file(&src_path.join("commands").with_extension("luau"),r#"--!strict
const chrono = require("@vara/chrono")
const cli = require("./cli")
const module = {}

module.version = function()
    print(`{cli.name} {cli.version}`)
end

module.help = function()
    cli.print_help()
end

module.echo = function(args: {string} )
    print(args[1])
end

module.echo = function(args: {string} )
    print(args[1])
end

module.now = function()
    print(chrono.Now():Humanise())
end

return module
"#)?;

    let mut config_file = config::VaraConfig::default();
    config_file.project.bin = Some(PathBuf::from(".").join("src").join("main").with_extension("luau"));

    config::write_configuration(config_file,folder)?;

    Ok(())
}