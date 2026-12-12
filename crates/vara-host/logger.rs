
enum Severity {
    DEBUG,
    INFO,
    WARNING,
    ERROR,
    CRITICAL
}

impl Severity {
    fn label(&self) -> &'static str {
        match self {
            Self::DEBUG => "DEBUG",
            Self::INFO => "INFO",
            Self::WARNING => "WARNING",
            Self::ERROR => "ERROR",
            Self::CRITICAL => "CRITICAL",
        }
    }
}


#[derive(mlua::UserData)]
pub struct Logger{
    #[lua(skip)]
    pub log_to_console: bool,
}

#[mlua::userdata_impl]
impl Logger {
    #[lua(skip)]    
    fn log(self: &Logger,context: &mlua::Lua, severity: Severity,message: &str) -> mlua::Result<()> {
        let ansi_colour = match severity {
            Severity::DEBUG => "\x1b[1;97m",
            Severity::INFO => "\x1b[1;94m",
            Severity::WARNING => "\x1b[1;93m",
            Severity::ERROR => "\x1b[1;91m",
            Severity::CRITICAL => "\x1b[1;91;40m",
        };

        if self.log_to_console {
            let datetime = vara_chrono::now(context, ())?;
            println!("\x1b[2m[{}] {ansi_colour}\x1b[22m{:8}\x1b[0m {message}",datetime.to_iso8601(),severity.label())
        }

        Ok(())
    } 
    #[lua(name="Debug")]
    fn log_debug(&self,context: &mlua::Lua,message: &str) -> mlua::Result<()> {
        self.log(context,Severity::DEBUG, message)?;
        Ok(())
    }
    #[lua(name="Info")]
    fn log_info(&self,context: &mlua::Lua,message: &str) -> mlua::Result<()> {
        self.log(context,Severity::INFO, message)?;
        Ok(())
    }
    #[lua(name="Warning")]
    fn log_warning(&self,context: &mlua::Lua,message: &str) -> mlua::Result<()> {
        self.log(context,Severity::WARNING, message)?;
        Ok(())
    }
    #[lua(name="Error")]
    fn log_error(&self,context: &mlua::Lua,message: &str) -> mlua::Result<()> {
        self.log(context,Severity::ERROR, message)?;
        Ok(())
    }
    #[lua(name="Critical")]
    fn log_critical(&self,context: &mlua::Lua,message: &str) -> mlua::Result<()> {
        self.log(context,Severity::CRITICAL, message)?;
        Ok(())
    }
}

impl Default for Logger {
    fn default() -> Self {
        Self { log_to_console: false }
    }
}
