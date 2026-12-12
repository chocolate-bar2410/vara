use crate::app_obj::Application;

#[derive(mlua::UserData)]
pub struct ApplicationBuilder{
    #[lua(skip)]
    name: String

}

#[mlua::userdata_impl]
impl ApplicationBuilder {

    #[lua(skip)]
    pub fn new() -> Self {
        Self { name: String::from("Vara App") }
    }

    #[lua(name = "SetName")]
    fn set_name(this: mlua::AnyUserData,name: String) -> mlua::Result<mlua::AnyUserData>{
        {
            let mut builder = this.borrow_mut::<ApplicationBuilder>()?;
            builder.name = name
        }

        Ok(this)
    }

    #[lua(name = "Build")]
    fn build(self: ApplicationBuilder) -> mlua::Result<Application> {
        Ok(Application::new(&self.name))
    }


}