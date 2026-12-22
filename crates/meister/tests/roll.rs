use std::process::{Command, Output};

fn meister(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_meister"))
        .args(args)
        .output()
        .expect("meister runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn same_seed_same_output() {
    let first = meister(&["roll", "2d6+3", "--seed", "7"]);
    let second = meister(&["roll", "2d6+3", "--seed", "7"]);
    assert!(first.status.success());
    assert_eq!(stdout(&first), stdout(&second));
    assert!(stdout(&first).starts_with("seed: 7\n2d6+3: ["));
}

#[test]
fn printed_seed_reproduces_roll() {
    let first = stdout(&meister(&["roll", "4d6"]));
    let (seed_line, roll_line) = first.split_once('\n').unwrap();
    let seed = seed_line.strip_prefix("seed: ").unwrap();
    let again = stdout(&meister(&["roll", "4d6", "--seed", seed]));
    assert_eq!(again.lines().nth(1), Some(roll_line.trim_end()));
}

#[test]
fn advantage_flag() {
    let output = meister(&["roll", "1d20+5", "--seed", "7", "--adv"]);
    assert!(output.status.success());
    let roll_line = stdout(&output).lines().nth(1).unwrap().to_owned();
    assert!(
        roll_line.starts_with("1d20+5 with advantage: ["),
        "{roll_line}"
    );
}

#[test]
fn disadvantage_flag() {
    let output = meister(&["roll", "1d20+5", "--seed", "7", "--dis"]);
    assert!(output.status.success());
    let roll_line = stdout(&output).lines().nth(1).unwrap().to_owned();
    assert!(
        roll_line.starts_with("1d20+5 with disadvantage: ["),
        "{roll_line}"
    );
}

#[test]
fn invalid_expression_fails() {
    let output = meister(&["roll", "2d6x"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("invalid term"));
}

#[test]
fn mode_needs_d20_fails() {
    let output = meister(&["roll", "2d6", "--adv"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("error: advantage and disadvantage need exactly one d20"));
}

#[test]
fn adv_and_dis_conflict() {
    let output = meister(&["roll", "1d20", "--adv", "--dis"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn no_subcommand_shows_help() {
    let output = meister(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("Usage:"));
}

#[test]
fn version_flag_still_works() {
    let output = meister(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "meister 2.0.0-dev\n");
}
