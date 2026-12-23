use crate::helpers::version_tools::version_check;
use crate::structs::project::Project;

use pkg_config::{Config, Library};
use std::path::{Path, PathBuf};

pub fn find_external_dependency(name: &String, version: &String) -> Result<Library, String> {
    let config = Config::new();

    match config.probe(name.as_str()) {
        Ok(lib) => {
            // if found

            // Check version
            if version_check(version, &lib.version) {
                Ok(lib)
            } else {
                Err(format!(
                    "Found version '{}' for dependencies '{}', but it does not satisfy the required version '{}'.",
                    lib.version, name, version
                ))
            }
        }
        Err(e) => Err(format!(
            "Failed to find external dependencies '{}': {}",
            name, e
        )),
    }
}

pub fn resolve_additional_include_directories(
    additional_includes: &Vec<PathBuf>,
    base_path: &Path,
) -> Result<Vec<PathBuf>, String> {
    let mut include_dirs: Vec<PathBuf> = Vec::new();

    // Check existence for each directory
    for inc in additional_includes {
        let abs_inc_path = base_path.join(inc);
        Console::log_verbose(
            format!("Adding additional include path: {}", abs_inc_path.display()).as_str(),
        );
        if !abs_inc_path.exists() {
            Console::log_fatal_and_exit(
                format!(
                    "Additional include path does not exist: {}",
                    abs_inc_path.display()
                )
                .as_str(),
            );
            return Err("Failed to add additional include path".to_string());
        }
        include_dirs.push(abs_inc_path);
    }

    Ok(include_dirs)
}

pub fn resolve_external_deps(project: &Project, local_deps_in_order: &[Project]) -> Vec<Library> {
    let mut external_deps_in_order: Vec<Library> = Vec::new();

    for dep in &project.dependencies {
        if !local_deps_in_order.iter().any(|p| p.name == dep.name) {
            // Not a local dependency, so it's an external dependency
            match find_external_dependency(&dep.name, &dep.version) {
                Ok(lib) => {
                    Console::log_verbose(
                        format!(
                            "Found external dependency '{}' with version '{}'",
                            dep.name, lib.version
                        )
                        .as_str(),
                    );
                    external_deps_in_order.push(lib);
                }
                Err(e) => {
                    Console::log_fatal_and_exit(
                        format!(
                            "Failed to resolve external dependency '{}': {}",
                            dep.name, e
                        )
                        .as_str(),
                    );
                }
            }
        }
    }

    external_deps_in_order
}
