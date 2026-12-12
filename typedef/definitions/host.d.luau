--[=[
    @class ApplicationBuilder

    A class for building application objects.
]=]
declare extern type ApplicationBuilder with
    
    --[=[
        @within ApplicationBuilder
        @param name The name of the application.
        @return Itself.

        Sets the name for the application.
    ]=]
    function SetName(self,name: string): ApplicationBuilder
end

--[=[
    @class Application

    A class for managing applications.
]=]
declare extern type Application with

end