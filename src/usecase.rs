use anyhow::Result;
use crate::infra::HostsFile;
use crate::model::Domain;

pub fn block_domains(targets: &[&str], hosts: &HostsFile) -> Result<Vec<String>> {
    let mut domains = Vec::new();
    for target in targets {
        domains.push(target.parse::<Domain>()?);
    }
    hosts.append(&domains)
}
