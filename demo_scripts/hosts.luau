const host = require("@vara/host")

local app = host.ApplicationBuilder()
    :SetName("Test Application")
    :SetVersion("v0.1.0")
    :EnableConsoleLog()
    :Build()

local logger = app:Logger()

logger:Info("message A")
logger:Debug("message B")
logger:Warning("message C")
logger:Error("message D")
logger:Critical("message E")