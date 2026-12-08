---
title: Quickstart
---

## overview
Build a minimal CLI application with vara.
This will assume your using visual studio code with the [luau lsp](https://marketplace.visualstudio.com/items?itemName=JohnnyMorganz.luau-lsp) extension.

---

**step 1**  
Initialise a new project with `vara new`.
```terminal
vara new cli
```

This will create a new CLI project.  

Project structure:

| file              | description                                  |
|-------------------|----------------------------------------------|
| vara.toml         | The configuration file for the project.      |
| .luaurc           | The configuration file for the luau context. |
| src/main.luau     | The entry point of the project.              |
| src/cli.luau      | The cli parser.                              |
| src/commands.luau | Where our commands are located.              |

**step 2**
Add a new command.

First go to `src/commands.luau` and add this just before the return:

```luau linenums="1"
function module.add(args: {string})
    local a = tonumber(args[1]) :: number
    local b = tonumber(args[2]) :: number

    print(`{a} + {b} = {a + b}`)
end
```

Then register than command in `src/main.luau`

```luau linenums="1" hl_lines="14"
local system = require("@vara/system")
const cli = require("./cli")
const commands = require("./commands")

const args = system.Args

cli.name = "my_cli"
cli.version = "v0.1.0"

cli.define_command("echo","Prints out the message you give it.",commands.echo)
cli.define_command("now","Gets the current date.",commands.now)
cli.define_command("add","Adds two numbers together.",commands.add)

cli.define_option("--version", "Displays the version.", "-v", commands.version)
cli.define_option("--help", "Displays this usage message.", "-h", commands.help)

if #args == 0 then
	cli.print_help()
	return
end

cli.parse_args(args)
```

**step 3**  
run the file with `vara run`

=== "terminal"
    ```terminal
    vara run -- add 1 2
    ```
=== "output"
    ```
    1 + 2 = 3
    ```

You can play around with the commands and the cli template, or even add a better cli parser.
As this template and the others provided are designed for developers to prototype and experiment faster when making their apps.