

use std::collections::HashMap;

use crate::enviroment::EnvInfo;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub task: HashMap<String, Command>
}

#[derive(Debug, Deserialize, Clone)]
pub struct Command {
    pub command: String,
    pub args: Option<Vec<String>>,
    pub depends: Option<Vec<String>>,
    pub variables: Option<Vec<String>>
}

impl Config {
    pub fn collect(env: &EnvInfo) -> Result<Config, Box<dyn std::error::Error>> {
        let search_path = env.cwd.clone() + "/func.toml";
        
        let content = std::fs::read(search_path)?;
        
        let content = String::from_utf8(content)?;
        
        return Ok(toml::from_str(content.as_str())?);
    }
}
