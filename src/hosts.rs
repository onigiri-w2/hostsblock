use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};

pub const HOSTS_PATH: &str = "./hosts";

/// domainsを/etc/hostsに追記する。
/// 既存のドメインはスキップし、追記したドメインの一覧を返す。
pub fn append_domains(domains: &[String]) -> Result<Vec<String>, String> {
    append_domains_to(HOSTS_PATH, domains)
}

pub fn append_domains_to(path: &str, domains: &[String]) -> Result<Vec<String>, String> {
    let existing = read_existing_domains(path)?;

    // 入力内の重複除去（順序保持）と既存チェック
    let mut seen = HashSet::new();
    let mut to_add: Vec<&String> = Vec::new();
    for d in domains {
        if existing.contains(d.as_str()) {
            continue;
        }
        if seen.insert(d.as_str()) {
            to_add.push(d);
        }
    }

    if to_add.is_empty() {
        return Ok(vec![]);
    }

    let mut file = OpenOptions::new()
        .append(true)
        .open(path)
        .map_err(|e| format!("cannot open {}: {}", path, e))?;

    // 末尾に改行がない場合に備えて空行を挿入
    writeln!(file).map_err(io_err)?;
    for domain in &to_add {
        writeln!(file, "127.0.0.1 {}", domain).map_err(io_err)?;
        writeln!(file, "::1 {}", domain).map_err(io_err)?;
    }

    Ok(to_add.iter().map(|d| d.to_string()).collect())
}

fn read_existing_domains(path: &str) -> Result<HashSet<String>, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path, e))?;

    let mut domains = HashSet::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // 行形式: <ip> <domain> [domain...]
        // 先頭がIPアドレスなので skip(1) でドメイン部分だけ取得
        for part in line.split_whitespace().skip(1) {
            domains.insert(part.to_lowercase());
        }
    }
    Ok(domains)
}

fn io_err(e: io::Error) -> String {
    format!("write error: {}", e)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_temp_hosts(content: &str) -> tempfile::NamedTempFile {
        let mut f = tempfile::NamedTempFile::new().unwrap();
        write!(f, "{}", content).unwrap();
        f
    }

    #[test]
    fn appends_new_domains() {
        let f = make_temp_hosts("127.0.0.1 localhost\n");
        let path = f.path().to_str().unwrap();
        let added = append_domains_to(path, &["example.com".to_string()]).unwrap();
        assert_eq!(added, vec!["example.com"]);

        let content = fs::read_to_string(path).unwrap();
        assert!(content.contains("127.0.0.1 example.com"));
        assert!(content.contains("::1 example.com"));
    }

    #[test]
    fn skips_existing_domain() {
        let f = make_temp_hosts("127.0.0.1 example.com\n::1 example.com\n");
        let path = f.path().to_str().unwrap();
        let added = append_domains_to(path, &["example.com".to_string()]).unwrap();
        assert!(added.is_empty());
    }

    #[test]
    fn partial_existing_partial_new() {
        let f = make_temp_hosts("127.0.0.1 existing.com\n");
        let path = f.path().to_str().unwrap();
        let added =
            append_domains_to(path, &["existing.com".to_string(), "new.com".to_string()]).unwrap();
        assert_eq!(added, vec!["new.com"]);
    }

    #[test]
    fn deduplicates_within_input() {
        let f = make_temp_hosts("127.0.0.1 localhost\n");
        let path = f.path().to_str().unwrap();
        let added =
            append_domains_to(path, &["dup.com".to_string(), "dup.com".to_string()]).unwrap();
        assert_eq!(added.len(), 1);

        let content = fs::read_to_string(path).unwrap();
        // 1回だけ追記されているか確認
        assert_eq!(content.matches("127.0.0.1 dup.com").count(), 1);
    }

    #[test]
    fn case_insensitive_existing_check() {
        let f = make_temp_hosts("127.0.0.1 Example.Com\n");
        let path = f.path().to_str().unwrap();
        let added = append_domains_to(path, &["example.com".to_string()]).unwrap();
        assert!(added.is_empty());
    }
}
