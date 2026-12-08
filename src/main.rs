use pickui::{MenuOptions, MenuOutcome, SelectKey};
use std::process::Command;
use serde::Deserialize;
use std::fs;

// コマンドとコマンド名を書くのする構造体
#[derive(Deserialize)]
struct Cmd {
    name: String,
    cmd: Vec<String>,
    alt_cmd: Vec<String>,
}

fn main() -> std::io::Result<()> {
    // 実行中の .exe の場所を取得して、その親フォルダにある data/commands.json を指す
    let exe_path = std::env::current_exe()?;
    let data_path = exe_path
        .parent()
        .unwrap()
        .join("data")
        .join("commands.json");

    // jsonから読み込み
    let content = fs::read_to_string(data_path)?;
    let commands: Vec<Cmd> = serde_json::from_str(&content)?;

    // pickui用のoption構造体を作成
    let options = MenuOptions {
        title: "Select a Command".to_string(), // タイトル
        items: commands.iter().map(|c| c.name.clone()).collect(), // リスト
        enable_command_mode: true, // command modeはオフ
    };

    // pickuiメニュー実行
    match pickui::run_menu(options)? {
        MenuOutcome::Selected {index, key} => { // リストから選ばれた場合

            // o か O かを判定
            let is_alt = match key {
                SelectKey::LowerO => false,
                SelectKey::UpperO => true,
            };

            // 実行するコマンドを格納
            let cmd = if is_alt {
                &commands[index].alt_cmd
            } else {
                &commands[index].cmd
            };

            // コマンドを実行
            Command::new(&cmd[0]).args(&cmd[1..]).status()?;
        }

        MenuOutcome::Command(cmd) => {
            // コマンドを実行
            Command::new(&cmd[0]).args(&cmd[1..]).status()?;
        },
        MenuOutcome::Cancelled => {}, // キャンセルされた場合何もしない
    }

    Ok(())
}
