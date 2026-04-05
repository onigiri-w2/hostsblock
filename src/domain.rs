/// URLまたはドメイン文字列からドメインを抽出・検証する

pub fn parse_input(input: &str) -> Result<String, String> {
    if input.chars().any(|c| c.is_control()) {
        return Err(format!("invalid input: control characters are not allowed"));
    }

    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("invalid input: empty string".to_string());
    }
    if trimmed.contains(' ') {
        return Err(format!("invalid input '{}': spaces are not allowed", trimmed));
    }

    let raw = if trimmed.contains("://") {
        extract_host_from_url(trimmed)?
    } else {
        trimmed.to_string()
    };

    // FQDN末尾のドット除去、小文字正規化
    let domain = raw.trim_end_matches('.').to_lowercase();

    validate_domain(&domain)?;
    Ok(domain)
}

fn extract_host_from_url(url_str: &str) -> Result<String, String> {
    let parsed = url::Url::parse(url_str)
        .map_err(|e| format!("invalid URL '{}': {}", url_str, e))?;
    parsed
        .host_str()
        .map(|h| h.to_string())
        .ok_or_else(|| format!("no host in URL: {}", url_str))
}

fn validate_domain(domain: &str) -> Result<(), String> {
    if domain.len() > 253 {
        return Err(format!("invalid domain '{}': too long", domain));
    }

    if !domain.contains('.') {
        return Err(format!(
            "invalid domain '{}': must contain at least one dot",
            domain
        ));
    }

    for label in domain.split('.') {
        if label.is_empty() {
            return Err(format!("invalid domain '{}': empty label", domain));
        }
        if label.len() > 63 {
            return Err(format!(
                "invalid domain '{}': label '{}' exceeds 63 characters",
                domain, label
            ));
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err(format!(
                "invalid domain '{}': label '{}' must not start or end with a hyphen",
                domain, label
            ));
        }
        if !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(format!(
                "invalid domain '{}': label '{}' contains invalid characters",
                domain, label
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_domain() {
        assert_eq!(parse_input("youtube.com").unwrap(), "youtube.com");
    }

    #[test]
    fn url_with_path_and_query() {
        assert_eq!(
            parse_input("https://youtube.com/watch?v=xxx").unwrap(),
            "youtube.com"
        );
    }

    #[test]
    fn url_with_subdomain() {
        assert_eq!(
            parse_input("https://www.example.co.jp/path").unwrap(),
            "www.example.co.jp"
        );
    }

    #[test]
    fn uppercase_normalized_to_lowercase() {
        assert_eq!(parse_input("YouTube.Com").unwrap(), "youtube.com");
    }

    #[test]
    fn fqdn_trailing_dot_stripped() {
        assert_eq!(parse_input("example.com.").unwrap(), "example.com");
    }

    #[test]
    fn error_on_space() {
        assert!(parse_input("not a domain").is_err());
    }

    #[test]
    fn error_on_newline() {
        assert!(parse_input("example.com\nevil.com").is_err());
    }

    #[test]
    fn error_on_no_dot() {
        assert!(parse_input("localhost").is_err());
    }

    #[test]
    fn error_on_empty_label() {
        assert!(parse_input("example..com").is_err());
    }

    #[test]
    fn error_on_leading_hyphen_in_label() {
        assert!(parse_input("-example.com").is_err());
    }

    #[test]
    fn error_on_trailing_hyphen_in_label() {
        assert!(parse_input("example-.com").is_err());
    }

    #[test]
    fn error_on_invalid_chars() {
        assert!(parse_input("exämple.com").is_err());
    }

    #[test]
    fn error_on_empty_string() {
        assert!(parse_input("").is_err());
        assert!(parse_input("   ").is_err());
    }

    #[test]
    fn error_on_url_without_host() {
        assert!(parse_input("file:///etc/hosts").is_err());
    }
}
