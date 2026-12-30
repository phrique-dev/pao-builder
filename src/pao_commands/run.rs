use super::new::ProjectConfig;
use super::build::BuildArgs;
use clap::Args;
use std::io::{Error, ErrorKind};
use std::path::Path;

// command run args
#[derive(Debug, Args)]
pub struct RunArgs {
    #[command(flatten)]
    build: BuildArgs,
}

fn load_project_cfg() -> Result<ProjectConfig, Error> {
    use std::fs::read_to_string;
    use serde_json::from_str;

    let cfg_file = Path::new("pao-config.json");
    if !cfg_file.exists() {
        return Err(Error::new(ErrorKind::NotFound, "Project config file was not found"))
    }

    let content = read_to_string(&cfg_file)?;
    let project_cfg: ProjectConfig = from_str(&content)?;

    Ok(project_cfg)
}

pub fn run(args: &RunArgs) -> Result<(), Error> {
    use crate::pao_log::log_error;
    use std::process::Command;
    use std::env::consts::EXE_SUFFIX;
    
    let project_cfg = load_project_cfg()?;
    let target_path = Path::new("build")
        .join(if args.build.release { "release" } else { "debug" })
        .join(&format!("{}{}", project_cfg.package, EXE_SUFFIX));

    if !target_path.exists() {
        log_error(format!("The directory {} was not found. Make sure that the directory exists.", target_path.display()).as_str());
        return Err(Error::new(ErrorKind::NotFound, "Directory was not found."));
    }
    
    let status = Command::new(&target_path)
        .status()?;

    if !args.build.quiet {
        println!("[Process Finished]: {} returned {}", target_path.file_name().unwrap().display(), status.code().unwrap());
    }

    Ok(())
}
