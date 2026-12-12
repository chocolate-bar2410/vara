
#[derive(mlua::UserData)]
pub struct Application{
    #[lua(get,name = "Name")]
    pub name: String
}

#[mlua::userdata_impl]
impl Application {
    #[lua(skip)]
    pub fn new(name: &str) -> Self{

        Self {
            name: String::from(name)
        }
    }
}