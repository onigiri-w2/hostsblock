# review-notes.md

## 観察

- `lib.rs:6` `run(&[&str])` — 関数の引数に所有権が不要なら、参照型で受け取る。
- `main.rs` — 空行は段落の区切り。同じ概念のコードは空行なしで寄せる。人間は空行で「話題が変わった」と無意識に読む。関数分割と同じくらい認知負荷に影響する。（Clean Code Ch.5、Code Completeでも確立された原則）
- 人間は空行を「話題の区切り」として無意識に読む。同じ段落に属するコードは空行なしで寄せる。空行はコードの意味的なまとまりを表現する。関数で分けるのと同じくらい認知負荷に影響する。
- `lib.rs`, `main.rs` — 命名が意図を表していない。`run`は何をするのか読めない。`inputs`も迷子。最初から命名が終わっている。
- `lib.rs:6` `run(&inputs)` — コードは本を読むように読めなければならない。関数名・変数名を繋げたとき英語の文として意味が通ること。`run(&inputs)` は読めない。`block_domains(&domains)` なら「block domains at HOSTS_PATH」と読める。
- `lib.rs` — usecase層を中心に据える。`usecase.rs` が「何をするシステムか」を表現する入口になる。命名もユースケース語彙に揃う。interfaceを問わなくなる。`main.rs`はCLIというinterfaceの一つに過ぎず、HTTPでも同じusecase層を使える。
- `domain.rs` — 同じ階層のファイルは抽象度を揃える。`usecase.rs`（高）と`domain.rs`（低レベルな文字列パース）が混在するのは認知負荷が上がる。Clean CodeではCLoA（Consistent Level of Abstraction）、DDDではlayer分離として確立された原則。`domain.rs`の役割は`model.rs`に移し、`Domain`型として表現する。
- `model.rs` `Domain` — 値オブジェクトはコンストラクタに不正条件を入れることで不正な状態が作られないことを保証する（Smart Constructorパターン）。それだけに徹する。変換ロジックはコンストラクタに入れない。変換が必要ならファクトリメソッドとして別に定義する（例: `from_url`）。Rustの慣習ではコンストラクタは`new`。
- `model.rs` `Domain` — 「Parse, don't validate」。入力の種類を呼び出し側に判断させない。`Domain::parse(input)`や`FromStr`トレイトで内部で振り分ける。呼び出し側はURLでもドメイン文字列でも気にしなくていい。Rustでは`"youtube.com".parse::<Domain>()`と書ける。
- `usecase.rs` — 理想はDIP（依存関係逆転の原則）に従い、usecaseはtraitに依存させる。infraの具体型（`HostsFile`）に直接依存しない。規模が小さい場合はYAGNIで具体型への依存を許容する。判断基準: テストでモックが必要になった、またはinfraの実装が複数になったらtraitに切り出す。DIの渡し方は関数引数でも構造体の初期化時でもどちらでもよい。依存が増えてきたら構造体化を検討する程度。
- 全体のエラー設計 — `Result<_, String>` はエラー情報が文字列に潰れ、呼び出し側でエラー種別を判断できない。Rustではまず `anyhow` から始めるのがよい。エラー種別を呼び出し側が扱う必要が出てきたら `thiserror` で独自エラー型を定義する。
- `main.rs` の表示が複雑になり始めたら `cli.rs` を切り出す。引数パースと出力フォーマットを `cli.rs` に移し、`main.rs` はエントリポイントだけに絞る。これは関心の分離（SoC）とSRP。Clean ArchitectureではCLIはアダプターの一つに過ぎず、usecaseが中心（ポート）。HTTPに変えたければアダプターを追加するだけでusecase層は触らない。
- `infra.rs` `HostsFile` — ドメイン上の「もの」を表現するならオブジェクト、操作を表現するなら関数。`HostsFile`はシステム上の実在物なのでオブジェクトとして表現するのがドメインに忠実。状態の多寡はオブジェクトにするかどうかの判断基準ではない。
