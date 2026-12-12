--[=[
    @class ApplicationBuilder

    A class for building application objects.
]=]
declare extern type ApplicationBuilder with
    --[=[
        @within ApplicationBuilder
        @method SetName
        @param name The name of the application.
        @return Itself.

        Sets the name for the application.
    ]=]
    function SetName(self,name: string): ApplicationBuilder
    --[=[
        @within ApplicationBuilder
        @method SetVersion
        @param version The version of the application.
        @return Itself.

        Sets the version for the application.
    ]=]
    function SetVersion(self,version: string): ApplicationBuilder
    --[=[
        @within ApplicationBuilder
        @method EnableConsoleLog
        @return Itself.

        Enable loggers to output to the console.
    ]=]
    function EnableConsoleLog(self): ApplicationBuilder
    --[=[
        @within ApplicationBuilder
        @method Build
        @return A new application object.

        Builds a new application object.
    ]=]
    function Build(self): Application
end

--[=[
    @class Application

    A class for managing applications.
]=]
declare extern type Application with
    read Name: string
    read Version: string
end