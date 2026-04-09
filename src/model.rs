use anyhow::{Result, bail, anyhow};

pub struct Domain(String);

impl Domain {
    pub fn new(value: &str) -> Result<Self> {
        if value.chars().any(|c| c.is_control()) {
            bail!("invalid input: control characters are not allowed");
        }

        let value = value.trim();
        if value.is_empty() {
            bail!("invalid input: empty string");
        }
        if value.contains(' ') {
            bail!("invalid input '{}': spaces are not allowed", value);
        }

        let value = value.trim_end_matches('.').to_lowercase();

        Self::validate(&value)?;
        Ok(Domain(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn validate(value: &str) -> Result<()> {
        if value.len() > 253 {
            bail!("invalid domain '{}': too long", value);
        }

        if !value.contains('.') {
            bail!("invalid domain '{}': must contain at least one dot", value);
        }

        for label in value.split('.') {
            if label.is_empty() {
                bail!("invalid domain '{}': empty label", value);
            }
            if label.len() > 63 {
                bail!("invalid domain '{}': label '{}' exceeds 63 characters", value, label);
            }
            if label.starts_with('-') || label.ends_with('-') {
                bail!("invalid domain '{}': label '{}' must not start or end with a hyphen", value, label);
            }
            if !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                bail!("invalid domain '{}': label '{}' contains invalid characters", value, label);
            }
        }

        Ok(())
    }
}

impl std::str::FromStr for Domain {
    type Err = anyhow::Error;

    fn from_str(input: &str) -> Result<Self> {
        if input.contains("://") {
            let parsed = url::Url::parse(input)
                .map_err(|e| anyhow!("invalid URL '{}': {}", input, e))?;
            let host = parsed
                .host_str()
                .ok_or_else(|| anyhow!("no host in URL: {}", input))?;
            Self::new(host)
        } else {
            Self::new(input)
        }
    }
}

impl std::fmt::Display for Domain {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
