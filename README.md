# autounattend

A Rust library that generates an `autounattend.xml` answer file for Windows 11.

The file goes at the root of the installation USB drive. Windows then installs without asking
anything (language, disk, accounts) and applies the settings you picked: apps removed, appearance,
privacy, updates, services.

Code, documentation and JSON keys are in English. Labels, notes and error messages come in English
and French (`Lang::En`, `Lang::Fr`).

## Usage

```toml
[dependencies]
autounattend = "0.1"
```

```rust
use autounattend::{Config, Draft, Problems, generate, position};

fn main() -> Result<(), Problems> {
    let mut draft = Draft::default();
    draft.install.language = "en-US".into();
    draft.install.computer_name = "DESK-01".into();
    draft.set("file-extensions", position::ON);

    let config = Config::try_from(&draft)?;
    let xml = generate(&config);
    assert!(xml.contains("<ComputerName>DESK-01</ComputerName>"));
    Ok(())
}
```

You fill a `Draft`, `Config::try_from` checks it, `generate` writes the XML. The check returns
every problem at once, not just the first one, and once you hold a `Config` generation cannot fail.

Rust 1.86 or newer is required. The library touches neither files nor the system, so it also
builds for wasm.

## What can be set

For the installation: language, keyboard, time zone, computer name, edition or product key, local
accounts, disk (UEFI or BIOS), and which Windows 11 requirements to skip (TPM, Secure Boot, RAM,
CPU, storage, Microsoft account). It can also install programs through winget and run your own
scripts (`.ps1`, `.cmd`, `.reg`).

For Windows itself: 206 settings kept in a catalogue. `catalogue()` returns all of them with their
screen, tab, label and positions, enough to build an interface without copying anything.
`row("paint")` finds one. `languages()`, `keyboards()`, `time_zones()` and `editions()` return the
accepted values.

When two settings contradict each other, the problem says which ones:

```rust
use autounattend::{Config, Draft, Lang, ProblemKind, position};

let mut draft = Draft::default();
draft.set("XblGameSave", position::AUTOMATIC);
draft.set("everything-used-by-xbox", position::REMOVE);

if let Err(problems) = Config::try_from(&draft) {
    for problem in &problems {
        if let ProblemKind::Conflict { with } = problem.kind() {
            let row = problem.row().unwrap();
            println!("{} / {}", row.label.get(Lang::En), with.label.get(Lang::En));
        }
    }
}
```

There are three examples in `examples/` (`minimal`, `full`, `catalogue`).

## Choices as JSON

`Draft` goes through serde:

```json
{
  "install": {
    "language": "en-US",
    "keyboard": "0409:00000409",
    "time_zone": "Pacific Standard Time",
    "computer_name": "DESK-01",
    "license": { "edition": "pro" },
    "accounts": [
      { "name": "Camille", "password": "", "admin": true, "autologon": true }
    ],
    "disk": { "wipe": { "number": 0, "firmware": "uefi" } }
  },
  "bypass": { "tpm": true, "secure_boot": true, "microsoft_account": true },
  "choices": {
    "paint": "remove",
    "file-extensions": "on",
    "search-box": "icon"
  },
  "programs": ["Mozilla.Firefox"],
  "scripts": [
    { "name": "welcome", "moment": "first_logon", "kind": "ps1", "content": "Write-Host 'Ready'" }
  ]
}
```

Everything is optional: a missing field is left unset and Windows asks the question. `license` is
`"ask"`, `{ "edition": "pro" }` or `{ "key": "..." }`. `disk` is `"ask"` or `{ "wipe": {...} }`;
the latter erases the whole disk without confirmation.

`tests/data/full.json` shows a fuller one.

## How it works

Microsoft's format is described once with structs (`src/unattend`) and the XML is written by serde,
so no tag can be misspelled or land in the wrong pass.

Settings do not generate script code. Each one declares a state (this registry value, this service
disabled, this app absent). The list of states is embedded as JSON in the answer file, next to a
PowerShell script that is always the same (`src/runner.ps1`). That script applies the list during
setup and logs the result of every setting to `C:\Windows\Setup\Scripts\Autounattend.log`.

Windows only settles features, optional components and apps at the restart that follows, and may
undo them there. So at the first logon the script reads their real state again and logs as failed
what is not in place.

An account only has winget once App Installer is registered for it, which Windows may never do by
itself at a first logon: the script asks for it before installing the programs.

Per-user settings go into the default profile. Windows overwrites a few of them when it creates an
account (theme, search box), so the script sets them again at the first logon of every account.

The output is pure ASCII: Windows Setup replaces accented characters with `?` in its own copy of
the file, so they are written as `&#x..;`.

To add a setting, see `src/catalogue/`:

```rust,ignore
toggle(Explorer, "file-extensions", t("File name extensions", "Extensions des noms de fichiers"))
    .on([user(ADVANCED, "HideFileExt", Dword(0))])
    .off([user(ADVANCED, "HideFileExt", Dword(1))]),
```

## Tests

```bash
cargo test
```

CI (`.github/workflows/ci.yml`) runs the tests on Linux, Windows and macOS, and checks the minimum
Rust version, the wasm build and that the package can be published.

Two checks go further. CI runs them too, but they can be run by hand. `tests/documentation.py`
checks that every tag written exists in Microsoft's documentation (weekly in CI):

```bash
python3 tests/documentation.py tests/data/full.xml
```

`tests/windows/verify.ps1` runs on a real Windows, as administrator. It replays the extraction,
applies a test list with the script and looks at the result, then writes every registry value of
the catalogue:

```bash
cargo run --example catalogue > catalogue.json
```

```powershell
.\tests\windows\verify.ps1 -Export catalogue.json
```

The library was also used for real installations of Windows 11 Pro (build 26300) in Hyper-V, with
almost every setting turned on: no question during setup, two accounts created, no failure in the
log of the system phase. Version 0.1.0 logged what it asked for, not what was left after the
restart: on that build Windows undid the six features and four removals (Print to PDF, IE mode,
Hello Face, PowerShell ISE) at the restart, and winget was never there, so no program was
installed.

## Limits

- Windows 11 only (x64 and ARM64).
- Not tried yet on stable 24H2/25H2, on the Home edition or on ARM64.
- On build 26300, Windows undoes the features and some removals at the restart (error
  `0x800f0922`). The cause is not known yet; the log now says so.
- The registration of winget at the first logon has been done by hand in a session, not yet seen
  in a whole installation.
- The last nine settings added (IPv6, long paths, Start menu pins...) have not been seen in a real
  installation.
- The chosen language must be the language of the ISO.
- The password is encoded in the file, not encrypted.
- Nothing takes the edition into account: enabling Hyper-V on Home gives a failure in the log, the
  rest is still applied.
- Removing an app does not remove its pin. The "Default pins" setting empties the whole Start
  menu, but the Outlook icon on the taskbar stays.

## License

MIT or Apache-2.0, at your option. See `LICENSE-MIT` and `LICENSE-APACHE`.
