use std::path::PathBuf;

use crate::config;

// DESKTOP APP VARA TEMPLATE

pub fn deploy(folder: &PathBuf) -> Result<(),Box<dyn std::error::Error>> {

    let src_path = folder.join("src");

    std::fs::create_dir_all(&src_path)?;

    super::write_file(&PathBuf::from(".").join("src").join("main").with_extension("luau"), MAIN_SRC)?;
    super::write_file(&PathBuf::from(".").join("src").join("model").with_extension("luau"), MODEL_SRC)?;
    super::write_file(&PathBuf::from(".").join("src").join("view").with_extension("luau"), VIEW_SRC)?;
    super::write_file(&PathBuf::from(".").join("src").join("controller").with_extension("luau"), CONTROLLER_SRC)?;
    super::write_file(&PathBuf::from(".").join("src").join("draw_util").with_extension("luau"), DRAW_UTIL_SRC)?;
    super::write_file(&PathBuf::from(".").join("pages").with_extension("json"), PAGES_SRC)?;

    let mut config_file = config::VaraConfig::default();
    config_file.project.bin = Some(PathBuf::from(".").join("src").join("main").with_extension("luau"));

    config::write_configuration(config_file,folder)?;

    Ok(())
}

const MAIN_SRC: &'static str = r#"--!strict
local controller = require("./controller")
local model = require("./model")
local view = require("./view")

view.appName = "My Application"
view.version = "v1.0.0"

model.init()
view.init()

local function run()     
    while true do
        view.render()

        local event = controller.input()
        if event == nil then continue end

        if event == controller.EVENTS.ESC then
            break
        end

        if event == controller.EVENTS.UP then
            model.navigateUp()
        elseif event == controller.EVENTS.DOWN then
            model.navigateDown()
        end
    end
end

local success, result = pcall(run)
view.exit()

if success == false then
    print(`\x1b[31mApplication crashed due to error: {result}\x1b[0m`)
end"#;
const VIEW_SRC: &'static str = r#"--!strict
local draw_util = require("./draw_util")
local model = require("./model")
local io = require("@vara/io")
local terminal = require("@vara/terminal")
local task = require("@vara/task")

local style = terminal.Style
local colour = terminal.Colour

local ui_width = 100
local ui_height = 20

const module = {}

module.screen_width = 0
module.screen_height = 0
module.selectedPage = 1

module.appName = ""
module.version = ""

local resize_thread: thread

local get_length_ignore_ansi = function(str: string): number
    return #str:gsub("\x1b%[[0-?]*[ -/]*[@-~]","")
end

local percentage_to_width = function(percent: number): number
    return ui_width * percent // 1
end

local percentage_to_height = function(percent: number): number
    return ui_height * percent // 1
end

local function render()
    local start_x = module.screen_width // 2 - ui_width // 2
    local start_y = module.screen_height // 2 - ui_height // 2

    terminal.MoveCursor(start_x + 2,start_y + 2)
    io.Write(module.appName)

    terminal.MoveCursor(start_x + ui_width - #module.version - 2,start_y + 2)
    io.Write(module.version)

    draw_util.list(start_x + 2, start_y + percentage_to_height(0.25) + 1, model.pageTitles,model.pageIndex)
    draw_util.paragraph(start_x + percentage_to_width(0.3) + 2, start_y + percentage_to_height(0.25) + 1, percentage_to_width(0.7) - 3,percentage_to_height(0.65) ,model.pages[model.pageIndex].description)

    draw_util.box(start_x, start_y + 1, percentage_to_width(1),percentage_to_height(0.2))
    draw_util.box(start_x, start_y + percentage_to_height(0.25), percentage_to_width(0.3),percentage_to_height(0.65))
    draw_util.box(start_x + percentage_to_width(0.3), start_y + percentage_to_height(0.25), percentage_to_width(0.7),percentage_to_height(0.65))
    draw_util.box(start_x, start_y + percentage_to_height(0.9), percentage_to_width(1),percentage_to_height(0.2))

    draw_util.icon_list(start_x + 2, start_y + ui_height - 1, {`\u{f0e79} {style.Dim}navigate{style.Reset}`,`esc {style.Dim}exit{style.Reset}`})
end

local function alt_render()
    terminal.Clear()

    local middle_x = module.screen_width // 2
    local middle_y = module.screen_height // 2 - 2

    local message = "Terminal size too small:"
    local message_x = math.max(1,middle_x - get_length_ignore_ansi(message) // 2)

    local height_colour = if module.screen_height < ui_width then colour.Red else colour.Green
    local width_colour = if module.screen_width < ui_height then colour.Red else colour.Green

    local indicator = `width = {width_colour}{module.screen_width}{style.Reset} height = {height_colour}{module.screen_height}{style.Reset}`
    local indicator_x = math.max(1,middle_x - get_length_ignore_ansi(indicator) // 2)

    local requirement_message = `Needed dimensions are:`
    local requirement_message_x = math.max(1,middle_x - get_length_ignore_ansi(requirement_message) // 2)
    
    local requirement = `width = {ui_height} height = {ui_width}`
    local requirement_x = math.max(1,middle_x - get_length_ignore_ansi(requirement) // 2)
    
    terminal.MoveCursor(message_x,middle_y)
    io.Write(message)
    terminal.MoveCursor(indicator_x,middle_y + 1)
    io.Write(indicator)
    terminal.MoveCursor(requirement_message_x,middle_y + 4)
    io.Write(requirement_message)
    terminal.MoveCursor(requirement_x,middle_y + 5)
    io.Write(requirement)

    io.Flush()
end

local function on_resize()
    local new_width, new_height = terminal.GetSize()

    if new_width == module.screen_width and new_height == module.screen_height then return end

    module.screen_width = new_width;
    module.screen_height = new_height;

    module.render()
end

function module.render()
    terminal.Clear()
    io.Flush()

    if module.screen_width < ui_width or module.screen_height < ui_height then
        alt_render()
    else
        render()
    end
end

function module.init()
    terminal.EnterAltScreen()
    terminal.EnterRawMode()
    terminal.HideCursor()

    module.screen_width, module.screen_height = terminal.GetSize()

    resize_thread = coroutine.create(function(...)
        while true do
            on_resize()
            task.Sleep(0.05)
        end
    end)

    coroutine.resume(resize_thread)

end

function module.exit()
    terminal.ShowCursor()
    terminal.ExitRawMode()
    terminal.ExitAltScreen()
    coroutine.close(resize_thread)
end

type item = {
    name: string,
    quantity: number,
    description: string,
    price: number,
}

return module"#;
const MODEL_SRC: &'static str = r#"--!strict
local fs = require("@vara/fs")
local serde = require("@vara/serde")
const module = {}
module.pages = {} :: {page}
module.pageTitles = {}
module.pageIndex = 1

function module.init()
    local page_config = fs.File("./pages.json")

    if not page_config.Exists then
        error("Failed to find file 'pages.json'")
    end

    local loaded = serde.Decode("JSON",buffer.tostring(page_config:Read())) :: {pages: {page}}

    assert(loaded.pages ~= nil,"Failed to load pages from pages.json file")

    module.pages = loaded.pages
    module.pageIndex = 1

    for i = 1,#module.pages do
        table.insert(module.pageTitles,module.pages[i].title)
    end
end

function module.navigateUp()
    module.pageIndex = module.pageIndex - 1

    if module.pageIndex > 0 then return end

    module.pageIndex = #module.pages
end

function module.navigateDown()
    module.pageIndex = module.pageIndex % #module.pages + 1
end


export type page = {
    title: string,
    description: string,
}

return module"#;
const CONTROLLER_SRC: &'static str = r#"--!strict
const io = require("@vara/io")

const module = {}

module.EVENTS = {
    DOWN = "DOWN",
    UP = "UP",
    PLUS = "PLUS",
    MINUS = "MINUS",
    ENTER = "ENTER",
    ESC = "ESC",
}

local input_to_event = {
    ["\x1b[A"] = module.EVENTS.UP,
    ["\x1b[B"] = module.EVENTS.DOWN,
    [string.char(61)] = module.EVENTS.PLUS,
    [string.char(45)] = module.EVENTS.MINUS,
    ["\r"] = module.EVENTS.ENTER
}

function module.input(): string?

    local input = io.ReadAsync(1) 

    if input == "\x1b" then
        local bytes = io.ReadTimeoutAsync(3,0.2)

        if not bytes then return module.EVENTS.ESC end

        input = input .. bytes
    end

    if input_to_event[input] then
        return input_to_event[input]
    else
        return nil
    end
end

return module"#;
const DRAW_UTIL_SRC: &'static str = r#"--!strict
local io = require("@vara/io")
const terminal = require("@vara/terminal")
const module = {}

local ansi_colours = terminal.Colour

function module.horizontal_divide(x: number,y: number,length: number)
    for i = 0,length do
        terminal.MoveCursor(x + i, y)
        io.Write("─")
    end

    io.Flush()
end

function module.vertical_divide(x: number,y: number,length: number)

    for i = 0,length do
        terminal.MoveCursor(x, y + i)
        io.Write("│")
    end

    io.Flush()
end

function module.icon_list(x: number, y: number, icons: {string})
    terminal.MoveCursor(x, y)

    for i = 1,#icons do
        local text = icons[i]
        io.Write(text .. "  ")
    end

    io.Flush()
end

function module.list(x: number,y: number,items: {string},highlight: number?)
    terminal.MoveCursor(x, y)

    for i = 1,#items do
        local text = items[i]
        if highlight ~= nil and i == highlight then
            text = ansi_colours.BackgroundGreen .. text .. "\x1b[0m"
        end

        io.Write(text)
        terminal.MoveCursor(x, y + i)
    end

    io.Flush()
end

function module.box(x: number,y: number,width: number,height: number)    
    for i = 0,width - 1 do
        terminal.MoveCursor(x + i, y)
        io.Write("─")
        terminal.MoveCursor(x + i, y + height - 1)
        io.Write("─")
    end

    for i = 0,height - 1 do
        terminal.MoveCursor(x, y + i)
        io.Write("│")
        terminal.MoveCursor(x + width - 1, y + i)
        io.Write("│")
    end

    terminal.MoveCursor(x, y)
    io.Write("┌")
    terminal.MoveCursor(x + width - 1, y)
    io.Write("┐")
    terminal.MoveCursor(x + width - 1, y + height - 1)
    io.Write("┘")
    terminal.MoveCursor(x, y + height - 1)
    io.Write("└")
    io.Flush()
end

function module.paragraph(x: number, y: number, width: number, height: number,text: string)
   
    terminal.MoveCursor(x, y)

    local row = 0
    local col = 0

    for i = 1,#text do
        local char = text:sub(i,i)
        
        if char == "\n" then
            row += 1
            col = 0
        else
            if col >= width then
                row += 1
                col = 0
            end

            if row >= height then 
                break 
            end

            terminal.MoveCursor(x + col, y + row)
            io.Write(char)

            col += 1
        end
    end
end

return module"#;
const PAGES_SRC: &'static str = r#"{
    "pages": [
        {
            "title": "Home",
            "description": "This a homepage."
        },
        {
            "title": "Setting",
            "description": "Configuration."
        },
        {
            "title": "About",
            "description": "Information about this app.\n\nLorem ipsum dolor sit amet, consectetur adipiscing elit. Phasellus quis lectus id lorem pulvinar gravida non id magna. Etiam ornare."
        }
    ]
}"#;