# func
A rust-built task runner designed to save time and (you and your computer's) memory

## Config format
`func` looks for a `func.toml` file in it's working directory. It uses a very simple command format.
```toml
[task.say-hello]
command = "echo"
args = ["hello", "world!"]
```
You can also specify variables that will be requested through `stdin` when a task is run.
```toml
[task.build-project]
command = "cargo"
variables = ["profile"]
args = ["build", "$profile"]
```
Variables are expanded by prefixing them with a `$`


> There are plans to add a command line option such as `profile=release` to define variables ahead of time.


Additionally, you can add dependencies to a task to run several tasks in single command.
```toml
[task.build]
command = "cmake"
args = ["--build", "./build"]

[task.run]
variables = ["executable"] 
command = "build/$executable"
depends = ["build"]
```
Running the `run` task will first run the `build` task.

> Its important to check for circular dependencies in the task graph. `func` has no circular depencency detection.

## Running tasks
Running tasks is as simple as using a CLI tool.
```shell
func <name of task>
```
> There are plans to add a TUI option to browse available tasks and display their output.

