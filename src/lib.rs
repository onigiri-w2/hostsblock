pub mod domain;
pub mod hosts;

/// メインロジック: 入力を全件バリデーションしてから hosts_path に追記する。
/// 1件でも不正な入力があれば何も書かずにErrを返す。
pub fn run(inputs: &[&str], hosts_path: &str) -> Result<Vec<String>, String> {
    let mut domains = Vec::new();
    for input in inputs {
        domains.push(domain::parse_input(input)?);
    }
    hosts::append_domains_to(hosts_path, &domains)
}
