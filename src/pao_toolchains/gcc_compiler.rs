use super::Toolchain;
use crate::pao_commands::new::ProjectConfig;
use std::path::{Path, PathBuf};

pub struct GCC;

impl Toolchain for GCC {
    fn compile(cfg: &ProjectConfig, src_path: &PathBuf, release: bool, quiet: bool) -> Result<PathBuf, std::io::Error> {
        let path = Path::new("io.txt");
        Ok(path.to_path_buf())
    }

    fn link(name: &String, obj_path: &PathBuf, release: bool, quiet: bool) -> Result<(), std::io::Error> {
        Ok(())
    }
}