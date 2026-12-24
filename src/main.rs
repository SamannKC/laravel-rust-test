use std::process::ExitCode;

use rust_app::app;

fn main() -> ExitCode{
    app::configure().run()
}
