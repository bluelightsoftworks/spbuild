use crate::dependencies::external_resolver::resolve_additional_include_directories;
use crate::dependencies::external_resolver::resolve_external_deps;
use crate::dependencies::local_resolver::resolve_local_deps;

use crate::structs::project::Project;
use crate::structs::solution::Solution;
use pkg_config::Library;
use std::path::{Path, PathBuf};

/// Build inputs computed for a single project.
#[derive(Clone)]
pub struct ProjectBuildInputs {
    /// Local projects that must be built before `project`.
    /// This is transitive and ordered so dependencies appear before dependents.
    pub local_deps_in_order: Vec<Project>,
    /// External dependencies that must be linked when building `project`.
    /// those are Library objects that will be used by the compiler and linker with l flags
    pub external_deps_in_order: Vec<Library>,
    /// Include directories to pass to the compiler when compiling `project`.
    /// These are absolute or solution-root-relative paths (caller decides how to interpret).
    pub include_dirs: Vec<PathBuf>,
    /// Directories that contain linkable outputs for local deps (currently: `.o` files).
    ///
    /// For a dependencies at `<solution_root>/<dep.path>`, this is typically:
    /// `<solution_root>/output/<project.target>/<dep.path>`.
    pub dep_output_dirs: Vec<PathBuf>,
}

/// Computes include directories for `project`.
///
/// - Validates that `project.additional_includes` exist relative to `<solution_root>/<project.path>`.
/// - Adds each local dependencies' project root as an include directory.
///
/// # Returns
/// A ProjectBuildInputs struct
pub fn resolve_dependencies(
    project: &Project,
    solution: &Solution,
    solution_root: &Path,
) -> Result<ProjectBuildInputs, String> {
    let mut include_dirs: Vec<PathBuf> = Vec::new();
    let mut dep_output_dirs: Vec<PathBuf> = Vec::new();

    // Project additional include dirs
    let additional_includes = resolve_additional_include_directories(
        &project.additional_includes,
        &solution_root.join(&project.path),
    )?;
    include_dirs.extend(additional_includes);

    // Local dependency source roots are include directories; their build outputs are handled separately.
    let (local_deps_in_order, local_dep_output_dirs) =
        resolve_local_deps(project, solution, solution_root)?;

    // Gets include dirs from project path and solution root
    include_dirs.extend(
        local_deps_in_order
            .iter()
            .map(|p| solution_root.join(&p.path)),
    );

    // Maps local dependencies to their output directories (e.g., `.o` files) for linking
    dep_output_dirs.extend(local_dep_output_dirs);

    // External dependencies
    let external_deps_in_order = resolve_external_deps(project, &local_deps_in_order);

    Ok(ProjectBuildInputs {
        local_deps_in_order,
        external_deps_in_order,
        include_dirs,
        dep_output_dirs,
    })
}
