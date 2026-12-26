//! The completion scripts and the man page `buffr` prints.
//!
//! They describe the whole command line a user types: the supervisor's own
//! flags, and the browser's, which it forwards to `buffr-app`.

use std::io::{
    self,
    Write,
};

use clap::builder::{
    Resettable,
    StyledStr,
};
use clap::{
    Command,
    CommandFactory,
};
use clap_complete::Shell;

use crate::Cli;

/// The command the completions and the man page describe.
fn documented_command() -> Command {
    let supervisor = Cli::command();
    let browser = buffr_cli::Cli::command();
    // `child_args` stands for the browser's arguments, listed in its place.
    let own = supervisor
        .get_arguments()
        .filter(|a| a.get_id() != "child_args")
        .cloned();
    // clap_complete offers hidden arguments too, so they are left out here.
    let forwarded = browser
        .get_arguments()
        .filter(|a| !a.is_hide_set())
        .map(|a| a.clone().help_heading("Browser options"));
    Command::new("buffr")
        .version(env!("CARGO_PKG_VERSION"))
        .about(Resettable::<StyledStr>::from(
            supervisor.get_about().cloned(),
        ))
        .long_about(Resettable::<StyledStr>::from(
            supervisor.get_long_about().cloned(),
        ))
        .args(own.chain(forwarded))
}

/// Write the completion script for `shell` to `out`.
pub fn write_completions(shell: Shell, out: &mut impl Write) -> io::Result<()> {
    // `generate` panics on a failed write, such as a closed pipe, so it
    // writes into a buffer.
    let mut script = Vec::new();
    clap_complete::generate(shell, &mut documented_command(), "buffr", &mut script);
    out.write_all(&script)
}

/// Write the roff man page `buffr.1` to `out`.
pub fn write_man(out: &mut impl Write) -> io::Result<()> {
    clap_mangen::Man::new(documented_command()).render(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Panics on two arguments of one name, such as a supervisor flag the
    /// browser also declares.
    #[test]
    fn documented_command_is_valid() {
        documented_command().debug_assert();
    }
}
