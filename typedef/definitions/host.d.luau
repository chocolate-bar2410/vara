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
    --[=[
        @within Application
        @method Logger
        @return A new logger object.

        Creates a new logger object.
    ]=]
    function Logger(self): Logger
end


--[=[
    @class Logger

    Logs formatted information to the console and/or a file.
]=]
declare extern type Logger with
    --[=[
        @within Logger
        @method Debug
        @param message The message being logged.

        Logs a message with log level = Debug
    ]=]
    function Debug(self,message: string)
    --[=[
        @within Logger
        @method Info
        @param message The message being logged.

        Logs a message with log level = Info
    ]=]        
    function Info(self,message: string)
    --[=[
        @within Logger
        @method Warning
        @param message The message being logged.

        Logs a message with log level = Warning
    ]=]        
    function Warning(self,message: string)
    --[=[
        @within Logger
        @method Error
        @param message The message being logged.

        Logs a message with log level = Error
    ]=]        
    function Error(self,message: string)
    --[=[
        @within Logger
        @method Critical
        @param message The message being logged.

        Logs a message with log level = Critical
    ]=]        
    function Critical(self,message: string)
end