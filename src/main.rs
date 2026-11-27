use pickui::{MenuOptions, MenuOutcome, SelectKey};

struct Command {
    name: String,
    cmd_text: String,
}

fn main() -> std::io::Result<()> {

    let command_list: Vec<Command> = Vec::new();

    // TODO: コマンドをjsonlから読み込み
    // TODO: dataディレクトリ追加

    let options = MenuOptions {
        title: "Select an item".to_string(),
        items: vec!["Apple".to_string(), "Banana".to_string(), "Cherry".to_string()],
        enable_command_mode: true,
    };

    match pickui::run_menu(options)? {
        MenuOutcome::Selected { index, key } => {
            let action = match key {
                SelectKey::LowerO => "opened",
                SelectKey::UpperO => "opened in alt mode",
            };
            println!("Item {} {}", index, action);
        }
        MenuOutcome::Command(args) => println!("Command: {:?}", args),
        MenuOutcome::Cancelled => println!("Cancelled"),
    }

    Ok(())
}
