use clap::CommandFactory;
use clap_complete::{generate, Shell};
use std::io::Write;

use crate::cli;

pub fn generate_completion_file(shell: Shell) -> std::io::Result<()> {
    let mut cmd = cli::Opt::command();
    let bin_name = cmd.get_bin_name().unwrap_or(cmd.get_name()).to_string();
    let mut buf = Vec::<u8>::new();
    generate(shell, &mut cmd, bin_name, &mut buf);
    std::io::Write::write_all(&mut std::io::stdout(), &buf).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    std::io::stdout().flush().map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    Ok(())
}
