use serde::{Deserialize, Serialize};

// Implemented clone for Dependency to allow duplication when needed.
// TODO: Find a way to not use that if possible.
#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Dependency {
    pub name: String,
    pub version: String,
}

impl Dependency {
    pub fn new(name: String, version: String) -> Self {
        Self { name, version }
    }
}
