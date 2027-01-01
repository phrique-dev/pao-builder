use crate::pao_log::*;

use std::fs::{File, create_dir};
use std::io::{Error, ErrorKind, Write};
use std::path::Path;
use serde::{Serialize, Deserialize};
use std::env::{current_dir, set_current_dir};
use clap::Args;

const SRC_FOLDER: &str = "src/";
const CONFIG_FILE: &str = "pao-config.json";
const TMP_CONTENT: &str = "#include <iostream>

int main(int argc, char* argv[]) 
{
    std::cout << \"Hello world!\\n\";
}";


#[derive(Serialize, Deserialize, Debug)]
pub struct ProjectConfig {
    pub package: String,
    pub version: String,
    pub lib: bool,
    pub default_language: String,
    pub std_cpp: u32,
    pub std_c: u32,
    pub prefer_compiler: String,
    pub dependencies: Vec<String>
}

impl ProjectConfig {
    pub fn new(args: &NewArgs) -> Self {
        Self {
            package: args.name.clone().unwrap(),
            version: String::from("1.0.0"),
            lib: args.lib,
            default_language: if args.c_project { String::from("C") } else { String::from("C++") },
            std_cpp: get_cpp_version(args).unwrap_or(20),
            std_c: get_c_version(args).unwrap_or(17),
            prefer_compiler: String::from(if cfg!(target_os = "windows") { "MSVC" } else { "GCC" }),
            dependencies: Vec::new()
        }
    }
}

fn get_c_version(a: &NewArgs) -> Result<u32, Error> {
    let default_arg = String::from("stdc=17");
    let mut stdc = a.cpp_standard.as_ref();
    if stdc.is_some() && !stdc.unwrap().contains("stdc=") {
        return Err(Error::new(ErrorKind::InvalidInput, "Invalid argument"))
    }
    
    if stdc.is_none() {
        stdc = Some(&default_arg);
    }
    
    let tkns: Vec<&str> = stdc.as_ref().unwrap().split("=").collect();
    Ok(tkns[1].parse().unwrap())
}

fn get_cpp_version(a: &NewArgs) -> Result<u32, Error> {
    let default_arg = String::from("stdcpp=20");
    let mut stdcxx = a.cpp_standard.as_ref();
    if stdcxx.is_some() && !stdcxx.unwrap().contains("stdcpp=") {
        log_error(format!("Invalid argument: {}", stdcxx.unwrap()).as_mut_str());
        return Err(Error::new(ErrorKind::InvalidInput, "Invalid argument"))
    }
    
    if stdcxx.is_none() {
        stdcxx = Some(&default_arg);
    }

    let tkns: Vec<&str> = stdcxx.as_ref().unwrap().split("=").collect();
    Ok(tkns[1].parse().unwrap())
}

#[derive(Debug, Args)]
pub struct NewArgs {
    /// Set project name
    name: Option<String>,
    
    /// Sets C++ standards version
    cpp_standard: Option<String>,

    /// Sets C standard version
    c_standard: Option<String>,
    
    /// Creates a seperated folder for the project
    #[arg(short, long)]
    create_folder: bool,

    /// Set if package is a library
    #[arg(long)]
    lib: bool,

    /// Set C as the project language
    #[arg(long = "c")]
    c_project: bool
}

fn get_workspace_name() -> Result<String, Error> {
    let workspace_path = current_dir()?;
    Ok(String::from(workspace_path.file_name().unwrap().to_str().unwrap()))
}

fn create_project_config_file(a: &NewArgs) -> Result<(), Error> {
    let cfg_file = Path::new(CONFIG_FILE);
    if !cfg_file.exists() {
        let mut new_file = File::create(cfg_file)?;

        let cfg = ProjectConfig::new(a);
        let serialized = serde_json::to_string_pretty(&cfg)?;
        new_file.write_all(serialized.as_bytes())?;
    }
    Ok(())
}

fn create_src_folder() -> Result<(), Error> {
    let src_folder = Path::new(SRC_FOLDER);
    if !src_folder.exists() {
        create_dir(src_folder)?;

        let mut tmp_file = File::create(format!("{}/main.cpp", SRC_FOLDER))?;
        tmp_file.write_all(TMP_CONTENT.as_bytes())?;
    }
    Ok(())
}

// fn create_build_folder() {
//     let b_folder = Path::new(BUILD_FOLDER);
//     if !b_folder.exists() {
//         create_dir(b_folder).unwrap_or_else(| _ | {
//             println!("Cannot create build folder...");
//         });
//     }
// }

fn create_gitignore() -> Result<(), Error> {
    let gitignore_file = Path::new(".gitignore");
    if !gitignore_file.exists() {
        let mut file = File::create(gitignore_file)?;
        file.write_all("build/".as_bytes())?;
    }

    Ok(())
}

pub fn create_new_project(args: &mut NewArgs) -> Result<(), Error> {
    if args.create_folder && args.name.is_none() {
        log_error("Cannot create project, missing argument: name");
        return Err(Error::new(ErrorKind::InvalidInput, "Invalid File"))
    }

    if args.name.is_none() {
        let workspace_name = match get_workspace_name() {
            Ok(s) => s,
            Err(e) => return Err(e),
        };
        
        args.name = Some(workspace_name);
    }

    let project_name = args.name.as_ref().unwrap();
    let project = Path::new(project_name);
    if args.create_folder {
        let create = create_dir(&project);
        if create.is_err() {
            let err = create.err().unwrap();
            log_error("Cannot create project folder...");
            if err.kind() == ErrorKind::AlreadyExists {
                log_error("Folder already exists.");
            }
            return Err(err);
        }
        
        set_current_dir(&project)?;
    }
    
    create_project_config_file(args)?;
    create_src_folder()?;
    create_gitignore()?;

    println!("Created project \"{}\".", project_name);
    Ok(())
}
