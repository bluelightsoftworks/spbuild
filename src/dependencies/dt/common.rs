// ==========================
// For information about sp's DT, see `docs/how_it_works/dependency_tree.md`
// ==========================

use petgraph::stable_graph::NodeIndex;
use petgraph::stable_graph::StableGraph;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use crate::structs::project::Project;

pub type ProjectId = String;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileData {
    pub path: PathBuf,
    pub content_hash: u64,
}

#[derive(Debug, Clone)]
pub enum NodeKind {
    File(FileData),
    Project(Arc<Project>),
}

/// Each node has
/// - id: a unique identifier
/// - node_kind: either a file or a project
/// - dependencies: a list of dependencies, each dependency is a tuple of (NodeId, DependencyKind)
pub struct Node {
    pub node_kind: NodeKind,
}

pub struct SPDependencyTree {
    pub graph: StableGraph<Node, ()>,
    pub files: HashMap<PathBuf, NodeIndex>,
    pub projects: HashMap<ProjectId, NodeIndex>,
}

impl SPDependencyTree {
    pub fn new() -> Self {
        Self {
            graph: StableGraph::new(),
            files: HashMap::new(),
            projects: HashMap::new(),
        }
    }
}

impl Default for SPDependencyTree {
    fn default() -> Self {
        Self::new()
    }
}
