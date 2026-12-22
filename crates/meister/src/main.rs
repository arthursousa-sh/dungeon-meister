use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::{Parser, Subcommand};
use meister_dice::{DiceExpr, DiceRng, RollMode, Seed, Stream};

/// Dungeon Meister: a 5E compatible solo engine where code resolves every rule.
#[derive(Debug, Parser)]
#[command(name = "meister", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Roll a dice expression such as 2d6+3.
    Roll {
        /// Dice expression, for example 1d20+5 or "2d6 + 4".
        expr: DiceExpr,
        /// Seed for a reproducible roll; one is chosen and printed when omitted.
        #[arg(long)]
        seed: Option<u64>,
        /// Roll the d20 with advantage.
        #[arg(long, conflicts_with = "dis")]
        adv: bool,
        /// Roll the d20 with disadvantage.
        #[arg(long)]
        dis: bool,
    },
}

fn main() -> ExitCode {
    let Command::Roll {
        expr,
        seed,
        adv,
        dis,
    } = Cli::parse().command;
    // Any value works as a seed; it is printed, so the roll can be repeated with --seed.
    let seed = seed.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos() as u64)
    });
    let mode = match (adv, dis) {
        (true, _) => RollMode::Advantage,
        (_, true) => RollMode::Disadvantage,
        _ => RollMode::Normal,
    };
    let mut rng = DiceRng::new(Seed(seed));
    match expr.roll(rng.stream(Stream::Rules), mode) {
        Ok(roll) => {
            println!("seed: {seed}\n{roll}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn reports_the_package_version() {
        let mut cmd = Cli::command();
        cmd.build();
        assert_eq!(cmd.render_version(), "meister 2.0.0-dev\n");
    }
}
