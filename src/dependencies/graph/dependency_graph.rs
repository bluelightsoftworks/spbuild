use std::path::PathBuf;
use petgraph::graph::DiGraph;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(usize);


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Header,
    Source,
    Module,
}


#[derive(Debug)]
pub struct Node {
    pub path: PathBuf,
    pub node_type: NodeKind,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependencyType {
    Includes,
    Implements,
    Imports,
}


#[derive(Debug, Clone, Copy)]
pub struct Dependency {
    pub target: NodeId,
    pub kind: DependencyType,
}

pub type DependencyGraph = DiGraph<Node, DependencyType>;