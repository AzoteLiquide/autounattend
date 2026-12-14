//! Built-in lists: languages, keyboards, time zones and Windows 11 editions.

use crate::text::{Text, t};

/// An entry of a list: the identifier Windows expects and the name to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[non_exhaustive]
pub struct Entry {
    /// The identifier Windows expects.
    pub id: &'static str,
    /// The name to show.
    pub label: Text,
}

const fn entry(id: &'static str, en: &'static str, fr: &'static str) -> Entry {
    Entry { id, label: t(en, fr) }
}

// a time zone is shown under the same name in every language
const fn zone(id: &'static str, name: &'static str) -> Entry {
    Entry {
        id,
        label: t(name, name),
    }
}

/// The 38 languages Windows 11 is fully translated into.
///
/// ```
/// assert!(autounattend::languages().iter().any(|language| language.id == "fr-FR"));
/// ```
#[must_use]
pub fn languages() -> &'static [Entry] {
    LANGUAGES
}

const LANGUAGES: &[Entry] = &[
    entry("de-DE", "German", "Allemand"),
    entry("en-US", "English (United States)", "Anglais (États-Unis)"),
    entry("en-GB", "English (United Kingdom)", "Anglais (Royaume-Uni)"),
    entry("ar-SA", "Arabic", "Arabe"),
    entry("bg-BG", "Bulgarian", "Bulgare"),
    entry("zh-CN", "Chinese (Simplified)", "Chinois simplifié"),
    entry("zh-TW", "Chinese (Traditional)", "Chinois traditionnel"),
    entry("ko-KR", "Korean", "Coréen"),
    entry("hr-HR", "Croatian", "Croate"),
    entry("da-DK", "Danish", "Danois"),
    entry("es-ES", "Spanish (Spain)", "Espagnol (Espagne)"),
    entry("es-MX", "Spanish (Mexico)", "Espagnol (Mexique)"),
    entry("et-EE", "Estonian", "Estonien"),
    entry("fi-FI", "Finnish", "Finnois"),
    entry("fr-CA", "French (Canada)", "Français (Canada)"),
    entry("fr-FR", "French (France)", "Français (France)"),
    entry("el-GR", "Greek", "Grec"),
    entry("he-IL", "Hebrew", "Hébreu"),
    entry("hu-HU", "Hungarian", "Hongrois"),
    entry("it-IT", "Italian", "Italien"),
    entry("ja-JP", "Japanese", "Japonais"),
    entry("lv-LV", "Latvian", "Letton"),
    entry("lt-LT", "Lithuanian", "Lituanien"),
    entry("nl-NL", "Dutch", "Néerlandais"),
    entry("nb-NO", "Norwegian (Bokmål)", "Norvégien (bokmål)"),
    entry("pl-PL", "Polish", "Polonais"),
    entry("pt-BR", "Portuguese (Brazil)", "Portugais (Brésil)"),
    entry("pt-PT", "Portuguese (Portugal)", "Portugais (Portugal)"),
    entry("ro-RO", "Romanian", "Roumain"),
    entry("ru-RU", "Russian", "Russe"),
    entry("sr-Latn-RS", "Serbian (Latin)", "Serbe (latin)"),
    entry("sk-SK", "Slovak", "Slovaque"),
    entry("sl-SI", "Slovenian", "Slovène"),
    entry("sv-SE", "Swedish", "Suédois"),
    entry("cs-CZ", "Czech", "Tchèque"),
    entry("th-TH", "Thai", "Thaï"),
    entry("tr-TR", "Turkish", "Turc"),
    entry("uk-UA", "Ukrainian", "Ukrainien"),
];

/// Common keyboard layouts.
///
/// The identifier combines the input language and the layout, as Windows expects it in
/// `InputLocale`. A layout missing from this list stays usable if it has this form.
///
/// ```
/// use autounattend::Lang;
///
/// let azerty = autounattend::keyboards().iter().find(|keyboard| keyboard.id == "040c:0000040c");
/// assert_eq!(azerty.unwrap().label.get(Lang::En), "French (AZERTY)");
/// ```
#[must_use]
pub fn keyboards() -> &'static [Entry] {
    KEYBOARDS
}

const KEYBOARDS: &[Entry] = &[
    entry("040c:0000040c", "French (AZERTY)", "Français (AZERTY)"),
    entry(
        "040c:0001040c",
        "French (AZERTY standard)",
        "Français (AZERTY standard)",
    ),
    entry("040c:0002040c", "French (BEPO)", "Français (BÉPO)"),
    entry("080c:0000080c", "Belgian (French)", "Belge (français)"),
    entry("080c:0001080c", "Belgian (Comma)", "Belge (virgule)"),
    entry("0813:00000813", "Belgian (Period)", "Belge (point)"),
    entry("100c:0000100c", "Swiss French", "Suisse (français)"),
    entry("0807:00000807", "Swiss German", "Suisse (allemand)"),
    entry("046e:0000046e", "Luxembourgish", "Luxembourgeois"),
    entry("0c0c:00001009", "Canadian French", "Canadien français"),
    entry(
        "0c0c:00000c0c",
        "Canadian French (Legacy)",
        "Canadien français (ancien)",
    ),
    entry(
        "0c0c:00011009",
        "Canadian Multilingual Standard",
        "Canadien multilingue standard",
    ),
    entry("0409:00000409", "US", "États-Unis (QWERTY)"),
    entry(
        "0409:00020409",
        "United States-International",
        "États-Unis international",
    ),
    entry("0409:00010409", "United States-Dvorak", "États-Unis (Dvorak)"),
    entry("0809:00000809", "United Kingdom", "Royaume-Uni"),
    entry("1809:00001809", "Irish", "Irlandais"),
    entry("0407:00000407", "German", "Allemand"),
    entry("0c0a:0000040a", "Spanish", "Espagnol"),
    entry("080a:0000080a", "Latin American", "Espagnol (Amérique latine)"),
    entry("0410:00000410", "Italian", "Italien"),
    entry("0816:00000816", "Portuguese", "Portugais"),
    entry(
        "0416:00000416",
        "Portuguese (Brazilian ABNT)",
        "Portugais (Brésil ABNT)",
    ),
    entry("0413:00000413", "Dutch", "Néerlandais"),
    entry("0406:00000406", "Danish", "Danois"),
    entry("0414:00000414", "Norwegian", "Norvégien"),
    entry("041d:0000041d", "Swedish", "Suédois"),
    entry("040b:0000040b", "Finnish", "Finnois"),
    entry("040f:0000040f", "Icelandic", "Islandais"),
    entry("0415:00000415", "Polish (Programmers)", "Polonais (programmeurs)"),
    entry("0405:00000405", "Czech", "Tchèque"),
    entry("041b:0000041b", "Slovak", "Slovaque"),
    entry("040e:0000040e", "Hungarian", "Hongrois"),
    entry("0418:00010418", "Romanian (Standard)", "Roumain (standard)"),
    entry("0402:00030402", "Bulgarian", "Bulgare"),
    entry("041a:0000041a", "Croatian", "Croate"),
    entry("0424:00000424", "Slovenian", "Slovène"),
    entry("0425:00000425", "Estonian", "Estonien"),
    entry("0426:00020426", "Latvian", "Letton"),
    entry("0427:00010427", "Lithuanian", "Lituanien"),
    entry("0408:00000408", "Greek", "Grec"),
    entry("041f:0000041f", "Turkish Q", "Turc (Q)"),
    entry("041f:0001041f", "Turkish F", "Turc (F)"),
    entry("0419:00000419", "Russian", "Russe"),
    entry("0422:00020422", "Ukrainian (Enhanced)", "Ukrainien (étendu)"),
    entry("040d:0000040d", "Hebrew", "Hébreu"),
    entry("0401:00000401", "Arabic (101)", "Arabe (101)"),
];

/// The Windows time zones.
///
/// The identifier is Windows' own; the name is the reference city, in the usual
/// `Continent/City` notation. The table comes from Unicode's CLDR data (`windowsZones`, version 49).
///
/// ```
/// use autounattend::Lang;
///
/// let paris = autounattend::time_zones().iter().find(|zone| zone.label.get(Lang::En) == "Europe/Paris");
/// assert_eq!(paris.unwrap().id, "Romance Standard Time");
/// ```
#[must_use]
pub fn time_zones() -> &'static [Entry] {
    TIME_ZONES
}

const TIME_ZONES: &[Entry] = &[
    zone("AUS Central Standard Time", "Australia/Darwin"),
    zone("AUS Eastern Standard Time", "Australia/Sydney"),
    zone("Afghanistan Standard Time", "Asia/Kabul"),
    zone("Alaskan Standard Time", "America/Anchorage"),
    zone("Alberta Standard Time", "America/Edmonton"),
    zone("Aleutian Standard Time", "America/Adak"),
    zone("Altai Standard Time", "Asia/Barnaul"),
    zone("Arab Standard Time", "Asia/Riyadh"),
    zone("Arabian Standard Time", "Asia/Dubai"),
    zone("Arabic Standard Time", "Asia/Baghdad"),
    zone("Argentina Standard Time", "America/Buenos_Aires"),
    zone("Astrakhan Standard Time", "Europe/Astrakhan"),
    zone("Atlantic Standard Time", "America/Halifax"),
    zone("Aus Central W. Standard Time", "Australia/Eucla"),
    zone("Azerbaijan Standard Time", "Asia/Baku"),
    zone("Azores Standard Time", "Atlantic/Azores"),
    zone("Bahia Standard Time", "America/Bahia"),
    zone("Bangladesh Standard Time", "Asia/Dhaka"),
    zone("Belarus Standard Time", "Europe/Minsk"),
    zone("Bougainville Standard Time", "Pacific/Bougainville"),
    zone("British Columbia Standard Time", "America/Vancouver"),
    zone("Canada Central Standard Time", "America/Regina"),
    zone("Cape Verde Standard Time", "Atlantic/Cape_Verde"),
    zone("Caucasus Standard Time", "Asia/Yerevan"),
    zone("Cen. Australia Standard Time", "Australia/Adelaide"),
    zone("Central America Standard Time", "America/Guatemala"),
    zone("Central Asia Standard Time", "Asia/Bishkek"),
    zone("Central Brazilian Standard Time", "America/Cuiaba"),
    zone("Central Europe Standard Time", "Europe/Budapest"),
    zone("Central European Standard Time", "Europe/Warsaw"),
    zone("Central Pacific Standard Time", "Pacific/Guadalcanal"),
    zone("Central Standard Time", "America/Chicago"),
    zone("Central Standard Time (Mexico)", "America/Mexico_City"),
    zone("Chatham Islands Standard Time", "Pacific/Chatham"),
    zone("China Standard Time", "Asia/Shanghai"),
    zone("Cuba Standard Time", "America/Havana"),
    zone("Dateline Standard Time", "Etc/GMT+12"),
    zone("E. Africa Standard Time", "Africa/Nairobi"),
    zone("E. Australia Standard Time", "Australia/Brisbane"),
    zone("E. Europe Standard Time", "Europe/Chisinau"),
    zone("E. South America Standard Time", "America/Sao_Paulo"),
    zone("Easter Island Standard Time", "Pacific/Easter"),
    zone("Eastern Standard Time", "America/New_York"),
    zone("Eastern Standard Time (Mexico)", "America/Cancun"),
    zone("Egypt Standard Time", "Africa/Cairo"),
    zone("Ekaterinburg Standard Time", "Asia/Yekaterinburg"),
    zone("FLE Standard Time", "Europe/Kiev"),
    zone("Fiji Standard Time", "Pacific/Fiji"),
    zone("GMT Standard Time", "Europe/London"),
    zone("GTB Standard Time", "Europe/Bucharest"),
    zone("Georgian Standard Time", "Asia/Tbilisi"),
    zone("Greenland Standard Time", "America/Godthab"),
    zone("Greenwich Standard Time", "Atlantic/Reykjavik"),
    zone("Haiti Standard Time", "America/Port-au-Prince"),
    zone("Hawaiian Standard Time", "Pacific/Honolulu"),
    zone("India Standard Time", "Asia/Calcutta"),
    zone("Iran Standard Time", "Asia/Tehran"),
    zone("Israel Standard Time", "Asia/Jerusalem"),
    zone("Jordan Standard Time", "Asia/Amman"),
    zone("Kaliningrad Standard Time", "Europe/Kaliningrad"),
    zone("Korea Standard Time", "Asia/Seoul"),
    zone("Libya Standard Time", "Africa/Tripoli"),
    zone("Line Islands Standard Time", "Pacific/Kiritimati"),
    zone("Lord Howe Standard Time", "Australia/Lord_Howe"),
    zone("Magadan Standard Time", "Asia/Magadan"),
    zone("Magallanes Standard Time", "America/Punta_Arenas"),
    zone("Manitoba Standard Time", "America/Winnipeg"),
    zone("Marquesas Standard Time", "Pacific/Marquesas"),
    zone("Mauritius Standard Time", "Indian/Mauritius"),
    zone("Middle East Standard Time", "Asia/Beirut"),
    zone("Montevideo Standard Time", "America/Montevideo"),
    zone("Morocco Standard Time", "Africa/Casablanca"),
    zone("Mountain Standard Time", "America/Denver"),
    zone("Mountain Standard Time (Mexico)", "America/Mazatlan"),
    zone("Myanmar Standard Time", "Asia/Rangoon"),
    zone("N. Central Asia Standard Time", "Asia/Novosibirsk"),
    zone("Namibia Standard Time", "Africa/Windhoek"),
    zone("Nepal Standard Time", "Asia/Katmandu"),
    zone("New Zealand Standard Time", "Pacific/Auckland"),
    zone("Newfoundland Standard Time", "America/St_Johns"),
    zone("Norfolk Standard Time", "Pacific/Norfolk"),
    zone("North Asia East Standard Time", "Asia/Irkutsk"),
    zone("North Asia Standard Time", "Asia/Krasnoyarsk"),
    zone("North Korea Standard Time", "Asia/Pyongyang"),
    zone("Omsk Standard Time", "Asia/Omsk"),
    zone("Pacific SA Standard Time", "America/Santiago"),
    zone("Pacific Standard Time", "America/Los_Angeles"),
    zone("Pacific Standard Time (Mexico)", "America/Tijuana"),
    zone("Pakistan Standard Time", "Asia/Karachi"),
    zone("Paraguay Standard Time", "America/Asuncion"),
    zone("Qyzylorda Standard Time", "Asia/Qyzylorda"),
    zone("Romance Standard Time", "Europe/Paris"),
    zone("Russia Time Zone 10", "Asia/Srednekolymsk"),
    zone("Russia Time Zone 11", "Asia/Kamchatka"),
    zone("Russia Time Zone 3", "Europe/Samara"),
    zone("Russian Standard Time", "Europe/Moscow"),
    zone("SA Eastern Standard Time", "America/Cayenne"),
    zone("SA Pacific Standard Time", "America/Bogota"),
    zone("SA Western Standard Time", "America/La_Paz"),
    zone("SE Asia Standard Time", "Asia/Bangkok"),
    zone("Saint Pierre Standard Time", "America/Miquelon"),
    zone("Sakhalin Standard Time", "Asia/Sakhalin"),
    zone("Samoa Standard Time", "Pacific/Apia"),
    zone("Sao Tome Standard Time", "Africa/Sao_Tome"),
    zone("Saratov Standard Time", "Europe/Saratov"),
    zone("Singapore Standard Time", "Asia/Singapore"),
    zone("South Africa Standard Time", "Africa/Johannesburg"),
    zone("South Sudan Standard Time", "Africa/Juba"),
    zone("Sri Lanka Standard Time", "Asia/Colombo"),
    zone("Sudan Standard Time", "Africa/Khartoum"),
    zone("Syria Standard Time", "Asia/Damascus"),
    zone("Taipei Standard Time", "Asia/Taipei"),
    zone("Tasmania Standard Time", "Australia/Hobart"),
    zone("Tocantins Standard Time", "America/Araguaina"),
    zone("Tokyo Standard Time", "Asia/Tokyo"),
    zone("Tomsk Standard Time", "Asia/Tomsk"),
    zone("Tonga Standard Time", "Pacific/Tongatapu"),
    zone("Transbaikal Standard Time", "Asia/Chita"),
    zone("Turkey Standard Time", "Europe/Istanbul"),
    zone("Turks And Caicos Standard Time", "America/Grand_Turk"),
    zone("US Eastern Standard Time", "America/Indianapolis"),
    zone("US Mountain Standard Time", "America/Phoenix"),
    zone("UTC", "Etc/UTC"),
    zone("UTC+12", "Etc/GMT-12"),
    zone("UTC+13", "Etc/GMT-13"),
    zone("UTC-02", "Etc/GMT+2"),
    zone("UTC-08", "Etc/GMT+8"),
    zone("UTC-09", "Etc/GMT+9"),
    zone("UTC-11", "Etc/GMT+11"),
    zone("Ulaanbaatar Standard Time", "Asia/Ulaanbaatar"),
    zone("Venezuela Standard Time", "America/Caracas"),
    zone("Vladivostok Standard Time", "Asia/Vladivostok"),
    zone("Volgograd Standard Time", "Europe/Volgograd"),
    zone("W. Australia Standard Time", "Australia/Perth"),
    zone("W. Central Africa Standard Time", "Africa/Lagos"),
    zone("W. Europe Standard Time", "Europe/Berlin"),
    zone("W. Mongolia Standard Time", "Asia/Hovd"),
    zone("West Asia Standard Time", "Asia/Tashkent"),
    zone("West Bank Standard Time", "Asia/Hebron"),
    zone("West Pacific Standard Time", "Pacific/Port_Moresby"),
    zone("Yakutsk Standard Time", "Asia/Yakutsk"),
    zone("Yukon Standard Time", "America/Whitehorse"),
];

/// A Windows 11 edition and its generic key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Edition {
    /// The edition identifier in an answer file.
    pub id: &'static str,
    /// The name to show.
    pub label: Text,
    /// Microsoft's generic key for this edition.
    pub generic_key: &'static str,
}

const fn declare(id: &'static str, label: Text, generic_key: &'static str) -> Edition {
    Edition { id, label, generic_key }
}

/// The Windows 11 editions an installation can choose from.
///
/// ```
/// assert!(autounattend::editions().iter().any(|edition| edition.id == "home"));
/// ```
#[must_use]
pub fn editions() -> &'static [Edition] {
    EDITIONS
}

/// The edition with this identifier.
///
/// ```
/// use autounattend::Lang;
///
/// let pro = autounattend::edition("pro").unwrap();
/// assert_eq!(pro.label.get(Lang::En), "Pro");
/// ```
#[must_use]
pub fn edition(id: &str) -> Option<&'static Edition> {
    EDITIONS.iter().find(|edition| edition.id == id)
}

const EDITIONS: &[Edition] = &[
    declare("home", t("Home", "Famille"), "YTMG3-N6DKC-DKB77-7M9GH-8HVX7"),
    declare("home_n", t("Home N", "Famille N"), "4CPRK-NM3K3-X6XXQ-RXX86-WXCHW"),
    declare(
        "home_single",
        t("Home Single Language", "Famille unilingue"),
        "BT79Q-G7N6G-PGBYW-4YWX6-6F4BT",
    ),
    declare("pro", t("Pro", "Professionnel"), "VK7JG-NPHTM-C97JM-9MPGT-3V66T"),
    declare("pro_n", t("Pro N", "Professionnel N"), "2B87N-8KFHP-DKV6R-Y2C8J-PKCKT"),
    declare(
        "pro_workstations",
        t("Pro for Workstations", "Professionnel pour les Stations de travail"),
        "DXG7C-N36C4-C4HTG-X4T3X-2YV77",
    ),
    declare(
        "pro_workstations_n",
        t("Pro N for Workstations", "Professionnel N pour les Stations de travail"),
        "WYPNQ-8C467-V2W6J-TX4WX-WT2RQ",
    ),
    declare(
        "pro_education",
        t("Pro Education", "Professionnel Éducation"),
        "8PTT6-RNW4C-6V7J2-C2D3X-MHBPB",
    ),
    declare(
        "pro_education_n",
        t("Pro Education N", "Professionnel Éducation N"),
        "GJTYN-HDMQY-FRR76-HVGC7-QPF8P",
    ),
    declare(
        "education",
        t("Education", "Éducation"),
        "YNMGQ-8RYV3-4PGQ3-C8XTP-7CFBY",
    ),
    declare(
        "education_n",
        t("Education N", "Éducation N"),
        "84NGF-MHBT6-FXBX8-QWJK7-DRR8H",
    ),
    declare(
        "enterprise",
        t("Enterprise", "Entreprise"),
        "XGVPP-NMH47-7TTHJ-W3FW7-8HV2C",
    ),
    declare(
        "enterprise_n",
        t("Enterprise N", "Entreprise N"),
        "WGGHN-J84D6-QYCPR-T7PJ7-X766F",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn unique(ids: impl Iterator<Item = &'static str>) -> bool {
        let all: Vec<_> = ids.collect();
        all.iter().collect::<BTreeSet<_>>().len() == all.len()
    }

    #[test]
    fn identifiers_are_unique() {
        assert!(unique(languages().iter().map(|entry| entry.id)));
        assert!(unique(keyboards().iter().map(|entry| entry.id)));
        assert!(unique(time_zones().iter().map(|entry| entry.id)));
        assert!(unique(editions().iter().map(|entry| entry.id)));
    }

    #[test]
    fn listed_values_parse() {
        for language in languages() {
            assert!(language.id.parse::<crate::Language>().is_ok(), "{}", language.id);
        }
        for keyboard in keyboards() {
            assert!(keyboard.id.parse::<crate::Keyboard>().is_ok(), "{}", keyboard.id);
        }
        for zone in time_zones() {
            assert!(zone.id.parse::<crate::TimeZone>().is_ok(), "{}", zone.id);
        }
        for edition in editions() {
            assert!(
                edition.generic_key.parse::<crate::ProductKey>().is_ok(),
                "{}",
                edition.id
            );
        }
    }
}
