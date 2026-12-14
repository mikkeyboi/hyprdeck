//! `hyprdeck completions <fish|bash|zsh>`: command and subcommand completion
//! scripts generated from one table, so new commands only need a row here.

use anyhow::{Result, anyhow};

/// (command, description, subcommands)
const COMMANDS: &[(&str, &str, &[&str])] = &[
    (
        "update",
        "update system packages, plugins and hyprdeck",
        &[
            "--check",
            "--yes",
            "--skip-aur",
            "--channel",
            "--no-system",
            "--no-plugins",
            "--no-self",
        ],
    ),
    (
        "updates",
        "system update steps and settings",
        &["check", "json", "apply", "news", "self", "settings"],
    ),
    (
        "startup",
        "login applications and services",
        &["list", "enable", "disable"],
    ),
    (
        "display",
        "outputs and brightness",
        &["list", "rescue", "brightness"],
    ),
    (
        "gamescope",
        "nested Steam Big Picture session",
        &["plan", "launch", "autostart", "proton", "games"],
    ),
    (
        "proton",
        "compatibility tools (Proton, Wine runners)",
        &[
            "targets",
            "list",
            "providers",
            "releases",
            "install",
            "remove",
        ],
    ),
    (
        "games",
        "Steam games and their compatibility tool",
        &["list", "assign"],
    ),
    ("input", "keybinds and input devices", &["binds", "devices"]),
    (
        "audio",
        "outputs, streams and routing",
        &[
            "enable",
            "off",
            "toggle",
            "status",
            "default",
            "list-devices",
            "list-streams",
            "route",
            "unroute",
        ],
    ),
    (
        "bluetooth",
        "paired devices",
        &["list", "connect", "disconnect"],
    ),
    ("defaults", "default applications", &["list", "set"]),
    ("system", "diagnostics", &["diagnose", "resume-log"]),
    ("tweaks", "gamemode and other tweaks", &["gamemode"]),
    (
        "plugins",
        "hardware integrations",
        &[
            "list", "install", "enable", "disable", "state", "action", "check", "update",
        ],
    ),
    (
        "completions",
        "print a shell completion script",
        &["fish", "bash", "zsh"],
    ),
];

const FLAGS: &[&str] = &[
    "--help",
    "--version",
    "--page",
    "--background",
    "--minimized",
];

pub fn cli(args: &[String]) -> Option<Result<()>> {
    if args.first().map(String::as_str) != Some("completions") {
        return None;
    }
    Some(match args.get(1).map(String::as_str) {
        Some("fish") => {
            print!("{}", fish());
            Ok(())
        }
        Some("bash") => {
            print!("{}", bash());
            Ok(())
        }
        Some("zsh") => {
            print!("{}", zsh());
            Ok(())
        }
        _ => Err(anyhow!(
            "usage: hyprdeck completions <fish|bash|zsh>\n\n\
             fish: hyprdeck completions fish > ~/.config/fish/completions/hyprdeck.fish\n\
             bash: hyprdeck completions bash > ~/.local/share/bash-completion/completions/hyprdeck\n\
             zsh:  hyprdeck completions zsh > ~/.zfunc/_hyprdeck  (with ~/.zfunc on $fpath)"
        )),
    })
}

fn fish() -> String {
    let names: Vec<&str> = COMMANDS.iter().map(|c| c.0).collect();
    let mut out = String::from("complete -c hyprdeck -f\n");
    for (name, desc, _) in COMMANDS {
        out += &format!(
            "complete -c hyprdeck -n 'not __fish_seen_subcommand_from {}' -a {name} -d '{desc}'\n",
            names.join(" ")
        );
    }
    for (name, _, subs) in COMMANDS {
        out += &format!(
            "complete -c hyprdeck -n '__fish_seen_subcommand_from {name}' -a '{}'\n",
            subs.join(" ")
        );
    }
    for flag in FLAGS {
        out += &format!(
            "complete -c hyprdeck -n 'not __fish_seen_subcommand_from {}' -l {}\n",
            names.join(" "),
            flag.trim_start_matches("--")
        );
    }
    out
}

fn bash() -> String {
    let mut cases = String::new();
    for (name, _, subs) in COMMANDS {
        cases += &format!("        {name}) words='{}' ;;\n", subs.join(" "));
    }
    let names: Vec<&str> = COMMANDS.iter().map(|c| c.0).collect();
    format!(
        "_hyprdeck() {{
    local cur=\"${{COMP_WORDS[COMP_CWORD]}}\" words
    if [ \"$COMP_CWORD\" -eq 1 ]; then
        words='{} {}'
    else
        case \"${{COMP_WORDS[1]}}\" in
{cases}        *) words='' ;;
        esac
    fi
    COMPREPLY=($(compgen -W \"$words\" -- \"$cur\"))
}}
complete -F _hyprdeck hyprdeck
",
        names.join(" "),
        FLAGS.join(" ")
    )
}

fn zsh() -> String {
    let mut cases = String::new();
    for (name, _, subs) in COMMANDS {
        cases += &format!("    {name}) compadd -- {} ;;\n", subs.join(" "));
    }
    let described: Vec<String> = COMMANDS
        .iter()
        .map(|(n, d, _)| format!("'{n}:{d}'"))
        .collect();
    format!(
        "#compdef hyprdeck
if (( CURRENT == 2 )); then
  local -a cmds=({})
  _describe command cmds
  compadd -- {}
  return
fi
case $words[2] in
{cases}esac
",
        described.join(" "),
        FLAGS.join(" ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_is_in_every_script() {
        let (f, b, z) = (fish(), bash(), zsh());
        for (name, _, subs) in COMMANDS {
            assert!(f.contains(&format!("-a {name} ")), "{name}");
            assert!(b.contains(&format!("{name})")), "{name}");
            assert!(z.contains(&format!("'{name}:")), "{name}");
            for sub in *subs {
                assert!(
                    f.contains(sub) && b.contains(sub) && z.contains(sub),
                    "{sub}"
                );
            }
        }
    }

    #[test]
    fn descriptions_need_no_quoting() {
        for (_, desc, _) in COMMANDS {
            assert!(!desc.contains('\'') && !desc.contains(':'), "{desc}");
        }
    }
}
