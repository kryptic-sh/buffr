//! Integration tests: `--completions` and `--man` print and exit without
//! starting the browser.

use std::process::{
    Command,
    Output,
};

use clap::CommandFactory;

mod common;
use common::supervisor_bin;

/// Run `buffr` with a child override that names no file, so an invocation
/// that reaches the browser lookup fails.
fn buffr(args: &[&str]) -> Output {
    Command::new(supervisor_bin())
        .env("BUFFR_CHILD_BIN", "/definitely/not/a/real/binary")
        .args(args)
        .output()
        .expect("failed to run buffr")
}

/// The stdout of a run that must succeed.
fn printed(args: &[&str]) -> String {
    let out = buffr(args);
    assert!(
        out.status.success(),
        "{args:?}: {}; stderr: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("UTF-8 output")
}

/// The long flags the completions and the man page must offer: the
/// supervisor's, then every one of the browser's that its `--help` shows.
fn long_flags() -> Vec<String> {
    let browser = buffr_cli::Cli::command();
    let forwarded = browser
        .get_arguments()
        .filter(|a| !a.is_hide_set())
        .filter_map(|a| a.get_long());
    [
        "heartbeat-timeout",
        "heartbeat-disable",
        "completions",
        "man",
    ]
    .into_iter()
    .chain(forwarded)
    .map(str::to_owned)
    .collect()
}

#[test]
fn completions_offer_every_flag_for_every_shell() {
    let flags = long_flags();
    assert!(flags.iter().any(|f| f == "private"), "{flags:?}");
    for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
        let script = printed(&["--completions", shell]);
        // fish writes a long flag as `-l name`.
        let written = |flag: &str| match shell {
            "fish" => format!("-l {flag} "),
            _ => format!("--{flag}"),
        };
        for flag in &flags {
            assert!(script.contains(&written(flag)), "{shell} lacks --{flag}");
        }
        assert!(
            !script.contains(&written("smoke-test")),
            "{shell} offers the hidden --smoke-test"
        );
    }
}

#[test]
fn man_prints_the_roff_page() {
    let page = printed(&["--man"]);
    assert!(page.starts_with(".ie "), "got: {page:?}");
    assert!(page.contains("\n.TH buffr 1 "), "got: {page:?}");
    assert!(!page.contains('\u{2588}'), "the banner is in the page");
    for flag in long_flags() {
        // roff escapes every hyphen.
        let written = format!("--{flag}").replace('-', r"\-");
        assert!(page.contains(&written), "the page lacks --{flag}");
    }
}

#[test]
fn completions_and_man_refuse_other_arguments() {
    for args in [
        &["--completions", "bash", "--man"][..],
        &["--man", "--heartbeat-disable"],
        &["--man", "--private"],
        &["--completions", "zsh", "https://example.com"],
    ] {
        let out = buffr(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", out.status);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("cannot be used with"), "{args:?}: {stderr}");
    }
}
