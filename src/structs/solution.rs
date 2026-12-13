use crate::structs::project::Project;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct Solution {
    pub name: String,
    pub projects: Vec<Project>,
}

impl Solution {
    pub fn new(name: &str, projects: Vec<Project>) -> Self {
        Solution {
            name: name.to_string(),
            projects,
        }
    }
}
