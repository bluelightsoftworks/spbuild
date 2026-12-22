use petgraph::graph::DiGraph;
use std::path::PathBuf;

/// A unique identifier for a node in the dependency graph
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(usize);

/// Represents the type of file
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeType {
    Header,
    Source,
    Module,
}

/// Describes the relationship
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependencyType {
    Includes,
    Implements,
    Imports,
}

/// Represents a file
pub struct Node {
    pub path: PathBuf,
    pub node_type: NodeType,
}

/// Stores all relationships
pub type DependencyGraph = DiGraph<Node, DependencyType>;
