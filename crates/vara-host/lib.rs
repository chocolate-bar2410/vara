use vara_util::table_builder::TableBuilder;

mod app_builder;
mod app_obj;
mod logger;

pub fn get_module(context: &mlua::Lua) -> mlua::Result<mlua::Table> {
    TableBuilder::new(context.clone())?
        .add_function("ApplicationBuilder", |_: &mlua::Lua, () : () | {
            Ok(app_builder::ApplicationBuilder::new())
        })?
        .build_readonly()
}
