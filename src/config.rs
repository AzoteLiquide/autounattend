//! The verified choices.

use std::collections::{BTreeMap, BTreeSet};

use crate::catalogue::{self, Position, Row};
use crate::draft::{AccountDraft, Bypass, Disk, Draft, LicenseDraft, Moment, ScriptDraft, ScriptKind};
use crate::effect::Effect;
use crate::lists;
use crate::problem::{Problem, ProblemKind, Problems};
use crate::text::{Lang, Message};
use crate::types::{
    AccountName, Arch, ComputerName, DEVICE_NAMES, EncodedPassword, Keyboard, Language, ProductKey, ProgramId, TimeZone,
};

/// Verified choices, ready to become an answer file.
///
/// ```
/// use autounattend::{Config, Draft, generate};
///
/// let mut draft = Draft::default();
/// draft.install.language = "fr-FR".into();
/// draft.set("file-extensions", autounattend::position::ON);
///
/// let config = Config::try_from(&draft)?;
/// assert_eq!(config.choices().count(), 1);
/// assert!(generate(&config).contains("<UILanguage>fr-FR</UILanguage>"));
/// # Ok::<(), autounattend::Problems>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub(crate) arch: Arch,
    pub(crate) language: Option<Language>,
    pub(crate) keyboard: Option<Keyboard>,
    pub(crate) time_zone: Option<TimeZone>,
    pub(crate) computer_name: Option<ComputerName>,
    pub(crate) license: License,
    pub(crate) accounts: Accounts,
    pub(crate) disk: Disk,
    pub(crate) compact_os: bool,
    pub(crate) bypass: Bypass,
    pub(crate) steps: Vec<Step>,
    pub(crate) programs: Vec<ProgramId>,
    pub(crate) scripts: Vec<Script>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum License {
    Ask,
    Key(ProductKey),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Accounts {
    /// Windows asks for a Microsoft account, as it usually does.
    Microsoft,
    /// Windows asks to create a local account.
    AskLocal,
    /// These local accounts are created without asking anything.
    Local(LocalAccounts),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LocalAccounts {
    list: Vec<LocalUser>,
    /// The rank, in `list`, of the account that signs in automatically.
    autologon: Option<usize>,
}

impl LocalAccounts {
    pub(crate) fn iter(&self) -> impl Iterator<Item = &LocalUser> {
        self.list.iter()
    }

    pub(crate) fn autologon(&self) -> Option<&LocalUser> {
        self.autologon.map(|rank| &self.list[rank])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LocalUser {
    pub(crate) name: AccountName,
    pub(crate) password: EncodedPassword,
    pub(crate) admin: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Step {
    pub(crate) row: &'static Row,
    pub(crate) position: &'static Position,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Script {
    pub(crate) name: String,
    pub(crate) moment: Moment,
    pub(crate) kind: ScriptKind,
    pub(crate) content: String,
}

impl Config {
    /// The architecture of the PC being installed.
    #[must_use]
    pub fn arch(&self) -> Arch {
        self.arch
    }

    /// The Windows language, if set.
    #[must_use]
    pub fn language(&self) -> Option<&Language> {
        self.language.as_ref()
    }

    /// The keyboard, if set.
    #[must_use]
    pub fn keyboard(&self) -> Option<&Keyboard> {
        self.keyboard.as_ref()
    }

    /// The time zone, if set.
    #[must_use]
    pub fn time_zone(&self) -> Option<&TimeZone> {
        self.time_zone.as_ref()
    }

    /// The computer name, if set.
    #[must_use]
    pub fn computer_name(&self) -> Option<&ComputerName> {
        self.computer_name.as_ref()
    }

    /// The product key given to the installation: the one entered, or the generic key of the
    /// chosen edition. `None` if the installation asks for it.
    #[must_use]
    pub fn product_key(&self) -> Option<&ProductKey> {
        match &self.license {
            License::Ask => None,
            License::Key(key) => Some(key),
        }
    }

    /// The local accounts the installation will create, in the order of the choices. Empty if
    /// Windows asks for the account itself.
    ///
    /// ```
    /// use autounattend::{AccountDraft, Config, Draft};
    ///
    /// let mut draft = Draft::default();
    /// draft.install.accounts.push(AccountDraft { name: "Camille".into(), admin: true, ..Default::default() });
    /// let config = Config::try_from(&draft)?;
    /// let names: Vec<_> = config.accounts().map(|name| name.as_str()).collect();
    /// assert_eq!(names, ["Camille"]);
    /// # Ok::<(), autounattend::Problems>(())
    /// ```
    pub fn accounts(&self) -> impl Iterator<Item = &AccountName> + '_ {
        let list = match &self.accounts {
            Accounts::Local(accounts) => accounts.list.as_slice(),
            Accounts::Microsoft | Accounts::AskLocal => &[],
        };
        list.iter().map(|account| &account.name)
    }

    /// The disk Windows is installed on.
    #[must_use]
    pub fn disk(&self) -> Disk {
        self.disk
    }

    /// True if Windows is compressed on the disk.
    #[must_use]
    pub fn compact_os(&self) -> bool {
        self.compact_os
    }

    /// The Windows 11 requirements the installation does not check.
    #[must_use]
    pub fn bypass(&self) -> Bypass {
        self.bypass
    }

    /// The programs winget will install at the first logon, without duplicates.
    #[must_use]
    pub fn programs(&self) -> &[ProgramId] {
        &self.programs
    }

    /// The rows that will be applied, with their position, in catalogue order.
    pub fn choices(&self) -> impl Iterator<Item = (&'static Row, &'static Position)> + '_ {
        self.steps.iter().map(|step| (step.row, step.position))
    }
}

/// Validation of the choices.
///
/// # Errors
///
/// Returns [`Problems`] with all the problems found, not just the first: malformed value,
/// unknown id (row, position, edition), rows that contradict each other, inconsistent local
/// accounts, empty or duplicate script. Each problem has a [kind](crate::ProblemKind).
impl TryFrom<&Draft> for Config {
    type Error = Problems;

    fn try_from(draft: &Draft) -> Result<Self, Problems> {
        let mut problems = Vec::new();
        let install = &draft.install;

        let language = optional(&install.language, "install.language", &mut problems);
        let keyboard = optional(&install.keyboard, "install.keyboard", &mut problems);
        let time_zone = optional(&install.time_zone, "install.time_zone", &mut problems);
        let computer_name = optional(&install.computer_name, "install.computer_name", &mut problems);
        let license = license(&install.license, &mut problems);
        let accounts = accounts(&install.accounts, draft.bypass, &mut problems);
        let steps = steps(draft, &mut problems);
        let programs = programs(&draft.programs, &mut problems);
        let scripts = scripts(&draft.scripts, &mut problems);
        across(draft, computer_name.as_ref(), &programs, &scripts, &mut problems);

        if !problems.is_empty() {
            return Err(Problems::new(problems));
        }
        Ok(Config {
            arch: install.arch,
            language,
            keyboard,
            time_zone,
            computer_name,
            license,
            accounts: accounts.unwrap_or(Accounts::Microsoft),
            disk: install.disk,
            compact_os: install.compact_os,
            bypass: draft.bypass,
            steps,
            programs,
            scripts,
        })
    }
}

impl TryFrom<Draft> for Config {
    type Error = Problems;

    fn try_from(draft: Draft) -> Result<Self, Problems> {
        Config::try_from(&draft)
    }
}

fn optional<T>(text: &str, field: &str, problems: &mut Vec<Problem>) -> Option<T>
where
    T: std::str::FromStr<Err = crate::types::InvalidValue>,
{
    if text.trim().is_empty() {
        return None;
    }
    match text.parse() {
        Ok(value) => Some(value),
        Err(invalid) => {
            problems.push(Problem::new(field, ProblemKind::InvalidValue, invalid.into_message()));
            None
        }
    }
}

fn license(draft: &LicenseDraft, problems: &mut Vec<Problem>) -> License {
    match draft {
        LicenseDraft::Ask => License::Ask,
        LicenseDraft::Key(key) => match key.parse() {
            Ok(key) => License::Key(key),
            Err(invalid) => {
                problems.push(Problem::new(
                    "install.license.key",
                    ProblemKind::InvalidValue,
                    invalid.into_message(),
                ));
                License::Ask
            }
        },
        LicenseDraft::Edition(id) => match lists::edition(id.trim()) {
            Some(edition) => edition.generic_key.parse().map_or(License::Ask, License::Key),
            None => {
                let known: Vec<_> = lists::editions().iter().map(|edition| edition.id).collect();
                problems.push(Problem::new(
                    "install.license.edition",
                    ProblemKind::UnknownEdition,
                    Message::new(
                        format!("unknown edition \"{id}\"; known editions: {}", known.join(", ")),
                        format!("édition inconnue \"{id}\" ; éditions possibles : {}", known.join(", ")),
                    ),
                ));
                License::Ask
            }
        },
    }
}

fn accounts(drafts: &[AccountDraft], bypass: Bypass, problems: &mut Vec<Problem>) -> Option<Accounts> {
    let before = problems.len();

    if drafts.is_empty() {
        return Some(if bypass.microsoft_account {
            Accounts::AskLocal
        } else {
            Accounts::Microsoft
        });
    }

    let mut list = Vec::new();
    let mut seen = BTreeSet::new();
    for (rank, draft) in drafts.iter().enumerate() {
        match draft.name.parse::<AccountName>() {
            Ok(name) => {
                // Windows does not distinguish the case of account names
                if !seen.insert(name.as_str().to_lowercase()) {
                    problems.push(Problem::new(
                        format!("install.accounts[{rank}].name"),
                        ProblemKind::DuplicateAccount,
                        Message::new(
                            format!("account \"{name}\" is declared twice"),
                            format!("le compte \"{name}\" est déclaré deux fois"),
                        ),
                    ));
                }
                list.push(LocalUser {
                    name,
                    password: EncodedPassword::from_plain(&draft.password),
                    admin: draft.admin,
                });
            }
            Err(invalid) => problems.push(Problem::new(
                format!("install.accounts[{rank}].name"),
                ProblemKind::InvalidValue,
                invalid.into_message(),
            )),
        }
    }
    if !drafts.iter().any(|draft| draft.admin) {
        problems.push(Problem::new(
            "install.accounts",
            ProblemKind::NoAdministrator,
            Message::new(
                "no account is an administrator: at least one is needed",
                "aucun compte n'est administrateur : il en faut au moins un",
            ),
        ));
    }
    let automatic: Vec<usize> = drafts
        .iter()
        .enumerate()
        .filter(|(_, draft)| draft.autologon)
        .map(|(rank, _)| rank)
        .collect();
    if automatic.len() > 1 {
        problems.push(Problem::new(
            "install.accounts",
            ProblemKind::SeveralAutologons,
            Message::new(
                "only one account can sign in automatically: several ask for it",
                "une seule session peut s'ouvrir automatiquement : plusieurs comptes le demandent",
            ),
        ));
    }

    (problems.len() == before).then(|| {
        Accounts::Local(LocalAccounts {
            list,
            autologon: automatic.first().copied(),
        })
    })
}

fn across(
    draft: &Draft,
    computer_name: Option<&ComputerName>,
    programs: &[ProgramId],
    scripts: &[Script],
    problems: &mut Vec<Problem>,
) {
    for (rank, account) in draft.install.accounts.iter().enumerate() {
        let name = account.name.trim();
        // Windows rejects an account named like the computer
        if computer_name.is_some_and(|computer| computer.as_str().eq_ignore_ascii_case(name)) {
            problems.push(Problem::new(
                format!("install.accounts[{rank}].name"),
                ProblemKind::InvalidValue,
                Message::new(
                    format!("account \"{name}\" has the same name as the computer, which Windows rejects"),
                    format!("le compte \"{name}\" porte le nom du PC : Windows le refuse"),
                ),
            ));
        }
        // FirstLogonCommands does not run for a non-administrator account
        let at_first_logon = !programs.is_empty() || scripts.iter().any(|script| script.moment == Moment::FirstLogon);
        if account.autologon && !account.admin && at_first_logon {
            problems.push(Problem::new(
                format!("install.accounts[{rank}].autologon"),
                ProblemKind::AutologonNotAdministrator,
                Message::new(
                    format!(
                        "\"{name}\" signs in automatically but is not an administrator: \
                         first-logon programs and scripts would not run there"
                    ),
                    format!(
                        "la session de \"{name}\" s'ouvre seule mais ce compte n'est pas administrateur : \
                         les programmes et les scripts de première session ne s'y lanceraient pas"
                    ),
                ),
            ));
        }
    }
}

fn steps(draft: &Draft, problems: &mut Vec<Problem>) -> Vec<Step> {
    let mut chosen: BTreeMap<&str, Step> = BTreeMap::new();
    for (id, position_id) in &draft.choices {
        let field = format!("choices.{id}");
        let Some(row) = catalogue::row(id) else {
            problems.push(Problem::new(
                field,
                ProblemKind::UnknownRow,
                Message::new("unknown row", "fiche inconnue"),
            ));
            continue;
        };
        let Some(position) = row.position(position_id) else {
            let known: Vec<_> = row.positions.iter().map(|position| position.id).collect();
            problems.push(
                Problem::new(
                    field,
                    ProblemKind::UnknownPosition,
                    Message::new(
                        format!(
                            "unknown position \"{position_id}\"; known positions: {}",
                            known.join(", ")
                        ),
                        format!(
                            "position inconnue \"{position_id}\" ; positions possibles : {}",
                            known.join(", ")
                        ),
                    ),
                )
                .about(row),
            );
            continue;
        };
        if position.effects.is_empty() {
            continue;
        }
        chosen.insert(row.id, Step { row, position });
    }

    // catalogue order, not input order
    let steps: Vec<Step> = catalogue::catalogue()
        .iter()
        .filter_map(|row| chosen.get(row.id).copied())
        .collect();
    conflicts(&steps, problems);
    steps
}

fn conflicts(steps: &[Step], problems: &mut Vec<Problem>) {
    let mut wanted: BTreeMap<_, (&Step, &Effect)> = BTreeMap::new();
    for step in steps {
        for effect in step.position.effects {
            if effect.target() == crate::effect::Target::Run {
                continue;
            }
            match wanted.get(&effect.target()) {
                Some((other, previous)) if *previous != effect => problems.push(
                    Problem::new(
                        format!("choices.{}", step.row.id),
                        ProblemKind::Conflict { with: other.row },
                        Message::new(
                            format!(
                                "conflicts with \"{}\" ({}): both set {}",
                                other.row.label.get(Lang::En),
                                other.row.id,
                                effect.describe_target(Lang::En)
                            ),
                            format!(
                                "contredit la fiche \"{}\" ({}) : les deux règlent {}",
                                other.row.label.get(Lang::Fr),
                                other.row.id,
                                effect.describe_target(Lang::Fr)
                            ),
                        ),
                    )
                    .about(step.row),
                ),
                Some(_) => {}
                None => {
                    wanted.insert(effect.target(), (step, effect));
                }
            }
        }
    }
}

fn programs(drafts: &[String], problems: &mut Vec<Problem>) -> Vec<ProgramId> {
    let mut programs: Vec<ProgramId> = Vec::new();
    for (rank, draft) in drafts.iter().enumerate() {
        match draft.parse::<ProgramId>() {
            Ok(program)
                if programs
                    .iter()
                    .any(|known| known.as_str().eq_ignore_ascii_case(program.as_str())) => {}
            Ok(program) => programs.push(program),
            Err(invalid) => problems.push(Problem::new(
                format!("programs[{rank}]"),
                ProblemKind::InvalidValue,
                invalid.into_message(),
            )),
        }
    }
    programs
}

const RESERVED_SCRIPT_NAME: &str = "autounattend";

fn scripts(drafts: &[ScriptDraft], problems: &mut Vec<Problem>) -> Vec<Script> {
    let mut scripts = Vec::new();
    let mut seen = BTreeSet::new();
    for (rank, draft) in drafts.iter().enumerate() {
        let name = draft.name.trim();
        let field = format!("scripts[{rank}].name");
        let allowed = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        if name.is_empty() {
            problems.push(Problem::new(
                field,
                ProblemKind::InvalidValue,
                Message::new("the script name is empty", "le nom du script est vide"),
            ));
        } else if name.len() > 64 || !name.chars().all(allowed) {
            problems.push(Problem::new(
                field, ProblemKind::InvalidValue,
                Message::new(
                    format!("\"{name}\": only ASCII letters, digits, hyphens and underscores are allowed (64 at most)"),
                    format!("le nom \"{name}\" n'est fait que de lettres sans accent, chiffres, tirets et traits bas (64 au plus)"),
                ),
            ));
        } else if name.eq_ignore_ascii_case(RESERVED_SCRIPT_NAME)
            || DEVICE_NAMES.contains(&name.to_ascii_lowercase().as_str())
        {
            problems.push(Problem::new(
                field,
                ProblemKind::InvalidValue,
                Message::new(
                    format!("the name \"{name}\" is reserved"),
                    format!("le nom \"{name}\" est réservé"),
                ),
            ));
        } else if !seen.insert((name.to_lowercase(), draft.kind.extension())) {
            problems.push(Problem::new(
                field,
                ProblemKind::DuplicateScript,
                Message::new(
                    format!("script \"{name}.{}\" is declared twice", draft.kind.extension()),
                    format!("le script \"{name}.{}\" est déclaré deux fois", draft.kind.extension()),
                ),
            ));
        }
        if draft.content.trim().is_empty() {
            problems.push(Problem::new(
                format!("scripts[{rank}].content"),
                ProblemKind::EmptyScript,
                Message::new("the script is empty", "le script est vide"),
            ));
        }
        scripts.push(Script {
            name: name.to_owned(),
            moment: draft.moment,
            kind: draft.kind,
            content: draft.content.clone(),
        });
    }
    scripts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::position::{AUTOMATIC, DISABLED, OFF, ON, REMOVE};

    fn account(name: &str, admin: bool, autologon: bool) -> AccountDraft {
        AccountDraft {
            name: name.into(),
            password: String::new(),
            admin,
            autologon,
        }
    }

    fn fields(problems: &Problems) -> Vec<&str> {
        problems.iter().map(Problem::field).collect()
    }

    #[test]
    fn empty_draft() {
        let config = Config::try_from(&Draft::default()).unwrap();
        assert_eq!(config.accounts, Accounts::Microsoft);
        assert_eq!(config.license, License::Ask);
        assert_eq!(config.choices().count(), 0);
    }

    #[test]
    fn all_problems_reported() {
        let mut draft = Draft::default();
        draft.install.language = "xx-XX".into();
        draft.install.computer_name = "name with spaces".into();
        draft.install.license = LicenseDraft::Edition("ultimate".into());
        draft.install.accounts = vec![
            account("Camille", false, true),
            account("camille", false, true),
            account("a/b", false, false),
        ];
        draft.set("no-such-row", ON);
        draft.set("dark-mode", "maybe");
        draft.programs.push("Mozilla Firefox".into());
        draft.scripts.push(ScriptDraft {
            name: "my script".into(),
            ..Default::default()
        });

        let problems = Config::try_from(&draft).unwrap_err();
        assert_eq!(
            fields(&problems),
            [
                "install.language",
                "install.computer_name",
                "install.license.edition",
                "install.accounts[1].name",
                "install.accounts[2].name",
                "install.accounts",
                "install.accounts",
                "choices.dark-mode",
                "choices.no-such-row",
                "programs[0]",
                "scripts[0].name",
                "scripts[0].content",
                "install.accounts[0].autologon",
                "install.accounts[1].autologon",
            ]
        );
    }

    #[test]
    fn autologon_account() {
        let mut draft = Draft::default();
        draft.install.accounts = vec![account("Camille", true, false), account("Zoe", false, true)];
        let config = Config::try_from(&draft).unwrap();
        let Accounts::Local(accounts) = &config.accounts else {
            panic!("local accounts expected")
        };
        assert_eq!(accounts.autologon().unwrap().name.as_str(), "Zoe");
        assert_eq!(accounts.iter().count(), 2);
    }

    #[test]
    fn bypass_without_account() {
        let mut draft = Draft::default();
        draft.bypass.microsoft_account = true;
        assert_eq!(Config::try_from(&draft).unwrap().accounts, Accounts::AskLocal);
    }

    #[test]
    fn edition_generic_key() {
        let mut draft = Draft::default();
        draft.install.license = LicenseDraft::Edition("pro".into());
        let License::Key(key) = Config::try_from(&draft).unwrap().license else {
            panic!("key expected")
        };
        assert_eq!(key.as_str(), "VK7JG-NPHTM-C97JM-9MPGT-3V66T");
    }

    #[test]
    fn steps_in_catalogue_order() {
        let mut draft = Draft::default();
        draft.set("dark-mode", ON);
        draft.set("paint", REMOVE);
        let config = Config::try_from(&draft).unwrap();
        let ids: Vec<_> = config.choices().map(|(row, _)| row.id).collect();
        assert_eq!(ids, ["paint", "dark-mode"]);
    }

    #[test]
    fn noop_origin_skipped() {
        let mut draft = Draft::default();
        // Default is On, and only the Off position has an effect
        draft.set("task-view-button", ON);
        assert_eq!(Config::try_from(&draft).unwrap().choices().count(), 0);
    }

    #[test]
    fn conflicting_rows() {
        let mut draft = Draft::default();
        draft.set("everything-used-by-xbox", REMOVE);
        draft.set("XblGameSave", AUTOMATIC);
        let problems = Config::try_from(&draft).unwrap_err();
        assert_eq!(fields(&problems), ["choices.XblGameSave"]);
        assert!(
            problems
                .iter()
                .next()
                .unwrap()
                .message(Lang::En)
                .contains("the service XblGameSave")
        );
    }

    #[test]
    fn agreeing_rows() {
        let mut draft = Draft::default();
        draft.set("everything-used-by-xbox", REMOVE);
        draft.set("xbox-app", REMOVE);
        draft.set("XblGameSave", DISABLED);
        assert_eq!(Config::try_from(&draft).unwrap().choices().count(), 3);
    }

    #[test]
    fn hibernation_vs_fast_startup() {
        let mut draft = Draft::default();
        draft.set("hibernate", OFF);
        draft.set("fast-startup", ON);
        assert!(Config::try_from(&draft).is_err());
    }
}
