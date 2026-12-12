const host = require("@vara/host")

local app = host.ApplicationBuilder()
:SetName("Test Application")
:Build()



print(app.Name)