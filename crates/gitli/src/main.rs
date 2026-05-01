use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let command = args.get(1).map(String::as_str);

    match command {
        Some("inspect") => inspect(),
        Some(other) => println!("Unknown command: {}", other),
        None => println!("Usage: gitli inspect"),
    }
}

fn inspect() {
    println!("Inspecting repository:");

    let branch = run_git_command("branch --show-current");
    println!("Current branch: {}", branch);

    let status = run_git_command("status --short");

    if status.is_empty() {
        println!("Changes: working tree clean");
    } else {
        println!("Changes:");
        println!("{}", status);
    }
}

fn run_git_command(command: &str) -> String {
    let output = Command::new("git")
        .args(command.split_whitespace())
        .output()
        .expect("failed to execute process");

    let out = String::from_utf8_lossy(&output.stdout);
    out.trim().to_string()
}
