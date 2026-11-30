use clap::builder::styling;
use clap::{CommandFactory, Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

use vara_core::runtime::luau as vara_runtime;

use crate::{compile, config};
use crate::setup;
fn get_style() -> styling::Styles {
    let accent = styling::Style::new().fg_color(Some(styling::RgbColor(0xb3, 0x7d, 0xf4).into()));
    let dimmed = styling::Style::new().fg_color(Some(styling::AnsiColor::BrightBlack.into()));

    styling::Styles::styled()
        .header(styling::Style::new())
        .usage(styling::Style::new())
        .literal(accent)
        .placeholder(dimmed)
        .error(accent)
        .valid(accent)
        .invalid(dimmed)
}

#[derive(Parser)]
#[command(
    name="vara",
    version = env!("CARGO_PKG_VERSION"),
    about = "A luau runtime for creating standalone applications.",
    styles = get_style(),
    help_template = "\
{about}

{usage-heading} {usage}

{all-args}
"
)]
struct CLI {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// runs a luau script
    #[command(trailing_var_arg = true)]
    Run(RunArgs),
    /// setups up vara
    Setup,
    /// compiles script into executable
    Compile(CompileArgs),
    /// runs tests
    Test(TestArgs)
}

#[derive(clap::Args)]
struct RunArgs {
    path: Option<PathBuf>,

    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    args: Vec<String>,
}
#[derive(clap::Args)]

struct CompileArgs {
    path: PathBuf,
}

#[derive(clap::Args)]

struct TestArgs {
    path: Option<PathBuf>,
}

pub async fn run() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let cli = CLI::parse();

    match cli.command {
        Some(Commands::Run(args)) => {
            let config = config::get_configuration()?;

            let path = match args.path {
                Some(path) => path,
                None => {
                    let Some(path) = config.project.bin else {
                        return Err("No .luau file was given".into())
                    };

                    path
                }
            };

            if !std::fs::exists(&path)? {
                return Err(format!("path {} is not a valid .luau file.",path.display()).into())
            }

            let trailing_args = args.args;
            let mut runtime = vara_runtime::Runtime::new(trailing_args)?;

            match runtime.setup_standard_library(config.permissions.ffi,config.permissions.net) {
                Ok(_) => {},
                Err(err) => return Err(format!("failed to initialise standard library\n{err}").into()),
            };

            match runtime.run(&path).await {
                Ok(_) => {},
                Err(err) => return Err(format!("file {} failed to run\n{}", path.display(), err).into()),
            }
        },
        Some(Commands::Setup) => {
            match setup::setup().await {
                Ok(()) => {},
                Err(err) => return Err(format!("failed to setup luaurc:\n{}",err).into())
            }
        }

        Some(Commands::Compile(args)) => {
            let path = args.path;
            match compile::compile(&path).await {
                Ok(()) => {},
                Err(err) => return Err(format!("failed to compile:\n{}",err).into())
            }
        }

        Some(Commands::Test(args)) => {
            let config = config::get_configuration()?;

            let path = match args.path {
                Some(path) => path,
                None => {
                    let Some(path) = config.project.test else {
                        return Err("No .spec.luau file was given".into())
                    };

                    path
                }
            };

            if !std::fs::exists(&path)? {
                return Err(format!("Path {} is not a valid file path.",path.display()).into())
            }

            let mut runtime = vara_runtime::Runtime::new(Vec::new())?;

            match runtime.setup_standard_library(config.permissions.ffi,config.permissions.net) {
                Ok(_) => {},
                Err(err) => return Err(format!("failed to initialise standard library\n{err}").into()),
            };

            match runtime.setup_test_library() {
                Ok(()) => {},
                Err(err) => return Err(format!("failed to setup testing libraries:\n{}",err).into()),
            }

            if path.is_dir() {
                match runtime.eval_test_dir(&path).await {
                    Ok(exit_code) => return Ok(exit_code),
                    Err(err) => return Err(format!("failed to run tests {}:\n{}", path.display(), err).into()),
                }
            }

            match runtime.eval_test(&path).await {
                Ok(exit_code) => return Ok(exit_code),
                Err(err) => return Err(format!("failed to run tests {}:\n{}", path.display(), err).into()),
            }
        }

        None => CLI::command().print_help()?,
    };

    Ok(ExitCode::SUCCESS)
}
