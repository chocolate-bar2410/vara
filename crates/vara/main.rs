#![deny(clippy::unwrap_in_result)]
#![deny(clippy::unwrap_used)]

use std::process::ExitCode;

mod cli;
mod setup;
mod compile;
mod config;
mod scaffold;

fn main() -> ExitCode {
    #[cfg(windows)]
    {
        match vara_util::win_compat::init(){
            Ok(_) => {},
            Err(err) => {
                eprintln!("Failed to enable windows compatibility, {err}");
                return ExitCode::FAILURE
            }
        };
    }

    async_io::block_on(async {

        let (is_binary, contents) = match compile::check().await {
            Ok((bin,source)) => (bin,source),
            Err(err) => {
                eprintln!("failed to read executable {err}");
                return ExitCode::FAILURE
            }
        };

        if is_binary {

            return match compile::run_standalone(contents).await{
                Ok(_) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::FAILURE
                },
            }
        }


        match cli::run().await {
            Ok(exit_code) => exit_code,
            Err(err) => {
                eprintln!("{err}");
                ExitCode::FAILURE
            }
        }
    })
    
}
