const host = require("@vara/host")

local app = host.ApplicationBuilder()
    :SetName("Test Application")
    :SetVersion("v0.1.0")
    :Build()

print(app.Name,app.Version)