use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

use crate::structs::dependency::Dependency;
use crate::structs::target::{Architecture, CppVersion, Platform};

#[derive(Deserialize, Serialize, Eq, PartialEq, Clone, Debug)]
pub enum ProjectType {
    StaticLib,
    DynamicLib,
    Executable,
    TestSuite,
}

impl fmt::Display for ProjectType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            ProjectType::StaticLib => write!(f, "Static Library"),
            ProjectType::DynamicLib => write!(f, "Dynamic Library"),
            ProjectType::Executable => write!(f, "Executable"),
            ProjectType::TestSuite => write!(f, "Test Suite (not implemented yet)"),
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Project {
    pub name: String, // Primary key. Must be unique
    pub version: String,
    pub project_type: ProjectType,
    pub cpp_version: CppVersion,
    pub target_archs: Vec<Architecture>,
    pub target_platforms: Vec<Platform>,
    pub path: PathBuf,
    pub entrypoint: PathBuf,
    pub dependencies: Vec<Dependency>,
    pub additional_includes: Vec<PathBuf>,
    #[serde(rename = "additional_static_libs", default)]
    pub additional_libs: Vec<PathBuf>,
}

impl fmt::Display for Project {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl Project {
    pub fn new(
        name: &str,
        version: &str,
        project_type: ProjectType,
        cpp_version: CppVersion,
        target_archs: Vec<Architecture>,
        target_platforms: Vec<Platform>,
        path: PathBuf,
        entrypoint: PathBuf, // can be empty for libraries
        dependencies: Vec<Dependency>,
        additional_includes: Vec<PathBuf>,
        additional_libs: Vec<PathBuf>,
    ) -> Self {
        Self {
            name: name.to_string(),
            version: version.to_string(),
            project_type,
            cpp_version,
            target_archs,
            target_platforms,
            path,
            entrypoint,
            dependencies,
            additional_includes,
            additional_libs,
        }
    }

    pub fn to_dependency(&self) -> Dependency {
        Dependency::new(self.name.to_string(), self.version.to_string())
    }
}
