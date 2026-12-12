use crate::logger::Logger;


#[derive(mlua::UserData)]
pub struct Application{
    #[lua(get,name = "Name")]
    pub name: String,
    #[lua(get,name = "Version")]
    pub version: String,
    #[lua(skip)]
    pub log_console_enabled: bool
}

#[mlua::userdata_impl]
impl Application {
    #[lua(name="Logger")]
    fn new_logger(&self) -> mlua::Result<Logger> {
        let mut logger = Logger::default();

        logger.log_to_console = self.log_console_enabled;

        Ok(logger)
    }
}

impl Default for Application {
    fn default() -> Self {
        Self {
            name: String::from("Vara App"),
            version: String::from("v0.1.0"),
            log_console_enabled: false
        }
    }
}