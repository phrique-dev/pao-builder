use clap::{Parser, Subcommand};
use std::io::Error;
use crate::pao_commands::{
    new, build, run
};

// agroup all commands
#[derive(Debug, Subcommand)]
enum Commands {
    /// Build the project 
    #[command(visible_alias = "b")]
    Build(build::BuildArgs),

    /// Run the project
    #[command(visible_alias = "r")]
    Run(run::RunArgs),

    /// Create a new project (default: C++)
    New(new::NewArgs)
}

// config the cli app
#[derive(Parser)]
#[command(
    name = "pão",
    version = "0.1.0",
    about = "A fast C/C++ builder",
    arg_required_else_help = true,
    propagate_version = true
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[allow(unused)]
pub fn run() -> Result<(), Error> {
    let pao = Cli::parse();

    match pao.command {
        Commands::Build(a) => build::run(&a),
        Commands::Run(a) => run::run(&a),
        Commands::New(mut a) => new::create_new_project(&mut a)
    }
}
