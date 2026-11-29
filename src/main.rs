use pickui::{MenuOptions, MenuOutcome, SelectKey};
use std::process::Command;
use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
struct Cmd {
    name: String,
    cmd: Vec<String>,
    alt_cmd: Vec<String>,
}

fn main() -> std::io::Result<()> {

    let content = fs::read_to_string("./data/commands.json")?;
    let commands: Vec<Cmd> = serde_json::from_str(&content)?;

    let name_list: Vec<String> = commands.iter().map(|c| c.name.clone()).collect();

    let options = MenuOptions {
        title: "Select a Command".to_string(),
        items: name_list,
        enable_command_mode: false,
    };

    match pickui::run_menu(options)? {
        MenuOutcome::Selected {index, key} => {
            let is_alt = match key {
                SelectKey::LowerO => false,
                SelectKey::UpperO => true,
            };

            let cmd = if is_alt {
                &commands[index].cmd
            } else {
                &commands[index].alt_cmd
            };

            Command::new(&cmd[0]) .args(&cmd[1..]) .status()?;
        }
        MenuOutcome::Command(_) => {},
        MenuOutcome::Cancelled => {},
    }

    Ok(())
}
