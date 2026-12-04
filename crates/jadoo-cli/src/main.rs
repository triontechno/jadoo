use std::{
    env,
    io::{self, Write},
    path::PathBuf,
    process::Command,
};

use jadoo_assistant::{AssistantRuntime, Intent, understand_text};
use jadoo_core::{AssistantRequest, Capability, InputSource, PermissionSet, ResponseStatus};

struct Config {
    root: Option<PathBuf>,
    allow_read: bool,
    model: Option<PathBuf>,
    llama_cli: PathBuf,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("JADOO: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let config = parse_args()?;
    let runtime = match (&config.root, config.allow_read) {
        (Some(root), true) => Some(AssistantRuntime::new(
            root.clone(),
            PermissionSet::new([Capability::ReadFiles]),
            30,
        )?),
        (Some(_), false) => {
            return Err(
                "a search root was supplied without --allow-read; no filesystem access granted"
                    .to_owned(),
            );
        }
        (None, true) => {
            return Err("--allow-read requires an explicit --root directory".to_owned());
        }
        (None, false) => None,
    };

    println!("JADOO local assistant. Type /exit to quit.");
    if config.model.is_some() {
        println!("Local model: enabled");
    } else {
        println!("Local model: not configured (filename search remains available)");
    }

    let stdin = io::stdin();
    let mut request_number = 0_u64;
    loop {
        print!("You> ");
        io::stdout().flush().map_err(|error| error.to_string())?;
        let mut line = String::new();
        if stdin\n            .read_line(&mut line)\n            .map_err(|error| error.to_string())?\n            == 0\n        {
            break;
        }
        let text = line.trim();
        if text.eq_ignore_ascii_case("/exit") || text.eq_ignore_ascii_case("/quit") {
            break;
        }
        if text.is_empty() {
            continue;
        }

        request_number += 1;
        if matches!(understand_text(text), Intent::SearchFiles { .. }) {
            let Some(runtime) = &runtime else {
                println!(
                    "JADOO> File search is disabled. Restart with --root <directory> --allow-read."
                );
                continue;
            };
            let request = AssistantRequest {
                id: format!("cli-{request_number}"),
                text: text.to_owned(),
                source: InputSource::Text,
            };
            let response = runtime.handle(&request, false);
            println!("JADOO> {}", response.message);
            if response.status == ResponseStatus::Completed {
                for artifact in response.artifacts {
                    println!(
                        "  {}  ({})",
                        artifact.location,
                        artifact.media_type.as_deref().unwrap_or("unknown type")
                    );
                }
            }
            continue;
        }

        match &config.model {
            Some(model) => match ask_local_model(&config.llama_cli, model, text) {
                Ok(answer) => println!("JADOO> {answer}"),
                Err(error) => println!("JADOO> Local model failed: {error}"),
            },
            None => println!(
                "JADOO> I can search filenames when enabled. General AI responses need a local model; configure --model <GGUF-file>."
            ),
        }
    }

    Ok(())
}

fn parse_args() -> Result<Config, String> {
    let mut args = env::args().skip(1);
    let mut config = Config {
        root: None,
        allow_read: false,
        model: None,
        llama_cli: PathBuf::from("llama-cli"),
    };

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--root" => {
                let value = args.next().ok_or("--root requires a directory")?;
                config.root = Some(PathBuf::from(value));
            }
            "--allow-read" => config.allow_read = true,
            "--model" => {
                let value = args.next().ok_or("--model requires a GGUF model path")?;
                config.model = Some(PathBuf::from(value));
            }
            "--llama-cli" => {
                let value = args\n                    .next()\n                    .ok_or("--llama-cli requires an executable path")?;
                config.llama_cli = PathBuf::from(value);
            }
            "--help" | "-h" => {
                println!(
                    "Usage: jadoo [--root DIR --allow-read] [--model FILE.gguf] [--llama-cli PATH]"
                );
                println!(
                    "File search is limited to the explicit root. Mutating tools are not enabled."
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}; use --help")),
        }
    }

    if let Some(model) = &config.model {
        if !model.is_file() {
            return Err(format!("model file does not exist: {}", model.display()));
        }
    }
    if let Some(root) = &config.root {
        if !root.is_dir() {
            return Err(format!(\n                "search root is not a directory: {}",\n                root.display()\n            ));
        }
    }
    Ok(config)
}

fn ask_local_model(
    llama_cli: &std::path::Path,
    model: &std::path::Path,
    user_text: &str,
) -> Result<String, String> {
    let prompt = format!(
        "You are JADOO, a concise local computer assistant. Answer informational questions clearly. \
         Never claim to have opened, changed, moved, deleted, or found a file unless a verified JADOO tool result says so. \
         Never ask the user to run an arbitrary shell command on your behalf.\n\nUser: {user_text}\nJADOO:"
    );

    // Invoke the configured inference binary directly. No shell is involved.
    let output = Command::new(llama_cli)
        .arg("-m")
        .arg(model)
        .arg("-p")
        .arg(prompt)
        .arg("-n")
        .arg("256")
        .arg("--no-display-prompt")
        .arg("--simple-io")
        .arg("--log-disable")
        .output()
        .map_err(|error| format!("could not start {}: {error}", llama_cli.display()))?;

    if !output.status.success() {
        return Err(format!("llama.cpp exited with {}", output.status));
    }
    let answer = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if answer.is_empty() {
        return Err("model returned an empty response".to_owned());
    }
    Ok(answer)
}
