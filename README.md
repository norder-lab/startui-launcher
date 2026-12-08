# starui-launcher  

初回更新日: 2026/12/02(水)  
最終更新日: 2026/12/02(水)  

![](./images/sample.gif)  

## 1. 概要  

`starui-launcher` は, 事前に設定ファイルへ登録したコマンドを TUI リストから選択し, 即座に実行できるランチャーツールです.  
`data/commands.json` にコマンド一覧を定義しておくことで, 以下の操作が可能になります.  

- TUI メニューから登録済みコマンドを一覧表示して選択する  
- 選択時のキー(`o` / `O`)によって, 通常コマンド(`cmd`)と代替コマンド(`alt_cmd`)を使い分ける  
- 選択したコマンドをその場で子プロセスとして実行する  
- コマンドモードからコマンドを実行する

```mermaid  
flowchart TD  
    A[starui-launcher 起動] --> B[実行ファイル配下の data/commands.json を読み込み]  
    B --> C[pickui で選択メニューを表示]  
    C --> D{操作結果}  
    D -->|o キーで選択| E[cmd を実行]  
    D -->|O キーで選択| F[alt_cmd を実行]  
    D -->|キャンセル| G[何もせず終了]  
    D -->|コマンド入力| H[入力されたコマンドを終了]  
    E --> I[プロセス終了を待機して終了]  
    F --> I  
```  


## 2. 前提条件  

### 2.1. 必要な環境・依存クレート  

ソースコードからビルドする場合, Rust のビルド環境(`cargo` / `rustc`)が必要です.  
プログラムは以下のクレートに依存しています.  

- `pickui`(TUI 選択メニューの表示と入力処理)  
- `serde`(`Deserialize` 導出マクロを利用するため `derive` feature が必要)  
- `serde_json`(`commands.json` のパース)  

### 2.2. ディレクトリ構成  

本ツールは, **実行ファイル自身の親ディレクトリ**を基準として `data/commands.json` を参照します.  
実行ファイル(`starui-launcher` または `starui-launcher.exe`)と同じ階層に `data` ディレクトリを作成し, その中に `commands.json` を配置してください.  

```text  
<任意のディレクトリ>/  
├── starui-launcher(.exe)  
└── data/  
    └── commands.json  
```  


## 3. データ構造  

### 3.1. `commands.json` のスキーマ  

`data/commands.json` は, コマンド定義オブジェクトを要素とする JSON 配列(`Vec<Cmd>`)で記述します.  
プログラム内の `Cmd` 構造体と各フィールドの仕様は以下の通りです.  

| フィールド名 | 型 | 必須 | 説明 |  
|:-------------|:--------------|:-----|:------------------------------------------------------------------------|  
| `name` | `string` | 必須 | TUI メニューに表示されるコマンドの表示名. |  
| `cmd` | `string[]` | 必須 | 通常選択(`o`)時に実行されるコマンド. 先頭要素が実行プログラム, 2要素目以降が引数. |  
| `alt_cmd` | `string[]` | 必須 | 代替選択(`O`)時に実行されるコマンド. 配列の構成は `cmd` と同様. |  

> [!IMPORTANT]  
> `Cmd` 構造体には `Option` や `#[serde(default)]` が指定されていないため, `name`, `cmd`, `alt_cmd` の 3 フィールドはいずれも必須です. 1 つでも欠けていると JSON の読み込み時にエラーで終了します.  

### 3.2. `commands.json` の記述例  

```json  
[  
  {  
    "name": "Git Status / Log",  
    "cmd": ["git", "status"],  
    "alt_cmd": ["git", "log", "--oneline", "-n", "10"]  
  },  
  {  
    "name": "Neovim(Current Dir / Init)",  
    "cmd": ["nvim", "."],  
    "alt_cmd": ["nvim", "~/.config/nvim/init.lua"]  
  }  
]  
```  


## 4. 使い方  

### 4.1. セットアップ手順  

1. リポジトリをビルドし, 実行ファイルを生成します.  

```bash  
cargo build --release  
```  

2. 生成された実行ファイルと同じディレクトリに `data` フォルダを作成し, `commands.json` を配置します.  
3. `commands.json` に実行したいコマンドを JSON 配列形式で記述します.  

### 4.2. 起動と操作  

ターミナルから `starui-launcher` を実行すると, タイトルが `Select a Command` の TUI メニューが表示されます.  

```bash  
./starui-launcher  
```  

メニュー表示中の選択キーと動作の対応は以下の通りです.  

| キー / 状態 | `pickui` 上の判定 | 動作 |  
|:------------|:------------------------|:---------------------------------------------|  
| `o` | `SelectKey::LowerO` | 選択中エントリの `cmd` を実行します. |  
| `O` | `SelectKey::UpperO` | 選択中エントリの `alt_cmd` を実行します. |  
| `q` | `MenuOutcome::Cancelled`| コマンドを実行せず, そのまま正常終了します. |  
| `q` | `MenuOutcome::Command`| 入力されたコマンドをそのまま実行します. |  

コマンドを選択すると対象プロセスが起動され, そのプロセスが終了するまで待機した後に `starui-launcher` も終了します.  


## 5. OSごとのコマンド記述方法(`/C` や `-c` の扱い)  

### 5.1. 直接実行とシェル経由実行の違い  

本ツールは内部で `std::process::Command::new(&cmd[0]).args(&cmd[1..]).status()` を使用しています.  
これは **シェルを介さずに OS のプロセスを直接起動する** 仕組みです.  

- **直接実行できるもの:** `PATH` が通っている単体の実行ファイル(例: `git`, `nvim`, `python3`, `cargo`). 引数は配列の要素ごとに分割して渡します.  
- **シェル経由が必要なもの:** 以下のようなシェル機能を利用したい場合は, 配列の先頭に OS ごとのシェルを指定し, コマンド文字列を渡す必要があります.  
  - シェル組み込みコマンド(Windows の `dir`, `echo`, `cls`, `start` など)  
  - パイプ(`|`), リダイレクト(`>`, `>>`), コマンド連結(`&&`, `;`)  
  - 環境変数の展開(`%USERPROFILE%`, `$HOME`)やワイルドカード(`*`)  
  - Windows における `.bat` / `.cmd` スクリプトの実行  

### 5.2. OS・シェル別の実行オプション一覧  

| OS | シェル | 先頭要素の例 | 主なオプション | 用途・挙動 |  
|:------------|:---------------|:-------------|:---------------|:----------------------------------------------------------------------|  
| Windows | Command Prompt | `cmd` | `/C` | 指定したコマンドを実行した後, コマンドプロンプトを終了します. |  
| Windows | Command Prompt | `cmd` | `/K` | 指定したコマンドを実行した後, コマンドプロンプトを開いたまま維持します. |  
| Windows | PowerShell | `powershell` / `pwsh` | `-Command`(`-c`)| 指定した PowerShell コマンドやスクリプトブロックを実行します. |  
| Windows | PowerShell | `powershell` / `pwsh` | `-NoExit` | コマンド実行後もシェルを終了せず維持します(`-Command` と併用). |  
| Linux/macOS | POSIX Shell | `sh` | `-c` | 続く文字列をコマンドとして解釈・実行し, 完了後に終了します. |  
| Linux/macOS | Bash / Zsh | `bash` / `zsh` | `-c` | Bash / Zsh 固有の構文や展開を使いたい場合に指定します. |  

### 5.3. OS別の記述例  

#### Windows(`cmd` / `powershell` を利用する場合)  

```json  
[  
  {  
    "name": "Build & Test(cmd /C)",  
    "cmd": ["cmd", "/C", "cargo build && cargo test"],  
    "alt_cmd": ["cmd", "/K", "cargo test"]  
  },  
  {  
    "name": "Open URL(cmd /C start)",  
    "cmd": ["cmd", "/C", "start", "", "[https://github.com](https://github.com)"],  
    "alt_cmd": ["powershell", "-Command", "Start-Process [https://github.com](https://github.com)"]  
  },  
  {  
    "name": "List Files(PowerShell)",  
    "cmd": ["powershell", "-Command", "Get-ChildItem | Sort-Object LastWriteTime"],  
    "alt_cmd": ["powershell", "-NoExit", "-Command", "Get-ChildItem"]  
  }  
]  
```  

> [!TIP]  
> Windows の `cmd /C start` でダブルクォートを含むパスや URL を開く場合, `start` コマンドは最初のクォート引数を「ウィンドウタイトル」として解釈します. 意図しない挙動を防ぐため, 上記の例のように `start` の直後に空文字列 `""` を挟むのが一般的です.  

#### Linux / macOS(`sh` / `bash` を利用する場合)  

```json  
[  
  {  
    "name": "Build & Test(sh -c)",  
    "cmd": ["sh", "-c", "cargo build && cargo test"],  
    "alt_cmd": ["bash", "-c", "cargo test -- --nocapture"]  
  },  
  {  
    "name": "Search TODOs(Pipe)",  
    "cmd": ["sh", "-c", "rg 'TODO' | head -n 20"],  
    "alt_cmd": ["sh", "-c", "rg 'FIXME' | head -n 20"]  
  }  
]  
```  


## 6. 注意事項  

- **空配列によるパニック:** `cmd` または `alt_cmd` に空配列 `[]` を設定した状態でその系統を実行すると, `&cmd[0]` へのアクセス時にインデックス範囲外(`index out of bounds`)でパニックが発生します. 代替コマンドを使わない項目であっても, `alt_cmd` には `cmd` と同じコマンドを指定するなど, 1 要素以上を入れておくことを推奨します.  
- **設定ファイルの解決基準:** `data/commands.json` はカレントワーキングディレクトリではなく, `std::env::current_exe()` で取得した実行ファイルの親ディレクトリ基準で読み込まれます. シンボリックリンク経由で起動した場合のパス解決は OS の挙動に依存するため, 読み込みエラーになる場合は実体側のディレクトリに `data/commands.json` が配置されているか確認してください.  
- **チルダ(`~`)などの展開:** `Command::new` の直接実行では `~` や環境変数が自動展開されません. パス展開が必要な場合は, 絶対パスを記述するか, シェル経由(`sh -c` や `cmd /C`)で実行してください.  
- **セキュリティ:** `commands.json` に記述されたコマンドは確認プロンプトなしで即座に実行されます. 外部から取得した信頼できない設定ファイルをそのまま配置・実行しないでください.  
