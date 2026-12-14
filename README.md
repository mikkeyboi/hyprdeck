# Hyprdeck

A control center for [Hyprland](https://hypr.land) desktops. Manage startup apps, displays, input and
keybinds, audio, Bluetooth, default apps, package updates, and sleep/wake recovery in one GTK4/libadwaita
app. It lives in your tray from login.

Hyprdeck reads your **Lua** Hyprland config (Hyprland 0.56+). It evaluates it against a recording mock
of the `hl` API, so every bind, rule and option shows the file and line it comes from, even when built
from variables, loops and `require`s. Your own changes go to one generated file, `hyprdeck.lua`, which
loads last. Your hand-written config is never rewritten behind your back.

<p align="center">
  <img src="docs/screenshots/displays.png" width="49%" alt="Displays page">
  <img src="docs/screenshots/keybinds.png" width="49%" alt="Keybinds page">
  <img src="docs/screenshots/audio.png" width="49%" alt="Audio page">
  <img src="docs/screenshots/sleep.png" width="49%" alt="Sleep &amp; Wake page">
</p>

## Features

| Page | What it does |
| --- | --- |
| **Startup Apps** | XDG autostart entries, systemd user services and `hl.on("hyprland.start")` commands in one list. Enable/disable for the next login, start/stop/restart now, view logs, add apps, and delete entries you own (with a preview of every file removed). |
| **Displays** | Drag-to-arrange layout. Resolution, refresh rate, scale (only values Hyprland accepts), rotation, VRR, mirroring, color management and HDR (SDR brightness/saturation/luminance, EOTF, bit depth, ICC). Changes apply behind a 15 s keep-or-revert countdown. Brightness, contrast and input source over DDC/CI via `ddcutil`. |
| **Gaming** | Native Wayland Gamescope + Steam Big Picture, display-derived HDR/VRR, live session status and input controls. Nested **Performance overlay** keeps a real MangoApp preview visible beside searchable settings. **Compatibility tools** discovers launchers, browses/downloads Proton releases, shows saved Steam game/tool associations and provides reversible prefix backup/reset/restore. |
| **Input Devices** | Keyboard layouts, options and repeat; pointer, focus and touchpad behaviour; cursor; overrides per physical device. Every value shows where it comes from: config file:line, hyprdeck, or default. |
| **Keybinds** | Every effective bind in readable form, grouped and searchable. Add, edit, disable and restore binds. Record key combos (even ones Hyprland already grabs). Pick an app, a shell action, a window/workspace action or any dispatcher. Warns before replacing an existing bind. |
| **Audio** | Play through several outputs at once (a PipeWire combine sink) and route specific apps to specific outputs. Includes volumes, default output, a "what's playing where" overview, and a tray submenu. |
| **Bluetooth** | Scan, pair (PIN/passkey dialogs), trust, connect, rename, block and forget devices, with battery levels. Tray submenu. |
| **Default Apps** | Default browser, mail, files, editor, image/video/music players, documents, archives and terminal (`xdg-terminal-exec`). Detects and fixes "mixed" handlers. Can sync Hyprland launcher variables such as `$BROWSER`. Advanced per-MIME-type and URL-scheme editor. |
| **Updates** | Repo and AUR updates in-app: a review screen (unread Arch news, and for every AUR package a PKGBUILD diff plus a security scan you approve), then one password prompt and a progress bar with a live log. AUR packages are built as your user, never as root. Background checks with notifications. Compares detected components (Hyprland, Noctalia, Quickshell, Waybar, hyprlock, …) to their upstream releases, and can switch to or from `-git` packages. Updates Hyprdeck itself (see below). |
| **Sleep & Wake** | A resume guard saves diagnostics after every wake. If a display comes back dark (for example after an HDMI FRL link-training failure), it resets the display with a DPMS cycle and reload. Also: a "fix black screen" button and optional keybind, journal-based wake history, and GPU power-management checks. |
| **Tweaks** | Game mode (runtime only), config health (errors, overridden options and binds), Hyprland log viewer. Corsair/OpenLinkHub resume tuning when present. |
| **Plugins** | Separate trusted integrations with physical-product cards and dedicated device pages. Mouse, receiver and dock components stay together; sensitivity, lighting, buttons/macros and diagnostics have their own sections. Native controller diagrams, color pickers and structured forms use real backend capabilities. Independent checksum-verified plugin releases; no bundled vendor backend. |

Pages and sections adapt to what's installed: missing `ddcutil`, `bluetoothd`, `pacman`, an AUR helper,
uwsm, Noctalia or an NVIDIA driver hides or explains the related features instead of failing.

The sidebar groups **Hardware** (displays, input, audio, Bluetooth), **Desktop** (startup, keybinds,
default apps, Gaming), and **System** (updates, sleep/wake, tweaks). Gaming has nested **Performance
overlay** and **Compatibility tools** pages. **Plugins** is a dedicated manager; installed integrations
appear beneath it and open their own product experiences. Existing page ids and CLI commands stay unchanged.

## Requirements

- Hyprland **0.56+** with a Lua config (`~/.config/hypr/hyprland.lua`)
- A StatusNotifierItem tray host (Noctalia, Waybar, ironbar, …) for tray mode
- Optional:
  - PipeWire + `pipewire-pulse` (`pactl`) for audio
  - BlueZ for Bluetooth
  - `ddcutil` with i2c access for monitor brightness
  - Native Steam, Gamescope and a systemd user manager (systemd 254+) for the Gaming launcher
  - `curl` for compatibility-tool release/download metadata; Python 3 for optional parser inspection/repair
  - For the Updates page: Arch Linux or an Arch-based distro with `pacman-contrib`, a polkit agent (most shells
    include one), and `base-devel` + `git` for AUR packages. No AUR helper is needed.
- Building from source: Rust 1.89+, GTK ≥ 4.20, libadwaita ≥ 1.8

## Install

### AppImage

Download `Hyprdeck-x86_64.AppImage` from the [latest release](https://github.com/mikkeyboi/hyprdeck/releases/latest):

```sh
mkdir -p ~/.local/opt/hyprdeck ~/.local/bin && cd ~/.local/opt/hyprdeck
curl -fLO https://github.com/mikkeyboi/hyprdeck/releases/latest/download/Hyprdeck-x86_64.AppImage
curl -fLO https://github.com/mikkeyboi/hyprdeck/releases/latest/download/Hyprdeck-x86_64.AppImage.sha256
sha256sum -c Hyprdeck-x86_64.AppImage.sha256 && chmod +x Hyprdeck-x86_64.AppImage
ln -sf "$PWD/Hyprdeck-x86_64.AppImage" ~/.local/bin/hyprdeck
```

The AppImage is built on Arch Linux and needs a similarly recent glibc.

### From source

```sh
git clone https://github.com/mikkeyboi/hyprdeck && cd hyprdeck
./install.sh --enable   # release build, installs binary, desktop file, icon and user service
```

### Staying up to date

Hyprdeck checks for new versions of itself in the background. Under **Updates → Hyprdeck** you choose
what happens: *Off*, *Notify me* (the default: a notification with an **Update now** button), or
*Install automatically*. Either way, it restarts into the new version once the window is closed.

| Install | Channel | You get |
| --- | --- | --- |
| AppImage | **Stable** (default) | Weekly releases, cut automatically when `main` changed that week |
| AppImage | **Nightly** | A build of every change merged to `main`, once CI has passed |
| Source checkout | your branch's upstream | Every new commit; Hyprdeck pulls and rebuilds it with `install.sh` |

`hyprdeck updates self [check | install [--channel stable|nightly]]` does the same from a terminal.

### Start at login

`install.sh --enable` installs and enables `hyprdeck.service`, which starts with
`graphical-session.target` (uwsm and other systemd-managed sessions). For an AppImage install, or a session
without systemd integration, follow **[docs/AI_INSTALL.md](docs/AI_INSTALL.md)**. It is a step-by-step guide
written so an AI assistant can do the setup for you, and humans can follow it too.

By default the service starts in the tray (**Preferences → Start minimized**). Closing the window keeps
Hyprdeck in the tray; quit from the tray menu. Running `hyprdeck` again, or `hyprdeck --page <id>`,
focuses the running instance.

## Notifications

Configure all background notifications under **Preferences → Notifications**. Popups expire after
**8 seconds** by default; failures and wake-recovery problems use **12 seconds**. Action buttons such
as **Review & update** no longer make a notification stay indefinitely. Choose a timed lifetime
(1–3600 seconds), the desktop server's default, or explicitly **Until dismissed**.

Delivery can be **Desktop**, **In-app only**, or **Off**, with separate overrides for package updates,
Hyprdeck updates, audio, Bluetooth, and system/wake events. Desktop delivery uses an in-app toast
instead while the main window is visible. In-app-only delivery never opens a window. These controls
do not disable update checks, change the automatic-install policy, or disable wake recovery;
interactive operation feedback remains in the app.

New update notifications replace the previous live popup for the same update category. Expiring or
dismissing a popup never starts an update or restart. Update actions and results remain available
through the tray and Updates page. Your desktop notification server controls appearance, expiration,
Do Not Disturb, and notification history; Hyprdeck does not create a separate notification inbox.

Settings are saved in `~/.config/hyprdeck/notifications.toml` (or under `$XDG_CONFIG_HOME`). The old
audio, package-update, and wake notification switches migrate once into category overrides, preserving
disabled notifications. A malformed settings file is reported rather than overwritten.

```toml
delivery = "desktop"         # desktop, in_app, off
timeout = "timed"            # timed, server_default, until_dismissed
duration_seconds = 8
error_duration_seconds = 12

[overrides]
audio = "off"
package_updates = "in_app"
```

## Steam Big Picture / Gamescope

Open **Gaming** in the sidebar, the tray’s **Steam Big Picture / Gamescope…** shortcut, or the
desktop entry’s **Steam Big Picture / Gamescope** action. `hyprdeck --page gamescope` opens the same page.
This launches a nested native Wayland window; it does not log out of Hyprland or enter a DRM session.
Steam itself runs inside Gamescope (`-e -- steam -gamepadui`) so its games, overlay and Steam Input
share the nested environment.

Automatic settings use the focused display at launch, or a saved explicit output. Physical pixels
are not divided by desktop scale; rotated outputs swap axes. HDR follows the display’s current
`hdr`/`hdredid` preset, and adaptive sync follows the runtime Hyprland VRR policy rather than its
momentary active state. Gamescope 3.16.25 accepts integer refresh rates: for example, 119.88 Hz is
rounded to 120 Hz with a visible warning. The desktop display mode is never changed. Explicit output
placement is handled by Hyprdeck; a copied raw Gamescope command follows compositor placement rules.

Settings live in `~/.config/hyprdeck/gamescope.toml`. Use **Save settings** or launch to persist them.
The login launcher reads this same saved profile: unsaved UI edits do not change the next login.
Custom output/render resolutions, fullscreen/borderless/windowed presentation, HDR/adaptive-sync
Auto/On/Off, scaling filter, frame-rate cap and keyboard-grab request are configurable. Native
Wayland fullscreen ultimately uses the compositor’s output size; use render resolution to lower
game rendering resolution. The native backend’s keyboard-grab option does not suppress Hyprland
shortcuts, and Gamescope’s frame-rate cap uses refresh-rate divisors; both limitations are shown.

**Controller and mouse switching** keeps Gamescope’s automatic cursor capture by default. The idle
cursor hides after 1000 ms; change the delay or mouse movement multiplier in the input expander.
**Force relative mouse capture** is opt-in for games that need it; it also affects Steam menus and
can make ordinary pointing awkward. These controls mitigate cursor/capture issues, not upstream
Steam Input or compositor focus bugs. Hyprland shortcuts remain active; no global input rules are
changed. Unfocused-FPS throttling is deliberately omitted: Gamescope 3.16.25 only applies that option
in its SDL backend, not this launcher’s native Wayland backend.

### Performance overlay

Open **Gaming → Performance overlay** for MangoHUD/MangoApp. Install `mangohud` (including the
`mangoapp` executable; some distributions package it separately). Enable the overlay and choose
**Save overlay**; new sessions use Gamescope’s recommended `--mangoapp` integration rather than
injecting MangoHUD into Steam or every game. The toggle is off by default. A missing renderer is
reported explicitly instead of silently launching without the requested overlay.

The preview, Save overlay, Enabled and Live saves controls stay pinned while settings scroll
independently. On wide windows the preview sits beside the editor; narrow windows keep it above
the controls. Choose a category to show that section, or search across all categories by title/native
option. **Controls**, **Editor** and **Updates** tabs separate visual editing, full configuration/presets
and package management. `hyprdeck --page gamescope-overlay` opens this workspace directly.

Searchable native controls cover MangoHUD metrics, layout, fonts, dimensions, offsets, RGB color
pickers, graphs, thresholds, hotkeys, logging, media and network information. Each control can reset
its override to the renderer's default. **FPS + temperatures** shows FPS, GPU usage, and GPU/CPU
temperatures; FPS-only and detailed presets are also available. Presets replace the entire draft.
Existing saved configurations are not migrated or overwritten by opening the view.

**Custom FPS label** replaces `GAMESCOPE` with `FPS` or literal text such as your game's name.
The default sensor preset uses `FPS`. With an empty custom label, **Use FPS instead of GAMESCOPE**
uses MangoHUD's engine-name hiding option; **Number only** hides all other metrics. MangoApp does
not automatically substitute the running application's name into the label. Its executable-name
metric is separate, not a dynamic FPS-label template. See the native [label selection](https://github.com/flightlessmango/MangoHud/blob/master/src/overlay.h).

**Full configuration** remains the lossless editor for every native option supported by the
installed version, including ordering, repeated custom text/commands and newer options. Graphical
edits preserve unrelated lines; MangoHUD handles unsupported settings. Its `exec` options execute
commands as your user. Injection-only OpenGL/Vulkan settings and MangoHUD's game FPS limiter do not
configure games through MangoApp; use the Gaming session controls for Gamescope's limiter.

**Start 3D preview** needs `gamescope` and `glxgears` (`mesa-utils`). It runs an isolated headless
Gamescope and the real MangoApp renderer, then embeds full-composition captures in this view—no
mock HUD or desktop screen capture. Virtual refresh is selectable from 30–360 Hz (120 Hz initially),
without a separate 30 FPS limiter. Image quality trades PNG readback cost for fidelity: smooth
480 × 270, balanced 640 × 360, or detailed 960 × 540, scaled to fit. Captures target up to 60 FPS;
actual capture rate depends on hardware and Gamescope's PNG encoding/readback, independently of
the demo's reported FPS. Decoding runs off the GTK thread, scratch files use the runtime directory,
and a bounded frame channel skips work when the UI falls behind. This is an SDR layout preview,
not a benchmark; actual game FPS, sensors, HDR and resolution differ. Draft edits hot-reload after
a short delay without saving or touching Steam, unless live application is enabled. Stop, closing
the view, or hiding its window stops rendering. A private timing queue isolates gaming sessions.
Gamescope’s screenshot-control protocol v3 is required; unavailable dependencies/backend support
produce an actionable error. See the [Gamescope control protocol](https://github.com/ValveSoftware/gamescope/blob/3.16.25/protocol/gamescope-control.xml)
and [MangoHUD configuration reference](https://github.com/flightlessmango/MangoHud/blob/master/data/MangoHud.conf).

The overlay profile lives in `~/.config/hyprdeck/overlay.toml`; Hyprdeck materializes its native
configuration as `~/.config/hyprdeck/MangoHud.conf`. Save through this view, not the generated file.
The launch command and service use the same absolute configuration path and clear inherited inline
MangoHUD overrides. **Apply appearance edits live** automatically saves appearance after a short
delay, and already-enabled Hyprdeck MangoApp sessions reload the file without restarting Hyprdeck,
Steam or the game. Live appearance saves do not commit the separate enable switch; **Save overlay**
commits that switch for the next session. Attaching/detaching MangoApp still requires a new session.
Native options that the renderer cannot hot-reload remain subject to its installed-version limits.

Gamescope supplies application frame timing to MangoApp; **Gamescope and frame reporting** exposes
its latency graphs, refresh, HDR and upscaler information. The `GAMESCOPE` text is MangoApp's engine
label, not a second Gamescope FPS counter. Gamescope's own debug HUD and statistics output are
diagnostic facilities, not a GOverlay-style temperature/appearance editor.

**MangoHUD packages and updates** shows binary paths, package ownership, installed versions,
repository/AUR updates, and informational upstream releases. **Check now** uses the shared checker;
**Review system updates…** opens Hyprdeck's existing reviewed full-system updater. It never performs
an unsafe partial upgrade or replaces distro libraries with downloaded binaries. On Arch, `mangohud`
includes `mangoapp`; optional `lib32-mangohud` supplies 32-bit injection libraries. Missing packages
must be installed through the distribution's package manager; the updater upgrades installed
packages only. Non-pacman systems receive package-manager guidance, not an unsupported install
button. Development (`-git`) packages retain the existing AUR commit-only update limitations.

### Compatibility tools and Steam game associations

Open **Gaming → Compatibility tools** (`hyprdeck --page gamescope-proton`). Native/Flatpak Steam,
Lutris, Heroic and Bottles locations are detected, with Snap Steam also supported. **Add target…**
adds a user-selected tool directory and launcher format; those choices live in
`~/.config/hyprdeck/compatibility-tools.toml`. A target is a tool/runner directory, not a game prefix.

**Download tools** lists upstream releases with readable notes, publication dates, prerelease status
and the upstream release link. Providers include GE-Proton, Valve Proton, Proton-TKG (including
available upstream CI artifacts), Proton-CachyOS, Proton-Wineland and SteamTinkerLaunch.
Wineland currently uses its renamed `nanomatters/proton-salkim` repository. Downloads select the
highest advertised CPU-compatible tier: for x86-64, v2/v3/v4 require the complete instruction set and
OS-enabled register state; baseline remains the fallback. The chosen asset and detected capability
are shown before installation. Native distribution packages, source-only archives and alternate ABIs
are not substituted. Equivalent compression formats are not confused with different builds.
Unsupported launcher/architecture pairs and unavailable assets explain why installation is not offered.

Valve Proton is installed/updated by the selected Steam packaging, not from GitHub's source archives.
Series, Experimental and install app IDs come from that client's current `appcache/appinfo.vdf`,
not a fixed version table. Missing, stale, ambiguous or unsupported metadata disables the action with
an explanation; open the selected Steam client to refresh its Tools metadata. CPU architecture is
detected on the running host. Installation ownership is kept separately from symlinked tool paths;
custom display labels never decide native/Flatpak/Snap routing. Choosing a release series opens
Steam's current build for that series. SteamTinkerLaunch is an
interpreted wrapper: its release script/data are laid out without executing a downloaded installer,
and its runtime dependencies must already be installed. Flatpak Steam uses the upstream STL extension
instructions instead of a host-script installation. Lutris/other non-Steam Proton use requires the
launcher's UMU/Proton support. Non-Steam per-game runner settings remain in those launchers.

Downloads expose progress/cancellation. Archives are validated for traversal, escaping links,
duplicates and special files; installation stages on the destination filesystem and atomically
commits without overwriting another version. No downloaded executable runs during installation.
Restart the launcher to discover a new tool. **Edit name…** changes an owned standalone tool's
manifest display name, preserving its internal ID, directory, version and assignments, with an
original-manifest backup. **Remove…** supports safe user-owned manual installations as well as
receipt-verified Hyprdeck installs. System/package-owned, symlinked, nested or ambiguous multi-tool
directories are read-only with an explanation. Steam-managed packages use **Uninstall in Steam…**
rather than direct file deletion. Saved game/default references block removal; **Manage games…**
provides the unassignment path. Changing standalone tools requires the launcher and Wine to be stopped.

**Installed tools** lists custom runners and Steam-managed tools, with games explicitly assigned
to each internal tool ID. **Steam games & recovery** reverses that view: installed games show their
saved compatibility assignment, library/prefix location, a Steam shortcut and ProtonDB link.
Configured global defaults are displayed separately: they do not prove a game actually uses Proton,
and automatic or conflicting selections remain unknown. Steam-managed IDs use Steam's cached tool
registrations when available; missing registrations are labelled, not guessed from folder names.
**Manage games…** on an installed tool opens a searchable batch selection: assign that tool to selected
installed games, or unassign selected games to return to Steam's automatic/configured default. Saved
references for uninstalled apps can be cleared, but cannot be assigned to a new tool. On **Steam games
& recovery**, **Compatibility…** selects a tool or removes the override for that game. Both tabs use
the same guarded assignment transaction. Changing Steam's application-0/global default is intentionally
left to Steam; an automatic/default selection does not prove a game uses Proton.

Before saving, an exact preview lists games and configuration files. The update is installation-wide:
it changes the canonical mapping and harmonizes existing local-user overrides for only those games,
without creating unrelated per-user overrides. Fully exit Steam and Wine first; Hyprdeck does not
silently shut them down. Complete config originals are preserved next to each changed file as
`*.hyprdeck-backup-*`, retaining permissions/group ownership. Concurrent changes are refused, partial
write failures roll back, and errors identify preserved recovery files if restoration cannot finish.
Prefixes, saves, launch options, unrelated games and global defaults are never edited by assignments.

### Optional prefix-version parser repair

**Repair recognized prefix parser (opt-in)** is available when installing a standalone Proton build.
It is off by default. Hyprdeck structurally inspects the downloaded Python source as data and repairs
only the exact recognized migration-parser defect: vendor-prefixed version markers must be split
from the right and normalized before numeric version comparison. No particular vendor version,
game ID, user path or prefix is hardcoded. The numeric comparisons and remaining upstream migration
logic are retained. Unknown/edited layouts are refused, and an already normalized parser is left
unchanged. Python 3 is required; no downloaded runner code executes during inspection or installation.

The repair runs in private installation staging before atomic cutover. The complete original runner
source and mode are preserved in `.hyprdeck-prefix-parser.json` inside the managed tool directory.
Under **Installed tools → Prefix parser…**, inspect status, apply/reapply a verified repair or restore
that original source. Changing an already-installed runner requires its launcher and Wine/Proton
games to be stopped. Modified source that no longer matches the preserved repair is not overwritten.

**This changes the runner, not a game prefix or compatibility assignment.** Correct parsing can allow
normal upstream prefix migrations that were previously skipped: back up affected game prefixes
before selecting the repaired runner. Restoring the runner does not undo migrations already performed.
A parser workaround is not a guaranteed fix for game startup, driver, runtime or game-file problems.
Existing runners, saves and per-game tool selections are never replaced by installing a new version.

### Prefix backup, reset and restore

In **Steam games & recovery**, expand a game and choose **Prefix backups / recovery…**. Fully exit
Steam, all games, Wine and Proton first. **Back up and reset prefix…** moves the entire selected
`steamapps/compatdata/<appid>` directory to a unique sibling `<appid>.hyprdeck-backup-*`; nothing is
deleted and no replacement prefix is manufactured. Proton creates a fresh prefix on the next launch.
Saves, mods, settings, launcher credentials and prerequisites can live inside a prefix: synchronize or
back up saves first, and recover them from the preserved directory if necessary. **Restore…** preserves
any current prefix in another backup before restoring the selected one; it never merges saves.
Existing manual `<appid>.before-*` backups with real prefix structure are also listed.

Recovery validates the application manifest and canonical library path, refuses symlinked prefix/
backup parents, checks for running compatibility processes and uses no-overwrite same-filesystem
renames. If process state cannot be inspected, recovery refuses rather than guesses. It is an explicit
troubleshooting operation, not scheduled cleanup or a guaranteed game fix.
Switching Proton versions can migrate registry/built-in files and temporarily change startup behavior;
an “invalid prefix version” warning can also originate in the runner's migration parser. A reset does
not repair a broken Proton build, game files, drivers or launch options. Hyprdeck never resets a
prefix automatically after a failed launch.

### Session status and launch

The banner lists Steam and Gamescope PIDs, their association, and managed sessions starting/exiting.
One process-only observation runs every two seconds while Gaming is visible; hidden pages stop
polling. No repeated display detection or systemd subprocesses are needed, and drafts are retained.

If Steam is already nested, **Open existing session** focuses it without saving drafts or restarting.
If desktop Steam is running, launch asks before a normal shutdown/restart; games can close and
downloads can be interrupted. Nothing is force-killed. A named transient user service keeps the
gaming session alive after Hyprdeck closes and prevents concurrent duplicate launches. Failed or
incomplete launches show diagnostics from `journalctl --user -u hyprdeck-gamescope.service -b`.

For a Hyprland keybind, use `hyprdeck gamescope launch`. It uses saved settings and focuses an
existing session; desktop Steam must be exited normally first. `--restart-steam` explicitly permits
normal Steam shutdown without a GUI confirmation, so do not put it on an accidental hotkey.

**Gaming → Launch Steam Big Picture at login** is off by default. The switch immediately schedules
or unschedules the saved launcher for the next login; it does not start, stop or restart Steam.
Its XDG entry is `~/.config/autostart/io.github.mikkeyboi.Hyprdeck.Gamescope.desktop`, so the Gaming
switch and Startup Apps show the same enabled state. Launch parameters remain in `gamescope.toml`
and are resolved afresh at login; there is no second profile or separate hard-coded wrapper.
The entry records an absolute executable path, resolved from `PATH` or `~/.local/bin/hyprdeck`;
install an executable there before enabling it. It does not fall back to the current executable,
which may be a temporary AppImage mount or development build. Enabled legacy bare-name entries
are upgraded by the login background service. Scheduling reloads systemd's XDG generator without
starting its unit. If that reload fails, the error explains that the setting was saved and gives
the recovery command.
Migration preserves desktop restrictions and unrelated entry properties. Automatic launch honors
those restrictions and refuses malformed saved profiles without replacing them with defaults.
After a save/reload partial failure, the Gaming switch re-reads the persisted setting rather than
displaying a guessed rollback state.

Headless scheduling is also available:

```sh
hyprdeck gamescope autostart status
hyprdeck gamescope autostart on
hyprdeck gamescope autostart off
```

Controller input does not reset Hyprland’s keyboard/pointer idle timer. For fullscreen gaming,
add this rule to your existing window rules if you use automatic desktop locking:

```lua
hl.window_rule({ match = { class = "^(gamescope)$" }, idle_inhibit = "fullscreen" })
```

It protects visible fullscreen Gamescope, including an unattended Big Picture menu, but not
windowed play or manual locks. The launcher does not disable desktop idle globally or edit these rules.

## Command line

```
hyprdeck --help
hyprdeck --page display               # open on a page (startup, display, gamescope, input, keybinds,
                                      #   audio, bluetooth, defaults, updates, sleep, tweaks, plugins)
hyprdeck display rescue               # DPMS off/on + reload: recovers a black screen after wake
hyprdeck --page gamescope             # Gaming settings and launcher
hyprdeck --page gamescope-overlay     # persistent MangoHUD preview/settings workspace
hyprdeck --page gamescope-proton      # compatibility releases, associations and prefix recovery
hyprdeck gamescope plan               # show the resolved display settings and command without launching
hyprdeck gamescope launch             # launch from saved settings, or focus existing Big Picture
hyprdeck audio toggle                 # simultaneous output on/off
hyprdeck defaults set browser firefox.desktop
hyprdeck tweaks gamemode toggle
hyprdeck system diagnose
hyprdeck plugins list
hyprdeck plugins install owner/repository
hyprdeck plugins enable plugin-id     # explicitly trust and activate installed user-code
hyprdeck --page plugin:razer          # open an installed integration, not the plugin manager
```

### Updating from a terminal

`hyprdeck update` runs the whole update in one go: system packages (repository and AUR, with the
same review as the Updates page: unread Arch news, PKGBUILD scan, one polkit prompt), then installed
plugins, then hyprdeck itself, which goes last because it may replace the running binary.

```
hyprdeck update --check               # report only; exits 10 when something can be updated
hyprdeck update                       # review and confirm each part
hyprdeck update --yes --skip-aur      # unattended; AUR packages with scan warnings are always skipped
hyprdeck update --no-system           # only plugins and hyprdeck
hyprdeck updates news                 # Arch news since the last system update (--all for the feed)
hyprdeck updates apply                # system packages only
hyprdeck updates settings set channel nightly   # also: interval <hours>, policy off|notify|auto
hyprdeck plugins update --all
```

### Compatibility tools and games

The Compatibility tools and Games pages from a terminal, with the same verified installs and
previewed, backed-up Steam config edits. Nothing is installed, removed or reassigned without a
prompt (or `--yes`).

```
hyprdeck proton list                  # installed tools (--target ID; see `proton targets`)
hyprdeck proton releases ge-proton    # see `proton providers` for the IDs
hyprdeck proton install ge-proton     # latest stable, or name a version
hyprdeck proton remove GE-Proton10-1  # refused while a game still uses it
hyprdeck games list                   # Steam games and their compatibility tool
hyprdeck games assign GE-Proton10-1 1091500 216150   # `default` removes the overrides
```

### Shell completion

```
hyprdeck completions fish > ~/.config/fish/completions/hyprdeck.fish
hyprdeck completions bash > ~/.local/share/bash-completion/completions/hyprdeck
hyprdeck completions zsh > ~/.zfunc/_hyprdeck
```

## Files

| Path | Purpose |
| --- | --- |
| `~/.config/hyprdeck/*.toml` | Settings, one file per feature |
| `~/.config/hypr/hyprdeck.lua` | Generated from `hyprland.toml`. `hyprland.lua` gets `require("hyprdeck")` appended the first time you apply a setting |
| `~/.local/state/hyprdeck/` | Resume diagnostics, update report, release cache |
| `~/.local/share/hyprdeck/plugins/` | Separately installed plugin manifests and executables (or under `$XDG_DATA_HOME`) |

Hand-written config is only edited when you explicitly ask for it, and only the one line involved:
disabling a startup command comments out its line, and Default Apps edits a launcher variable.

**Coming from HyprMod?** Your `hyprland-gui.lua` settings are imported on first apply. The file is moved
to `~/.config/hyprdeck/backup/`.

## Development

The project is a Cargo workspace:

- `crates/core`: tokio↔GTK bridge, `hyprctl` wrappers, the Lua config model, the managed Lua module, the
  option schema (parsed from Hyprland's `hl.meta.lua` stubs), the tray registry and UI helpers.
- `crates/<feature>` (`startup`, `display`, `gamescope`, `input`, `audio`, `bluetooth`, `defaults`, `updates`, `system`):
  each exports `pages()` and `cli()`, plus `start_background()` where a background provider is needed.
- `crates/plugins`: external plugin protocol, trusted activation, native control rendering, and
  checksum-verified independent GitHub release installation/updates. No peripheral backend is bundled.
- `src/`: window shell, tray host, CLI router.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p hd-display --example display_preview   # one feature's pages, standalone
packaging/appimage/build-appimage.sh                # build dist/Hyprdeck-x86_64.AppImage
```

The workspace tests require Python 3 for the isolated parser-repair fixtures.

CI runs fmt, clippy, tests and an AppImage build in an Arch Linux container. Releases are automated:

- **Nightly**: every push to `main` whose CI passes republishes the `nightly` prerelease.
- **Weekly stable** (`weekly.yml`, Mondays): merges any Dependabot PRs that have passed, refreshes
  `Cargo.lock` with `cargo update` (fully tested in the same run), then tags the next patch version
  and publishes it if `main` changed since the last release. Run the workflow by hand to release now
  or to bump the minor/major version.
- Dependabot PRs are set to auto-merge as soon as their checks pass.
- Versions come from `vX.Y.Z` tags. Builds between tags report e.g. `0.1.2+5 (abc1234)`.

### Building plugins

Plugins are independent executables, not linked Rust or GTK libraries. Hyprdeck renders their
versioned JSON state as native controls and executes actions in a separate process. See
**[docs/PLUGINS.md](docs/PLUGINS.md)** for the complete protocol, build/install examples, trust model,
and GitHub release/update instructions. Install and enable plugins under **Plugins**, or use
`hyprdeck plugins install <folder|owner/repo>` followed by `hyprdeck plugins enable <id>`.

Plugins can declare physical-product cards with dedicated pages, grouped components, battery
status, and separate Overview, Sensitivity, Lighting, Buttons & macros and Diagnostics sections.
Native controller diagrams, color pickers and structured Apply forms expose real capabilities.
Mouse keyboard-emulation interfaces remain technical diagnostics—not extra hardware cards.
Unavailable proprietary mapping/RGB controls are identified as missing Linux support, not simulated.
The DPI editor can link X/Y sensitivity and edit desktop presets with explicit Apply/Save and
Previous/Next selection. Host presets are separate from onboard stages and physical DPI buttons;
unavailable readback is labeled, not guessed. Polling controls use actual advertised rates or an
exact model's documented backend limits.
Controller diagrams use a separate event-driven input stream rather than full settings polling.
Native forms provide searchable large choices, and actions show pending/running/completed/failed
feedback with results in their product section. Late background snapshots cannot overwrite action results.

<p align="center">
  <img src="docs/screenshots/razer-products.png" width="49%" alt="Detected Razer products beneath a nested plugin sidebar entry">
  <img src="docs/screenshots/plugin-manager.png" width="49%" alt="Separate plugin installation, activation and update manager">
  <img src="docs/screenshots/basilisk-sensitivity.png" width="49%" alt="Linked X/Y DPI, editable desktop presets and polling settings">
  <img src="docs/screenshots/basilisk-lighting.png" width="49%" alt="Basilisk RGB effect and color settings">
  <img src="docs/screenshots/wolverine-overview.png" width="49%" alt="Wolverine controller overview and live input inspector">
  <img src="docs/screenshots/wolverine-buttons.png" width="49%" alt="Focused single-button onboard assignment editor">
  <img src="docs/screenshots/basilisk-macros.png" width="49%" alt="Native programmable software macro creation and explicit upstream editor launch">
  <img src="docs/screenshots/basilisk-power.png" width="49%" alt="Customizable global OpenRazer battery notification preferences">
</p>

Live captures of the actual application with the desktop's libadwaita styling and the separate
[Razer plugin](https://github.com/mikkeyboi/hyprdeck-razer), using live OpenRazer and controller
readings. Desktop DPI samples are labeled host presets, not onboard stage readback. Controller
mapping, lighting and battery limits stay explicit; no device state was fabricated.

Plugins execute as your user and are not sandboxed. Installing is not enabling; only enable code
and release repositories you trust. Firmware operations, where a plugin genuinely supports them,
remain explicit actions and are never part of automatic plugin updates.

Issues and pull requests are welcome. Include `hyprdeck --version`, `hyprctl version | head -1` and
relevant `journalctl --user -u hyprdeck` output in bug reports.

## License

[MIT](LICENSE)
