mod infra;
mod model;
mod usecase;

use std::process;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: hostsblock <domain|url> [domain|url ...]");
        eprintln!("Example: hostsblock youtube.com https://twitter.com/foo");
        process::exit(1);
    }

    let hosts = infra::HostsFile::new(infra::HOSTS_PATH);
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    match usecase::block_domains(&args, &hosts) {
        Ok(added) if added.is_empty() => {
            println!("All specified domains already exist in /etc/hosts. Nothing to do.");
        }
        Ok(added) => {
            for d in &added {
                println!("Blocked: {}", d);
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    }
}
