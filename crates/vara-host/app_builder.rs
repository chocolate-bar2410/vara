use crate::app_obj::Application;

#[derive(mlua::UserData)]
pub struct ApplicationBuilder{
    #[lua(skip)]
    app: Application

}

#[mlua::userdata_impl]
impl ApplicationBuilder {

    #[lua(skip)]
    pub fn new() -> Self {
        Self { 
            app: Application::default()
        }
    }

    #[lua(name = "SetName")]
    fn set_name(this: mlua::AnyUserData,name: String) -> mlua::Result<mlua::AnyUserData>{
        {
            let mut builder = this.borrow_mut::<ApplicationBuilder>()?;
            builder.app.name = name
        }

        Ok(this)
    }

    #[lua(name = "SetVersion")]
    fn set_version(this: mlua::AnyUserData,version: String) -> mlua::Result<mlua::AnyUserData>{
        {
            let mut builder = this.borrow_mut::<ApplicationBuilder>()?;
            builder.app.version = version
        }

        Ok(this)
    }

    #[lua(name = "EnableConsoleLog")]
    fn enable_console_log(this: mlua::AnyUserData) -> mlua::Result<mlua::AnyUserData>{
        {
            let mut builder = this.borrow_mut::<ApplicationBuilder>()?;
            builder.app.log_console_enabled = true
        }

        Ok(this)
    }

    #[lua(name = "Build")]
    fn build(self: ApplicationBuilder) -> mlua::Result<Application> {
        Ok(self.app)
    }


}