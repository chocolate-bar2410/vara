local ffi = require("@vara/ffi")

local lib = ffi.DlOpen(`demo_scripts/ffi/test.{ffi.Suffix}`)
    :Define("add",{"int","int"},"int")
    :Define("get_message",{},"string")

print(lib.get_message())