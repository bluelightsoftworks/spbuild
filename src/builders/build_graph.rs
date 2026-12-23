use crate::structs::project::Project;
use std::path::PathBuf;


/// A compile or link input-output file correspondence, associated with a project
pub struct FileIOCorrespondence {
    pub project: Project,
    pub input_file: PathBuf,
    pub output_file: PathBuf,
}

/// A complete list of all the files that needs to be compiled and linked, with project-wise separation
pub struct CompileFileList {
    pub compiles: Vec<FileIOCorrespondence>,
    pub links: Vec<FileIOCorrespondence>,
}

impl CompileFileList {
    /// Returns a vector of all the input files that needs to be compiled
    pub fn get_compiles_inputs(&self) -> Vec<PathBuf> {
        self.compiles.iter().map(|c| c.input_file.clone()).collect()
    }

    /// Returns a vector of all the output files that will be generated after compilation
    pub fn get_compiles_outputs(&self) -> Vec<PathBuf> {
        self.compiles.iter().map(|c| c.output_file.clone()).collect()
    }

    /// Returns a vector of all the input files that needs to be linked
    pub fn get_links_inputs(&self) -> Vec<PathBuf> {
        self.links.iter().map(|l| l.input_file.clone()).collect()
    }

    /// Returns a vector of all the output files that will be generated after linking
    pub fn get_links_outputs(&self) -> Vec<PathBuf> {
        self.links.iter().map(|l| l.output_file.clone()).collect()
    }
}