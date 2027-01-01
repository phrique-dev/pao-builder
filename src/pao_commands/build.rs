use clap::{Args};
use std::io::Error;
use crate::pao_toolchains::{get_compilers, compile};

// args for build config
#[derive(Debug, Args)]
pub struct BuildArgs {
    /// Set release profile
    #[arg(short, long)]
    pub release: bool,

    /// Don't print pão messages
    #[arg(short, long)]
    pub quiet: bool,

    /// Detects all compilers instaled
    #[arg(short, long)]
    detect_compiler: bool
}

pub fn run(args: &BuildArgs) -> Result<(), Error> {
    if args.detect_compiler {
        get_compilers()?
    } else if args.release && !args.quiet {
        println!("Build on release profile...");
    }

    compile(args.release, args.quiet)?;

    Ok(())
}
 