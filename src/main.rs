use pickui::{MenuOptions, MenuOutcome, SelectKey};
use std::process::Command;

fn main() -> std::io::Result<()> {

    hello_test();

    let mut name_list: Vec<String> = Vec::new();
    let mut command_list: Vec<Vec<&str>> = Vec::new();

    // TODO: コマンドをjsonlから読み込み
    // TODO: dataディレクトリ追加

    // TEST: 名前リストにデータを追加
    name_list = vec![
        "print a".to_string(),
        "print b".to_string(),
        "print c".to_string(),
    ];

    // TEST: コマンドリストにデータを追加
    command_list = vec![
        vec!["echo", "a"],
        vec!["echo", "b"],
        vec!["echo", "c"],
    ];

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
            let output = Command::new(command_list[index][0])
                .args(&command_list[index][1..])
                .status()?;
        }
        MenuOutcome::Command(_) => {},
        MenuOutcome::Cancelled => {},
    }

    Ok(())
}

fn hello_test() {
    println!("hello");
}
