use crate::{pao_commands::new::ProjectConfig, pao_log::log_error};
use std::{
    collections::HashMap, io::{Error, ErrorKind}, path::{Path, PathBuf}, process::Command
};

#[cfg(target_os = "windows")]
#[cfg(target_arch = "x86_64")]
const CL_COMPILER_HALF_PATH: &str = "C:\\Program Files\\Microsoft Visual Studio\\18\\Community\\VC\\Tools\\MSVC";

#[cfg(target_os = "windows")]
const BUILD_FOLDER: &str = "build\\";

#[cfg(target_os = "linux")]
#[cfg(target_os = "macos")]
const BUILD_FOLDER: &str = "build/";

#[derive(Eq, Hash, PartialEq)]
enum CompilerType {
    #[cfg(target_os = "windows")]
    MSVC,

    GNU,

    CLANG,
}

impl CompilerType {
    pub fn to_string(&self) -> String {
        match &self {
            CompilerType::CLANG => String::from("Clang"),
            CompilerType::GNU => String::from("GNU"),

            #[cfg(target_os = "windows")]
            CompilerType::MSVC => String::from("MSVC"),
        }
    }
}

trait Toolchain {
    fn compile(cfg: &ProjectConfig, release: bool, quiet: bool) -> Result<Vec<PathBuf>, Error>;
    fn link(name: &String, objs: Vec<PathBuf>, release: bool, quiet: bool) -> Result<(), Error>;
}

#[cfg(target_os = "windows")]
struct MSVC;

#[cfg(target_os = "windows")]
impl Toolchain for MSVC {
    fn compile(cfg: &ProjectConfig, release: bool, quiet: bool) -> Result<Vec<PathBuf>, Error> {
        use std::fs::read_dir;
        use std::fs::create_dir_all;

        let mut objs: Vec<PathBuf> = Vec::new();
        let dir = &format!("{}{}", BUILD_FOLDER, if release {"release"} else {"debug"});
        let outpath = Path::new(&dir);

        if !outpath.exists() {
            create_dir_all(outpath)?;
        }

        let target_suffix = if cfg.default_language == "C++" {".cpp"} else {".c"};

        for entry in read_dir("src/")? {
            let entry = entry?;
            let path = entry.path();
            let has_target_ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| format!(".{}", e) == target_suffix)
                .unwrap_or(false);
            if entry.file_type()?.is_file() && has_target_ext {
                let mut cl = get_msvc_tool("cl.exe")?;
                cl.arg("/c");
                cl.arg(&path);
                if target_suffix == ".cpp" {
                    cl.args(["/EHsc", format!("/std:c++{}", cfg.std_cpp).as_str()]);
                }

                if !release {
                    cl.arg("/Zi");
                } else {
                    cl.arg("/O2");
                }

                cl.arg(format!("/Fo:{}\\", outpath.display()).as_str());
                
                let output = cl.output()?;
                if !output.status.success() {
                    log_error(format!(
                        "cl.exe does not returned success: {}{}",
                        String::from_utf8_lossy(&output.stdout),
                        String::from_utf8_lossy(&output.stderr)
                    ).as_str());
                    return Err(Error::new(ErrorKind::Other, ""))
                }
                if !quiet {
                    print!("{}", String::from_utf8_lossy(&output.stdout));
                    eprint!("{}", String::from_utf8_lossy(&output.stderr));
                }

                objs.push(outpath.join(path.with_extension("obj").file_name().unwrap()));
            }
        }
        
        Ok(objs)
    }

    fn link(name: &String, objs: Vec<PathBuf>, release: bool, quiet: bool) -> Result<(), Error> {
        use std::env::consts::EXE_SUFFIX;
        let mut cl = get_msvc_tool("cl.exe")?;
        let outdir = Path::new(BUILD_FOLDER).join(if release {"release"} else {"debug"});
        let out = outdir.join(&format!("{}{}", name, EXE_SUFFIX));

        if !release {
            cl.arg("/DEBUG");
        }

        cl.args(&objs);
        cl.arg(format!("/Fe:{}", out.display()));

        let output = match cl.output() {
            Ok(o) => o,
            Err(e) => { 
                log_error("Cannot start the linking process! Try search if cl.exe is instaled");
                return Err(e)
            }
        };

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            log_error(format!("cl.exe not returned success: {}{}", stdout, stderr).as_str());
            return Err(Error::new(ErrorKind::Other, "Linking failed"));
        }

        if !quiet {
            println!("Linking complete.");
        }
        Ok(())
    }
}


#[cfg(target_os = "windows")]
fn get_cl_versions() -> Result<Vec<PathBuf>, Error> {
    let cl_compiler = Path::new(CL_COMPILER_HALF_PATH);
    let mut versions: Vec<PathBuf> = Vec::new();
    for version in cl_compiler.read_dir()? {
        let version = version?;
        let path = version.path();

        if path.is_dir() {
            versions.push(path);
        }
    }
    Ok(versions)
}

#[cfg(target_os = "windows")]
fn get_cl_compiler() -> Result<PathBuf, Error> {
    let version = get_cl_versions()?[0].clone();
    let str_ver = format!("{}\\bin\\Hostx64\\x64\\cl.exe", String::from(version.to_str().unwrap()));
    let cl = Path::new(&str_ver);
    
    Ok(cl.to_path_buf())
}

#[cfg(target_os = "windows")]
fn get_msvc_tool(tool: &str) -> Result<Command, Error> {
    use anyhow::Context;
    use cc::windows_registry::find;
    let msvc = find("x86_64-pc-windows-msvc", tool)
    .with_context(|| format!("{tool} was not founded..."));

    let cl = match msvc {
        Ok(cmd) => cmd,
        Err(e) => return Err(Error::new(ErrorKind::NotFound, e)),
    };
    
    Ok(cl)
}

#[cfg(target_os = "windows")]
fn get_compiler_common_dirs() -> HashMap<CompilerType, &'static str> {
    let mut compilers: HashMap<CompilerType, &'static str> = HashMap::new();
    compilers.insert(CompilerType::GNU, r"C:\msys2\mingw64\bin");
    compilers.insert(CompilerType::GNU, r"C:\w64devkit\bin");
    compilers.insert(CompilerType::CLANG, r"C:\msys2\clang64\bin");

    
    compilers
}

pub fn get_compilers() -> Result<(), Error> {
    println!("Compilers found: ");
    if cfg!(target_os = "windows") {
        let cl = get_cl_compiler()?; 
        if cl.exists() {
            println!("({}), \"{}\"", CompilerType::to_string(&CompilerType::MSVC), cl.display());
        }

        for compiler in get_compiler_common_dirs() {
            let compiler_type = compiler.0;
            let compiler_path = compiler.1;
            let path = Path::new(compiler_path);
            if path.exists() {
                println!("({}), \"{}\"", compiler_type.to_string(), path.display());
            }
        }
    }

    Ok(())
}

pub fn compile(release: bool, quiet: bool) -> Result<(), Error> {
    use std::fs::read_to_string;

    let project_cfg = Path::new("pao-config.json");
    let content = read_to_string(project_cfg)?;
    
    let project_obj: ProjectConfig = serde_json::from_str(&content)?;

    if cfg!(target_os = "windows") && project_obj.prefer_compiler == CompilerType::MSVC.to_string() {
        let objs = MSVC::compile(&project_obj, release, quiet)?;
        MSVC::link(&project_obj.package, objs, release, quiet)?;
        
        if !quiet {
            println!("Building complete.");
        }
    }

    Ok(())
}
