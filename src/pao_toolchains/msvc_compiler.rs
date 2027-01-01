use super::{
    Toolchain,
    BUILD_FOLDER,
    get_msvc_tool
};

use crate::{
    pao_log::log_error,
    pao_commands::new::ProjectConfig
};

use std::{
    path::{Path, PathBuf},
    io::{Error, ErrorKind},
};

#[cfg(target_os = "windows")]
pub struct MSVC;

#[cfg(target_os = "windows")]
impl Toolchain for MSVC {
    fn compile(cfg: &ProjectConfig, srcs: &PathBuf, release: bool, quiet: bool) -> Result<PathBuf, Error> {
        use std::fs::{read_dir, create_dir_all};
        
        let dir = format!("{}{}", BUILD_FOLDER, if release {"release"} else {"debug"});
        let out_path = Path::new(&dir);
        let target_suffix = if cfg.default_language == "C++" {".cpp"} else {".c"};

        if !out_path.exists() {
            create_dir_all(&out_path)?;
        }

        for entry in read_dir(srcs)? {
            let entry = entry?;
            let path = entry.path();
            let has_target_suffix = path.extension()
                .and_then(|e| e.to_str())
                .map(|e| format!(".{}", e) == target_suffix)
                .unwrap_or(false);

            if entry.file_type().unwrap().is_file() && has_target_suffix {
                let mut cl = get_msvc_tool("cl.exe")?;
                cl.arg("/c");
                cl.arg(entry.path());
                
                if target_suffix == ".cpp" {
                    cl.args(["/EHsc", format!("/std:c++{}", cfg.std_cpp).as_str()]);
                } else {
                    cl.arg(format!("/std:c{}", cfg.std_c));
                }

                if !release {
                    cl.arg("/Zi");
                } else {
                    cl.arg("/O2");
                }

                cl.arg(format!("/Fo:{}\\", out_path.display()));

                let output = cl.output()?;

                if !output.status.success() {
                    log_error(
                        format!(
                            "cl.exe does not returned success: {}{}", 
                            String::from_utf8_lossy(&output.stdout),
                            String::from_utf8_lossy(&output.stderr)
                        ).as_str()
                    );
                    return Err(Error::new(ErrorKind::Other, ""))
                }

                if !quiet {
                    print!("{}", String::from_utf8_lossy(&output.stdout));
                    eprint!("{}", String::from_utf8_lossy(&output.stderr));
                }
            }
            
            if entry.file_type().unwrap().is_dir() {
                Self::compile(cfg, &entry.path(), release, quiet)?;
            }
        }

        if !quiet {
            println!("Compiled files.");
        }

        Ok(out_path.to_path_buf())
    }

    fn link(name: &String, objs_path: &PathBuf, release: bool, quiet: bool) -> Result<(), Error> {
        use std::env::consts::EXE_SUFFIX;
        use std::fs::read_dir;
        let mut cl = get_msvc_tool("cl.exe")?;
        let outdir = Path::new(BUILD_FOLDER).join(if release {"release"} else {"debug"});
        let out = outdir.join(&format!("{}{}", name, EXE_SUFFIX));
        let mut objs: Vec<PathBuf> = Vec::new();


        for entry in read_dir(objs_path)? {
            let entry = entry?;
            let has_obj_ext = entry.path()
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| format!(".{}", e) == ".obj")
                .unwrap_or(false); 
            if entry.file_type().unwrap().is_file() && has_obj_ext {
                objs.push(entry.path());
            }
        }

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
