use crate::error::*;
use crossterm::style::Stylize;
use std::{env};

use crate::config::{Command, Config};

pub struct EnvInfo {
    pub cwd: String,
    pub args: Vec<String>,
}

impl EnvInfo {
    pub fn collect() -> Option<Self> {
        Some(Self {
            cwd: env::current_dir().ok()?.to_string_lossy().to_string(),
            args: env::args().collect::<Vec<String>>(),
        })
    }
}

fn substitute(mut command: Command) -> Command {
    if let Some(vars) = &command.variables {
        if let Some(args) = &mut command.args {
            for var in vars {
                let mut input = String::new();

                loop {
                    println!(
                        "\t🔌 {} needed for {}:",
                        "Input".magenta().bold(),
                        var.as_str().italic()
                    );

                    if let Ok(_) = std::io::stdin().read_line(&mut input) {
                        println!();
                        break;
                    }
                    println!();
                }

                command.command = command
                    .command
                    .replace(format!("${var}").as_str(), input.trim());
                
                for arg in &mut *args {
                    *arg = arg.replace(format!("${var}").as_str(), input.trim());
                }
            }
        }
    }
    command
}

pub fn start_task(
    name: &String,
    config: &Config,
) -> Result<Option<i32>, Box<dyn std::error::Error>> {
    let command = match config.task.get(name) {
        Some(cmd) => cmd,
        None => return Err(Box::new(Error::NoSuchTask(name.to_string()))),
    };

    if let Some(deps) = &command.depends {
        for dependency in deps {
            start_task(dependency, config)?;
        }
    }

    println!(
        "\t{} task {}:\n",
        "⚡️ Running".green().bold(),
        name.as_str().italic()
    );

    run_task(command.clone())
}

fn run_task(mut command: Command) -> Result<Option<i32>, Box<dyn std::error::Error>> {
    command = substitute(command);
    
    let process = std::process::Command::new(&command.command)
        .args(command.args.as_deref().unwrap_or(&[]))
        .spawn()?
        .wait()?
        .code();

    if let Some(code) = process {
        if code == 0 {
            println!("\t✅ {} with exit code: 0", "Finished".green().bold());
        } else {
            println!("\t❌ {} with exit code: {code}", "Finished".red().bold())
        }
        return Ok(Some(code));
    }

    println!("\t⚠️ {} without an exit code", "Finished".yellow().bold());
    Ok(None)
}
