use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let command = args.get(1).map(String::as_str);

    match command {
        Some("inspect") => {
            println!("Inspecting repository:");
            inspect();
        }
        Some(other) => println!("Unknown command: {}", other),
        None => println!("Usage: gitli inspect"),
    }
}

fn inspect() {
    let output = Command::new("git")
        .args(["branch", "--show-current"])
        .output()
        .expect("failed to execute process");

    let branch = String::from_utf8_lossy(&output.stdout);
    println!("Branch: {}", branch.trim());
}
