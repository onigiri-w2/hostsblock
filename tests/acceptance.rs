/// spec.md「詳細チェック項目」の受け入れテスト
///
/// hostsblock::run(inputs, path) を一時ファイルに対して実行することで、
/// adminパスワードなし・/etc/hosts を触らずに検証する。
use std::fs;
use std::io::Write;
use tempfile::NamedTempFile;

fn make_hosts(content: &str) -> NamedTempFile {
    let mut f = NamedTempFile::new().unwrap();
    write!(f, "{}", content).unwrap();
    f
}

fn hosts_content(f: &NamedTempFile) -> String {
    fs::read_to_string(f.path()).unwrap()
}

// ── URL形式からドメイン部分のみを抽出して追記できる ────────────────────────

#[test]
fn url_with_path_and_query_extracts_domain() {
    let f = make_hosts("127.0.0.1 localhost\n");
    let path = f.path().to_str().unwrap();

    let added = hostsblock::run(&["https://youtube.com/watch?v=xxx"], path).unwrap();

    assert_eq!(added, vec!["youtube.com"]);
    let content = hosts_content(&f);
    assert!(content.contains("127.0.0.1 youtube.com"));
    assert!(content.contains("::1 youtube.com"));
}

#[test]
fn url_with_subdomain_extracts_full_subdomain() {
    let f = make_hosts("127.0.0.1 localhost\n");
    let path = f.path().to_str().unwrap();

    let added = hostsblock::run(&["https://www.example.co.jp/path?q=1"], path).unwrap();

    assert_eq!(added, vec!["www.example.co.jp"]);
}

// ── 複数ドメインを一括追記できる ────────────────────────────────────────────

#[test]
fn multiple_domains_added_at_once() {
    let f = make_hosts("127.0.0.1 localhost\n");
    let path = f.path().to_str().unwrap();

    let added = hostsblock::run(
        &["youtube.com", "https://twitter.com/home", "reddit.com"],
        path,
    )
    .unwrap();

    assert_eq!(added.len(), 3);
    let content = hosts_content(&f);
    assert!(content.contains("127.0.0.1 youtube.com"));
    assert!(content.contains("127.0.0.1 twitter.com"));
    assert!(content.contains("127.0.0.1 reddit.com"));
}

// ── 既存ドメインは重複して追記されない ──────────────────────────────────────

#[test]
fn existing_domain_is_not_duplicated() {
    let f = make_hosts("127.0.0.1 youtube.com\n::1 youtube.com\n");
    let path = f.path().to_str().unwrap();

    let added = hostsblock::run(&["youtube.com"], path).unwrap();

    assert!(added.is_empty(), "既存ドメインは追記されないはず");
    let content = hosts_content(&f);
    assert_eq!(
        content.matches("127.0.0.1 youtube.com").count(),
        1,
        "127.0.0.1エントリが重複している"
    );
}

#[test]
fn mix_of_existing_and_new_only_adds_new() {
    let f = make_hosts("127.0.0.1 existing.com\n::1 existing.com\n");
    let path = f.path().to_str().unwrap();

    let added = hostsblock::run(&["existing.com", "new.com"], path).unwrap();

    assert_eq!(added, vec!["new.com"]);
    let content = hosts_content(&f);
    assert_eq!(content.matches("127.0.0.1 existing.com").count(), 1);
    assert!(content.contains("127.0.0.1 new.com"));
}

// ── 不正な文字列はエラーになる ───────────────────────────────────────────────

#[test]
fn error_on_space_in_input() {
    let f = make_hosts("127.0.0.1 localhost\n");
    let path = f.path().to_str().unwrap();

    assert!(hostsblock::run(&["not a domain"], path).is_err());
}

#[test]
fn error_on_newline_in_input() {
    let f = make_hosts("127.0.0.1 localhost\n");
    let path = f.path().to_str().unwrap();

    assert!(hostsblock::run(&["example.com\nevil.com"], path).is_err());
}

#[test]
fn error_on_no_dot() {
    let f = make_hosts("127.0.0.1 localhost\n");
    let path = f.path().to_str().unwrap();

    assert!(hostsblock::run(&["localhost"], path).is_err());
}

#[test]
fn error_on_invalid_chars() {
    let f = make_hosts("127.0.0.1 localhost\n");
    let path = f.path().to_str().unwrap();

    assert!(hostsblock::run(&["exämple.com"], path).is_err());
}

// ── 複数追記時、1件でも不正なら全件追記されない ─────────────────────────────

#[test]
fn one_invalid_in_batch_rejects_all() {
    let f = make_hosts("127.0.0.1 localhost\n");
    let path = f.path().to_str().unwrap();
    let original = hosts_content(&f);

    // valid + invalid の混在
    let result = hostsblock::run(&["youtube.com", "not a domain", "reddit.com"], path);

    assert!(result.is_err(), "不正な入力があればErrのはず");
    assert_eq!(
        hosts_content(&f),
        original,
        "エラー時はファイルが変更されていないはず"
    );
}

#[test]
fn invalid_url_in_batch_rejects_all() {
    let f = make_hosts("127.0.0.1 localhost\n");
    let path = f.path().to_str().unwrap();
    let original = hosts_content(&f);

    let result = hostsblock::run(&["youtube.com", "https://"], path);

    assert!(result.is_err());
    assert_eq!(hosts_content(&f), original);
}
