--[=[
    @class ffi

    Built in library for interracting with foriegn code.
]=]
local module = {}

module.Suffix = nil :: ("dll" | "so" | "dylib")

--[=[
    @within ffi
    @method DlOpen

    Opens a foreign library.
]=]
module.DlOpen = function(path: string): ForeignLibrary
    return nil :: unknown
end

return module
