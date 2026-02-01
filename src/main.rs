pub mod config;
pub mod enviroment;
pub mod error;

use crate::{config::Config, enviroment::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = match EnvInfo::collect() {
        Some(e) => e,
        None => {
            eprintln!("Error collecting enviroment info: no cwd");
            return Err(Box::new(error::Error::EnvError));
        }
    };
    
    if env.args.len() < 2 {
        return Err(Box::new(error::Error::NotEnoughArguments(env.args.len())));
    }
    let task = &env.args[1];
    
    let config = Config::collect(&env)?;
    
    match start_task(&task, &config) {
        Ok(_) => Ok(()),
        Err(err) => Err(err)
    }
}
