//! `hyprdeck update`: everything the Updates page and the plugin manager
//! update, in one terminal run — system packages (repo + AUR, with the same
//! review, news and PKGBUILD scan), installed plugins, then hyprdeck itself
//! last because it may replace the running binary.

use std::io::Write as _;

use anyhow::{Result, bail};

pub const USAGE: &str = "\
usage: hyprdeck update [--check] [--yes] [--skip-aur] [--channel stable|nightly]
                       [--no-system] [--no-plugins] [--no-self]

  --check       only report what is pending; exits 10 when something can be updated
  --yes         don't ask (AUR packages with scan warnings are still skipped)
  --skip-aur    leave AUR packages alone
  --channel     AppImage channel for hyprdeck's own update (default: Updates settings)
  --no-system / --no-plugins / --no-self   skip that part";

/// Same status as `hyprdeck updates self check` when something is available.
const EXIT_UPDATE_AVAILABLE: i32 = 10;

#[derive(Default)]
struct Opts {
    check: bool,
    yes: bool,
    skip_aur: bool,
    channel: Option<String>,
    system: bool,
    plugins: bool,
    hyprdeck: bool,
}

fn parse(args: &[String]) -> Result<Opts> {
    let mut o = Opts {
        system: true,
        plugins: true,
        hyprdeck: true,
        ..Opts::default()
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--check" | "-n" => o.check = true,
            "--yes" | "-y" => o.yes = true,
            "--skip-aur" => o.skip_aur = true,
            "--no-system" => o.system = false,
            "--no-plugins" => o.plugins = false,
            "--no-self" => o.hyprdeck = false,
            "--channel" => match it.next() {
                Some(c) => o.channel = Some(c.clone()),
                None => bail!(USAGE),
            },
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            _ => bail!("unknown option {a:?}\n\n{USAGE}"),
        }
    }
    Ok(o)
}

fn ask(prompt: &str) -> bool {
    print!("{prompt} [y/N] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).is_ok()
        && matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

fn heading(title: &str) {
    println!("\n:: {title}");
}

pub fn cli(args: &[String]) -> Option<Result<()>> {
    if args.first().map(String::as_str) != Some("update") {
        return None;
    }
    Some(parse(&args[1..]).and_then(|o| if o.check { check(&o) } else { run(&o) }))
}

fn check(o: &Opts) -> Result<()> {
    let (mut pending, mut failed) = (false, false);
    if o.system {
        heading("System packages");
        let (count, error) = hd_updates::system_status();
        match (count, error) {
            (_, Some(e)) => {
                println!("check incomplete: {e}");
                failed = true;
            }
            (0, None) => println!("up to date"),
            (n, None) => println!("{n} update(s) pending (details: hyprdeck updates check)"),
        }
        pending |= count > 0;
    }
    if o.plugins {
        heading("Plugins");
        let (updates, errors) = hd_plugins::pending_updates();
        for e in &errors {
            println!("check failed: {e}");
        }
        failed |= !errors.is_empty();
        if updates.is_empty() && errors.is_empty() {
            println!("up to date");
        }
        for p in &updates {
            println!("{} {} → {}", p.id, p.installed, p.available);
        }
        pending |= !updates.is_empty();
    }
    if o.hyprdeck {
        heading("Hyprdeck");
        match hd_updates::self_status(o.channel.as_deref()) {
            Ok(s) => {
                println!("{}", s.line);
                pending |= s.available;
            }
            Err(e) => {
                println!("check failed: {e:#}");
                failed = true;
            }
        }
    }
    if pending {
        println!("\nRun `hyprdeck update` to install.");
        let _ = std::io::stdout().flush();
        std::process::exit(EXIT_UPDATE_AVAILABLE);
    }
    if failed {
        bail!("some checks failed");
    }
    println!("\nEverything is up to date.");
    Ok(())
}

fn run(o: &Opts) -> Result<()> {
    let mut failures: Vec<String> = Vec::new();
    if o.system {
        heading("System packages");
        if let Err(e) = hd_updates::system_update(o.yes, o.skip_aur) {
            // Declining the system review shouldn't silently continue with the rest.
            if format!("{e}").starts_with("cancelled") {
                return Err(e);
            }
            failures.push(format!("system: {e:#}"));
        }
    }
    if o.plugins {
        heading("Plugins");
        let (updates, errors) = hd_plugins::pending_updates();
        failures.extend(errors.into_iter().map(|e| format!("plugin check: {e}")));
        if updates.is_empty() {
            println!("All plugins are up to date.");
        }
        for p in updates {
            let prompt = format!("Update plugin {} {} → {}?", p.id, p.installed, p.available);
            if !o.yes && !ask(&prompt) {
                println!("Skipped {}", p.id);
                continue;
            }
            match hd_plugins::update(&p.id) {
                Ok(v) => println!("Updated {} to {v}; activation preserved.", p.id),
                Err(e) => failures.push(format!("plugin {}: {e:#}", p.id)),
            }
        }
    }
    if o.hyprdeck {
        heading("Hyprdeck");
        match hd_updates::self_status(o.channel.as_deref()) {
            Ok(s) if !s.available => println!("{}", s.line),
            Ok(s) => {
                println!("{}", s.line);
                if o.yes || ask("Install it now?") {
                    if let Err(e) = hd_updates::self_update(o.channel.as_deref()) {
                        failures.push(format!("hyprdeck: {e:#}"));
                    }
                } else {
                    println!("Skipped hyprdeck");
                }
            }
            Err(e) => failures.push(format!("hyprdeck check: {e:#}")),
        }
    }
    if failures.is_empty() {
        println!("\nDone.");
        return Ok(());
    }
    println!();
    for f in &failures {
        eprintln!("✗ {f}");
    }
    bail!("{} part(s) of the update failed", failures.len())
}
