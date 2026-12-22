use crate::structs::project::Project;
use std::path::PathBuf;

pub struct LinkOutput {
    pub files: Vec<PathBuf>,
    pub project: Project,
}

pub struct CompileFileList {
    pub compile_inputs: Vec<PathBuf>,
    pub compile_outputs: Vec<PathBuf>,
    pub link_outputs: Vec<PathBuf>,
}
