//! Terminal front end for the Compatibility tools and Games pages: the same
//! detection, verified install/remove and previewed Steam assignment engines,
//! with confirmation prompts in place of dialogs.

use std::io::Write as _;
use std::sync::atomic::AtomicBool;

use anyhow::{Context, Result, bail, ensure};

use crate::proton::{self, InstallOptions, Release, Target};
use crate::{proton_repair, steam, steam_assign};

pub const PROTON_USAGE: &str = "\
usage: hyprdeck proton targets
       hyprdeck proton list [--target ID]
       hyprdeck proton providers
       hyprdeck proton releases <provider> [--target ID] [--all]
       hyprdeck proton install <provider> [VERSION|latest] [--target ID] [--repair-parser] [--yes]
       hyprdeck proton remove <tool> [--target ID] [--yes]

<tool> is a tool's internal name or display name from `proton list`. Installs never
overwrite or reassign anything; removal refuses tools that games still use and needs
Steam and Wine stopped.";

pub const GAMES_USAGE: &str = "\
usage: hyprdeck games list [--target ID]
       hyprdeck games assign <tool|default> <appid>... [--target ID] [--yes]

`assign` previews the exact Steam config edits, backs up the originals and needs
Steam and Wine fully stopped. `default` removes per-game overrides.";

/// Flags shared by the subcommands, pulled out of the positional arguments.
#[derive(Default)]
struct Flags<'a> {
    target: Option<&'a str>,
    yes: bool,
    all: bool,
    repair: bool,
    positional: Vec<&'a str>,
}

fn flags<'a>(args: &[&'a str], usage: &str) -> Result<Flags<'a>> {
    let mut f = Flags::default();
    let mut it = args.iter();
    while let Some(&a) = it.next() {
        match a {
            "--target" => f.target = Some(it.next().copied().context("--target needs an ID")?),
            "--yes" | "-y" => f.yes = true,
            "--all" => f.all = true,
            "--repair-parser" => f.repair = true,
            "-h" | "--help" => {
                println!("{usage}");
                std::process::exit(0);
            }
            _ if a.starts_with('-') => bail!("unknown option {a:?}\n\n{usage}"),
            _ => f.positional.push(a),
        }
    }
    Ok(f)
}

/// Ask on the terminal; anything but y/yes (including EOF) is "no".
fn ask(prompt: &str) -> bool {
    print!("{prompt} [y/N] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).is_ok()
        && matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

fn target(id: Option<&str>, steam_only: bool) -> Result<Target> {
    let targets = proton::targets()?;
    match id {
        Some(id) => targets
            .into_iter()
            .find(|t| t.id == id)
            .with_context(|| format!("no target {id:?}; see `hyprdeck proton targets`")),
        None => targets
            .into_iter()
            .find(|t| t.kind == proton::TargetKind::Steam || !steam_only)
            .context(
                "no Steam installation detected; pass --target (see `hyprdeck proton targets`)",
            ),
    }
}

fn size(bytes: u64) -> String {
    match bytes {
        0 => "size unknown".into(),
        b if b >= 1 << 30 => format!("{:.1} GiB", b as f64 / f64::from(1u32 << 30)),
        b => format!("{:.0} MiB", b as f64 / f64::from(1u32 << 20)),
    }
}

fn date(published: &str) -> &str {
    published.get(..10).unwrap_or(published)
}

pub fn proton_cli(args: &[&str]) -> Result<()> {
    let Some((&command, rest)) = args.split_first() else {
        bail!(PROTON_USAGE);
    };
    let f = flags(rest, PROTON_USAGE)?;
    match (command, f.positional.as_slice()) {
        ("targets", []) => {
            for t in proton::targets()? {
                println!(
                    "{:<24} {:<8} {}",
                    t.id,
                    format!("{:?}", t.kind),
                    t.root.display()
                );
            }
            Ok(())
        }
        ("providers", []) => {
            for p in proton::providers() {
                let kinds: Vec<String> = p.targets.iter().map(|k| format!("{k:?}")).collect();
                println!("{:<20} {} ({})", p.id, p.name, kinds.join(", "));
                println!("{:<20} {}", "", p.description);
            }
            Ok(())
        }
        ("list", []) => {
            let target = target(f.target, false)?;
            println!("{} — {}", target.name, target.root.display());
            let tools = proton::installed(&target)?;
            if tools.is_empty() {
                println!("  no compatibility tools installed");
            }
            let width = tools.iter().map(|t| t.name.len()).max().unwrap_or(0);
            for tool in tools {
                let managed = if tool.managed {
                    "  (installed by hyprdeck)"
                } else {
                    ""
                };
                let label = if tool.display_name == tool.name {
                    String::new()
                } else {
                    tool.display_name
                };
                println!("  {:<width$}  {label}{managed}", tool.name);
            }
            Ok(())
        }
        ("releases", [provider]) => {
            let target = target(f.target, false)?;
            let releases = proton::releases(provider, &target)?;
            let shown = if f.all { releases.len() } else { 10 };
            for r in releases.iter().take(shown) {
                print_release(r);
            }
            if releases.len() > shown {
                println!("… {} more (--all)", releases.len() - shown);
            }
            Ok(())
        }
        ("install", [provider, rest @ ..]) if rest.len() <= 1 => {
            install(provider, rest.first().copied(), &f)
        }
        ("remove", [tool]) => remove(tool, &f),
        _ => bail!(PROTON_USAGE),
    }
}

fn print_release(r: &Release) {
    let pre = if r.prerelease { " prerelease" } else { "" };
    let how = match (&r.artifact, r.steam_app) {
        (Some(a), _) => size(a.size),
        (None, Some(app)) => format!("via Steam (app {app})"),
        (None, None) => "not installable here".into(),
    };
    println!("{:<28} {}{pre}  {how}", r.version, date(&r.published));
    if r.artifact.is_none() && !r.availability.is_empty() {
        println!("{:<28} {}", "", r.availability);
    }
}

fn install(provider: &str, version: Option<&str>, f: &Flags) -> Result<()> {
    let target = target(f.target, false)?;
    let releases = proton::releases(provider, &target)?;
    let release = match version {
        None | Some("latest") => releases
            .iter()
            .find(|r| !r.prerelease && (r.artifact.is_some() || r.steam_app.is_some()))
            .context("no installable stable release found; pick one from `proton releases`")?,
        Some(v) => releases
            .iter()
            .find(|r| r.version == v || r.id.rsplit_once(':').is_some_and(|(_, tag)| tag == v))
            .with_context(|| {
                format!("no release {v:?}; see `hyprdeck proton releases {provider}`")
            })?,
    };
    if let (None, Some(app)) = (&release.artifact, release.steam_app) {
        println!(
            "{} is installed by Steam (app {app}); opening Steam…",
            release.version
        );
        return proton::steam_install(&target, app);
    }
    let artifact = release.artifact.as_ref().with_context(|| {
        format!(
            "{} can't be installed: {}",
            release.version, release.availability
        )
    })?;
    let options = InstallOptions {
        repair_prefix_parser: f.repair,
    };
    println!("Install {} into {}", release.version, target.name);
    println!("  Publisher asset: {}", artifact.name);
    println!("  Download size:   {}", size(artifact.size));
    println!("  Destination:     {}", target.root.display());
    println!(
        "Compatibility tools are executable software from the selected upstream publisher. \
         Existing versions are not overwritten and no games are reassigned."
    );
    if options.repair_prefix_parser {
        println!("\nParser repair requested:\n{}", proton_repair::WARNING);
    }
    if !f.yes && !ask("Download and install?") {
        bail!("cancelled");
    }
    let mut last = String::new();
    let tool = proton::install(
        &target,
        release,
        &options,
        &AtomicBool::new(false),
        &mut |p| {
            if p.message != last {
                match p.fraction {
                    Some(fr) => println!("==> {} ({:.0}%)", p.message, fr * 100.0),
                    None => println!("==> {}", p.message),
                }
                last = p.message;
            }
        },
    )?;
    println!(
        "Installed {} as {} at {}. Restart the launcher to see it.",
        release.version,
        tool.name,
        tool.path.display()
    );
    Ok(())
}

fn remove(name: &str, f: &Flags) -> Result<()> {
    let target = target(f.target, false)?;
    let tool = proton::installed(&target)?
        .into_iter()
        .find(|t| t.name == name || t.display_name == name)
        .with_context(|| {
            format!(
                "no tool {name:?} in {}; see `hyprdeck proton list`",
                target.name
            )
        })?;
    let caps = proton::capabilities(&target, &tool)?;
    ensure!(
        caps.removable,
        "{} can't be removed: {}",
        tool.display_name,
        caps.reason
    );
    println!("Remove {} ({})", tool.display_name, tool.path.display());
    if !f.yes && !ask("Remove this compatibility tool?") {
        bail!("cancelled");
    }
    proton::remove(&target, &tool)?;
    println!("Removed {}.", tool.display_name);
    Ok(())
}

pub fn games_cli(args: &[&str]) -> Result<()> {
    let Some((&command, rest)) = args.split_first() else {
        bail!(GAMES_USAGE);
    };
    let f = flags(rest, GAMES_USAGE)?;
    match (command, f.positional.as_slice()) {
        ("list", []) => {
            let target = target(f.target, true)?;
            let inventory = steam::inventory(std::slice::from_ref(&target))?;
            for w in &inventory.warnings {
                eprintln!("Note: {w}");
            }
            let mut games = inventory.games;
            games.sort_by_key(|g| g.name.to_lowercase());
            let width = games
                .iter()
                .map(|g| g.name.chars().count())
                .max()
                .unwrap_or(0);
            for g in games {
                let tool = match &g.tool {
                    Some(tool) => format!("{tool} ({})", g.assignment),
                    None => g.assignment,
                };
                println!("{:>8}  {:<width$}  {tool}", g.app_id, g.name);
            }
            Ok(())
        }
        ("assign", [tool, apps @ ..]) if !apps.is_empty() => assign(tool, apps, &f),
        _ => bail!(GAMES_USAGE),
    }
}

fn assign(tool: &str, apps: &[&str], f: &Flags) -> Result<()> {
    let target = target(f.target, true)?;
    let tool = if tool == "default" {
        None
    } else {
        let installed = proton::installed(&target)?;
        let steam = steam::inventory(std::slice::from_ref(&target))?.steam_tools;
        Some(
            installed
                .iter()
                .map(|t| (&t.name, &t.display_name))
                .chain(steam.iter().map(|t| (&t.internal_name, &t.name)))
                .find(|(id, label)| *id == tool || *label == tool)
                .map(|(id, _)| id.clone())
                .with_context(|| {
                    format!("no installed tool {tool:?}; see `hyprdeck proton list`")
                })?,
        )
    };
    let changes = apps
        .iter()
        .map(|a| {
            Ok(steam_assign::Change {
                app_id: a
                    .parse()
                    .with_context(|| format!("{a:?} is not a Steam app id"))?,
                tool: tool.clone(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let plan = steam_assign::plan(&target, &changes)?;
    if plan.files.is_empty() {
        println!("Selected assignments already match. Nothing was changed.");
        return Ok(());
    }
    let names = steam::inventory(std::slice::from_ref(&target))
        .map(|i| i.games)
        .unwrap_or_default();
    println!("Steam installation: {}", plan.steam_root.display());
    for c in &plan.changes {
        let name = names
            .iter()
            .find(|g| g.app_id == c.app_id)
            .map_or("Uninstalled Steam app", |g| g.name.as_str());
        println!(
            "  {name} ({}) → {}",
            c.app_id,
            c.tool.as_deref().unwrap_or("automatic/configured default")
        );
    }
    println!("Configuration files:");
    for file in &plan.files {
        println!("  {}", file.display());
    }
    println!(
        "Complete originals are backed up. Steam and Wine must be fully stopped. \
         Prefixes, saves, launch options and the global default are not edited."
    );
    if !f.yes && !ask("Apply these assignments?") {
        bail!("cancelled");
    }
    let outcome = steam_assign::apply(&plan)?;
    println!(
        "Updated {} game assignment(s). Backups:",
        outcome.changed_games
    );
    for b in outcome.backups {
        println!("  {}", b.display());
    }
    Ok(())
}
