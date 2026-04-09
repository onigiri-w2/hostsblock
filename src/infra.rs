use anyhow::{Context, Result};
use crate::model::Domain;
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;

pub struct HostsFile {
    path: &'static str,
}

impl HostsFile {
    pub fn new(path: &'static str) -> Self {
        HostsFile { path }
    }

    pub fn append(&self, domains: &[Domain]) -> Result<Vec<String>> {
        let existing = self.read_existing_domains()?;

        let mut seen = HashSet::new();
        let mut to_add: Vec<&Domain> = Vec::new();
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
            .open(self.path)
            .with_context(|| format!("cannot open {}", self.path))?;

        writeln!(file).context("write error")?;
        for domain in &to_add {
            writeln!(file, "127.0.0.1 {}", domain).context("write error")?;
            writeln!(file, "::1 {}", domain).context("write error")?;
        }

        Ok(to_add.iter().map(|d| d.to_string()).collect())
    }

    fn read_existing_domains(&self) -> Result<HashSet<String>> {
        let content = fs::read_to_string(self.path)
            .with_context(|| format!("cannot read {}", self.path))?;

        let mut domains = HashSet::new();
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            for part in line.split_whitespace().skip(1) {
                domains.insert(part.to_lowercase());
            }
        }
        Ok(domains)
    }
}

pub const HOSTS_PATH: &str = "/etc/hosts";
