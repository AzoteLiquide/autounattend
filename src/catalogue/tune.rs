//! "Tune" screen:

use super::Tab::{self, Gaming, Hardware, Security, Updates};
use super::builder::{RowBuilder, collect, select, toggle};
use crate::catalogue::Row;
use crate::effect::RegValue::{Dword, Sz};
use crate::effect::{machine, run, run_setting, user};
use crate::text::{Text, t};

const POWER: Text = t("Power", "Alimentation");
const NETWORK: Text = t("Network and devices", "Réseau et périphériques");
const STORAGE: Text = t("Storage and crashes", "Stockage et pannes");
const GAME: Text = t("Gaming", "Jeu");
const COMFORT: Text = t("Comfort", "Confort");
const UPDATES: Text = t("Updates", "Mises à jour");
const DEFENDER: Text = t("Microsoft Defender", "Microsoft Defender");
const ACCESS: Text = t("Accounts and remote access", "Comptes et accès à distance");

const SESSION_POWER: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Power";
const POWER_SCHEMES: &str = r"SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes";
const CRASH_CONTROL: &str = r"SYSTEM\CurrentControlSet\Control\CrashControl";
const WINDOWS_UPDATE: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate";
const AUTOMATIC_UPDATES: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU";
const UPDATE_SETTINGS: &str = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
const SYSTEM_POLICIES: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
const EDGE_POLICY: &str = r"SOFTWARE\Policies\Microsoft\Edge";
const TCPIP6: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters";

fn setting(
    tab: Tab,
    id: &'static str,
    label: Text,
    key: &'static str,
    name: &'static str,
    yes: u32,
    no: u32,
) -> RowBuilder {
    toggle(tab, id, label)
        .on([machine(key, name, Dword(yes))])
        .off([machine(key, name, Dword(no))])
}

fn preference(
    tab: Tab,
    id: &'static str,
    label: Text,
    key: &'static str,
    name: &'static str,
    yes: u32,
    no: u32,
) -> RowBuilder {
    toggle(tab, id, label)
        .on([user(key, name, Dword(yes))])
        .off([user(key, name, Dword(no))])
}

fn text_preference(
    tab: Tab,
    id: &'static str,
    label: Text,
    key: &'static str,
    name: &'static str,
    yes: &'static str,
    no: &'static str,
) -> RowBuilder {
    toggle(tab, id, label)
        .on([user(key, name, Sz(yes))])
        .off([user(key, name, Sz(no))])
}

pub(super) fn rows() -> Vec<Row> {
    collect(
        hardware()
            .into_iter()
            .chain(gaming())
            .chain(updates())
            .chain(security()),
    )
}

fn hardware() -> Vec<RowBuilder> {
    // Microsoft power policies: button action, sleep delay
    const POWER_BUTTON: &str = r"SOFTWARE\Policies\Microsoft\Power\PowerSettings\7648EFA3-DD9C-4E3E-B566-50F929386280";
    const SLEEP_TIMEOUT: &str = r"SOFTWARE\Policies\Microsoft\Power\PowerSettings\29F6C1DB-86DA-48C5-9FDB-F2B67B1F44DA";
    // Power settings without a policy: subgroup then setting, for powercfg
    const WIFI: [&str; 2] = [
        "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1",
        "12bbebe6-58d6-4636-95bb-3217ef867c1a",
    ];
    const USB: [&str; 2] = [
        "2a737441-1930-4402-8d77-b2bebba308a3",
        "48e6b7a6-50f5-4782-a5d4-53bb8f07e226",
    ];
    vec![
        // Power
        setting(
            Hardware,
            "fast-startup",
            t("Fast startup", "Démarrage rapide"),
            SESSION_POWER,
            "HiberbootEnabled",
            1,
            0,
        )
        .card(POWER)
        .origin_on(),
        toggle(Hardware, "hibernate", t("Hibernate", "Veille prolongée"))
            .card(POWER)
            .note(t(
                "Off: also turns off fast startup.",
                "Non : coupe aussi le démarrage rapide.",
            ))
            .origin_on()
            .off([
                machine(r"SYSTEM\CurrentControlSet\Control\Power", "HibernateEnabled", Dword(0)),
                machine(SESSION_POWER, "HiberbootEnabled", Dword(0)),
            ]),
        // 3: shut down, plugged in or on battery
        toggle(
            Hardware,
            "power-button-shuts-down",
            t(
                "Power button shuts down the PC",
                "Le bouton d'alimentation éteint le PC",
            ),
        )
        .card(POWER)
        .on([
            machine(POWER_BUTTON, "ACSettingIndex", Dword(3)),
            machine(POWER_BUTTON, "DCSettingIndex", Dword(3)),
        ]),
        // 0: never
        toggle(
            Hardware,
            "sleep-when-plugged-in",
            t(
                "Automatic sleep when plugged in",
                "Mise en veille automatique sur secteur",
            ),
        )
        .card(POWER)
        .origin_on()
        .off([machine(SLEEP_TIMEOUT, "ACSettingIndex", Dword(0))]),
        toggle(
            Hardware,
            "power-mode-best-performance",
            t(
                "Power mode: best performance",
                "Mode d'alimentation : meilleures performances",
            ),
        )
        .card(POWER)
        .note(t(
            "Plugged in only: on battery, nothing changes.",
            "Sur secteur seulement : sur batterie, rien ne change.",
        ))
        .on([machine(
            POWER_SCHEMES,
            "ActiveOverlayAcPowerScheme",
            Sz("ded574b5-45a0-4f42-8737-46345c09c238"),
        )]),
        toggle(
            Hardware,
            "power-mode-power-saver",
            t("Power mode: power saver", "Mode d'alimentation : économie d'énergie"),
        )
        .card(POWER)
        .note(t(
            "Plugged in only: on battery, nothing changes.",
            "Sur secteur seulement : sur batterie, rien ne change.",
        ))
        .on([machine(
            POWER_SCHEMES,
            "ActiveOverlayAcPowerScheme",
            Sz("961cc777-2547-4f9d-8174-7d86181b8a7a"),
        )]),
        toggle(
            Hardware,
            "wake-pc-for-maintenance",
            t("Wake PC for maintenance", "Réveil du PC pour la maintenance"),
        )
        .card(POWER)
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\Windows\Task Scheduler\Maintenance",
            "WakeUp",
            Dword(0),
        )]),
        // Network and devices
        // On battery: 2 saves power, 0 gives maximum performance
        toggle(
            Hardware,
            "wifi-adapter-power-saving",
            t("Wi-Fi adapter power saving", "Économie d'énergie de la carte Wi-Fi"),
        )
        .card(NETWORK)
        .origin_on()
        .on([run_setting(
            "l'économie d'énergie de la carte Wi-Fi sur batterie",
            "powercfg.exe",
            &["/setdcvalueindex", "SCHEME_CURRENT", WIFI[0], WIFI[1], "2"],
        )])
        .off([run_setting(
            "l'économie d'énergie de la carte Wi-Fi sur batterie",
            "powercfg.exe",
            &["/setdcvalueindex", "SCHEME_CURRENT", WIFI[0], WIFI[1], "0"],
        )]),
        toggle(
            Hardware,
            "auto-connect-open-networks",
            t(
                "Automatically connect to open networks",
                "Connexion automatique aux réseaux ouverts",
            ),
        )
        .card(NETWORK)
        .origin_on()
        .off([machine(
            r"SOFTWARE\Microsoft\WcmSvc\wifinetworkmanager\config",
            "AutoConnectAllowedOEM",
            Dword(0),
        )])
        .policy(),
        toggle(
            Hardware,
            "suspend-idle-usb-ports",
            t("Suspend idle USB ports", "Mise en sommeil des ports USB inactifs"),
        )
        .card(NETWORK)
        .note(t(
            "Off: this prevents USB devices from disconnecting while plugged in.",
            "Non : sur secteur, évite les appareils USB qui décrochent.",
        ))
        .origin_on()
        .on([run_setting(
            "la mise en sommeil des ports USB sur secteur",
            "powercfg.exe",
            &["/setacvalueindex", "SCHEME_CURRENT", USB[0], USB[1], "1"],
        )])
        .off([run_setting(
            "la mise en sommeil des ports USB sur secteur",
            "powercfg.exe",
            &["/setacvalueindex", "SCHEME_CURRENT", USB[0], USB[1], "0"],
        )]),
        // The value means "keep my choice": 0 lets Windows choose
        preference(
            Hardware,
            "windows-manages-default-printer",
            t(
                "Windows manages my default printer",
                "Windows choisit l'imprimante par défaut",
            ),
            r"Software\Microsoft\Windows NT\CurrentVersion\Windows",
            "LegacyDefaultPrinterMode",
            0,
            1,
        )
        .card(NETWORK)
        .note(t("Off: your choice stays in place.", "Non : ton choix reste en place."))
        .origin_on(),
        // Storage and failures
        toggle(
            Hardware,
            "storage-sense-cleanup",
            t(
                "Automatic cleanup by Storage Sense",
                "Nettoyage automatique par l'Assistant Stockage",
            ),
        )
        .card(STORAGE)
        .on([machine(
            r"SOFTWARE\Policies\Microsoft\Windows\StorageSense",
            "AllowStorageSenseGlobal",
            Dword(1),
        )]),
        toggle(
            Hardware,
            "automatic-drive-encryption",
            t(
                "Automatic drive encryption (BitLocker)",
                "Chiffrement automatique du disque (BitLocker)",
            ),
        )
        .card(STORAGE)
        .note(t(
            "Off: Windows no longer encrypts the drive by itself.",
            "Non : Windows ne chiffre plus le disque tout seul.",
        ))
        .origin_on()
        .off([machine(
            r"SYSTEM\CurrentControlSet\Control\BitLocker",
            "PreventDeviceEncryption",
            Dword(1),
        )]),
        toggle(
            Hardware,
            "store-apps-auto-archive",
            t(
                "Automatic archiving of Store apps",
                "Archivage automatique des applications du Store",
            ),
        )
        .card(STORAGE)
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\Windows\Appx",
            "AllowAutomaticAppArchiving",
            Dword(0),
        )]),
        // 3: the small file (256 KB)
        toggle(
            Hardware,
            "small-memory-dump",
            t(
                "Small memory dump after a blue screen",
                "Petit fichier de diagnostic après un écran bleu",
            ),
        )
        .card(STORAGE)
        .note(t(
            "Instead of a file that can weigh several gigabytes.",
            "Au lieu d'un fichier qui peut peser plusieurs gigaoctets.",
        ))
        .on([machine(CRASH_CONTROL, "CrashDumpEnabled", Dword(3))]),
        toggle(
            Hardware,
            "automatic-restart-after-blue-screen",
            t(
                "Automatically restart after a blue screen",
                "Redémarrage automatique après un écran bleu",
            ),
        )
        .card(STORAGE)
        .note(t(
            "Off: the blue screen stays displayed.",
            "Non : l'écran bleu reste affiché.",
        ))
        .origin_on()
        .off([machine(CRASH_CONTROL, "AutoReboot", Dword(0))]),
        toggle(
            Hardware,
            "blue-screen-technical-details",
            t(
                "Technical details on blue screen",
                "Détails techniques sur l'écran bleu",
            ),
        )
        .card(STORAGE)
        .note(t(
            "Shows the error settings instead of the sad face.",
            "Les paramètres de l'erreur à la place du visage triste.",
        ))
        .on([
            machine(CRASH_CONTROL, "DisplayParameters", Dword(1)),
            machine(CRASH_CONTROL, "DisableEmoticon", Dword(1)),
        ]),
        setting(
            Hardware,
            "long-file-paths",
            t(
                "File paths longer than 260 characters",
                "Chemins de fichiers de plus de 260 caractères",
            ),
            r"SYSTEM\CurrentControlSet\Control\FileSystem",
            "LongPathsEnabled",
            1,
            0,
        )
        .card(STORAGE),
        select(Hardware, "ipv6", t("IPv6", "IPv6"))
            .card(NETWORK)
            .note(t(
                "Change this only if a program or network requires it.",
                "À changer seulement si un programme ou un réseau le demande.",
            ))
            .option("enabled", t("Enabled", "Actif"), [])
            .option(
                "ipv4-first",
                t("IPv4 first", "IPv4 d'abord"),
                [machine(TCPIP6, "DisabledComponents", Dword(32))],
            )
            .option(
                "disabled",
                t("Disabled", "Désactivé"),
                [machine(TCPIP6, "DisabledComponents", Dword(255))],
            ),
        toggle(
            Hardware,
            "motherboard-manufacturer-programs",
            t(
                "Manufacturer programs run from motherboard",
                "Programmes du fabricant reposés par la carte mère",
            ),
        )
        .card(NETWORK)
        .note(t(
            "Off: Windows no longer runs the program that the motherboard hands to it at startup (WPBT).",
            "Non : Windows n'exécute plus le programme que la carte mère lui tend au démarrage (WPBT).",
        ))
        .origin_on()
        .off([machine(
            r"SYSTEM\CurrentControlSet\Control\Session Manager",
            "DisableWpbtExecution",
            Dword(1),
        )]),
        toggle(
            Hardware,
            "device-installed-apps",
            t(
                "Apps installed with a device",
                "Applications installées avec un périphérique",
            ),
        )
        .card(NETWORK)
        .note(t(
            "Off: plugging in a mouse or printer no longer installs its brand's app.",
            "Non : brancher une souris ou une imprimante n'installe plus l'application de sa marque.",
        ))
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\Windows\Device Metadata",
            "PreventDeviceMetadataFromNetwork",
            Dword(1),
        )]),
    ]
}

fn gaming() -> Vec<RowBuilder> {
    const MOUSE: &str = r"Control Panel\Mouse";
    const GPU: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";
    vec![
        // Gaming
        preference(
            Gaming,
            "game-mode",
            t("Game Mode", "Mode Jeu"),
            r"Software\Microsoft\GameBar",
            "AutoGameModeEnabled",
            1,
            0,
        )
        .card(GAME)
        .origin_on(),
        toggle(
            Gaming,
            "background-game-recording",
            t(
                "Background game recording",
                "Enregistrement des parties en arrière-plan",
            ),
        )
        .card(GAME)
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\Windows\GameDVR",
            "AllowGameDVR",
            Dword(0),
        )]),
        text_preference(
            Gaming,
            "windowed-game-optimizations",
            t(
                "Optimizations for windowed games",
                "Optimisations pour les jeux en fenêtre",
            ),
            GPU,
            "DirectXUserGlobalSettings",
            "SwapEffectUpgradeEnable=1;",
            "SwapEffectUpgradeEnable=0;",
        )
        .card(GAME)
        .origin_on(),
        // 2: forbidden for all apps, without the person being able to change it
        toggle(
            Gaming,
            "background-apps",
            t("Background apps", "Applications en arrière-plan"),
        )
        .card(GAME)
        .note(t(
            "Off: Edge also stops once it is closed.",
            "Non : Edge aussi s'arrête une fois fermé.",
        ))
        .origin_on()
        .off([
            machine(
                r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy",
                "LetAppsRunInBackground",
                Dword(2),
            ),
            machine(EDGE_POLICY, "BackgroundModeEnabled", Dword(0)),
        ]),
        toggle(
            Gaming,
            "limited-power-background-programs",
            t(
                "Limited power for background programs",
                "Puissance limitée pour les programmes en arrière-plan",
            ),
        )
        .card(GAME)
        .note(t(
            "Off: slightly higher power use, especially on battery.",
            "Non : consommation un peu plus forte, surtout sur batterie.",
        ))
        .origin_on()
        .off([machine(
            r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling",
            "PowerThrottlingOff",
            Dword(1),
        )])
        .policy(),
        // Comfort
        toggle(
            Gaming,
            "mouse-acceleration-pointer-precision",
            t(
                "Mouse acceleration (pointer precision)",
                "Accélération de la souris (précision du pointeur)",
            ),
        )
        .card(COMFORT)
        .origin_on()
        .on([
            user(MOUSE, "MouseSpeed", Sz("1")),
            user(MOUSE, "MouseThreshold1", Sz("6")),
            user(MOUSE, "MouseThreshold2", Sz("10")),
        ])
        .off([
            user(MOUSE, "MouseSpeed", Sz("0")),
            user(MOUSE, "MouseThreshold1", Sz("0")),
            user(MOUSE, "MouseThreshold2", Sz("0")),
        ]),
        // 510: the shortcut is active; 506: it no longer is
        text_preference(
            Gaming,
            "sticky-keys-shift-x5",
            t("Sticky Keys with Shift x 5", "Touches rémanentes avec Maj × 5"),
            r"Control Panel\Accessibility\StickyKeys",
            "Flags",
            "510",
            "506",
        )
        .card(COMFORT)
        .origin_on(),
        // 126: the shortcut is active; 122: it no longer is
        text_preference(
            Gaming,
            "filter-keys-right-shift-8-seconds",
            t(
                "Filter Keys with right Shift for 8 seconds",
                "Touches filtres avec Maj droite 8 s",
            ),
            r"Control Panel\Accessibility\Keyboard Response",
            "Flags",
            "126",
            "122",
        )
        .card(COMFORT)
        .origin_on(),
        preference(
            Gaming,
            "autocorrect-misspelled-words",
            t(
                "Autocorrect misspelled words",
                "Correction automatique de l'orthographe",
            ),
            r"Software\Microsoft\TabletTip\1.7",
            "EnableAutocorrection",
            1,
            0,
        )
        .card(COMFORT)
        .note(t("In Windows apps.", "Dans les applications de Windows."))
        .origin_on(),
        text_preference(
            Gaming,
            "num-lock-on-startup",
            t("Num Lock on at startup", "Pavé numérique allumé au démarrage"),
            r"Control Panel\Keyboard",
            "InitialKeyboardIndicators",
            "2",
            "0",
        )
        .card(COMFORT),
        preference(
            Gaming,
            "print-screen-opens-snipping-tool",
            t("Print Screen opens Snipping Tool", "Impr. écran ouvre l'outil Capture"),
            r"Control Panel\Keyboard",
            "PrintScreenKeyForSnippingEnabled",
            1,
            0,
        )
        .card(COMFORT)
        .origin_on(),
        preference(
            Gaming,
            "clipboard-history-windows-v",
            t(
                "Clipboard history (Windows + V)",
                "Historique des copier-coller (Windows + V)",
            ),
            r"Software\Microsoft\Clipboard",
            "EnableClipboardHistory",
            1,
            0,
        )
        .card(COMFORT),
    ]
}

fn updates() -> Vec<RowBuilder> {
    vec![
        // 2: notify before downloading
        toggle(
            Updates,
            "automatic-update-downloads",
            t(
                "Automatic download of updates",
                "Téléchargement automatique des mises à jour",
            ),
        )
        .card(UPDATES)
        .note(t(
            "Off: Windows notifies you and waits for your approval.",
            "Non : Windows prévient et attend ton accord.",
        ))
        .origin_on()
        .off([
            machine(AUTOMATIC_UPDATES, "NoAutoUpdate", Dword(0)),
            machine(AUTOMATIC_UPDATES, "AUOptions", Dword(2)),
        ]),
        toggle(
            Updates,
            "new-windows-versions-early",
            t(
                "New Windows versions as soon as they are released",
                "Nouvelles versions de Windows dès leur sortie",
            ),
        )
        .card(UPDATES)
        .note(t(
            "Off: the next version of Windows only arrives one year later.",
            "Non : la version suivante de Windows n'arrive qu'un an plus tard.",
        ))
        .origin_on()
        .off([
            machine(WINDOWS_UPDATE, "DeferFeatureUpdates", Dword(1)),
            machine(WINDOWS_UPDATE, "DeferFeatureUpdatesPeriodInDays", Dword(365)),
        ]),
        setting(
            Updates,
            "latest-updates-as-soon-as-available",
            t(
                "Get the latest updates as soon as they're available",
                "Recevoir les dernières mises à jour dès qu'elles sont disponibles",
            ),
            UPDATE_SETTINGS,
            "IsContinuousInnovationOptedIn",
            1,
            0,
        )
        .card(UPDATES),
        setting(
            Updates,
            "other-microsoft-product-updates",
            t(
                "Updates for other Microsoft products",
                "Mises à jour des autres produits Microsoft",
            ),
            UPDATE_SETTINGS,
            "AllowMUUpdateService",
            1,
            0,
        )
        .card(UPDATES),
        // 4: always update; 2: never
        setting(
            Updates,
            "store-app-updates",
            t(
                "Updates for Microsoft Store apps",
                "Mises à jour des applications du Store",
            ),
            r"SOFTWARE\Policies\Microsoft\WindowsStore",
            "AutoDownload",
            4,
            2,
        )
        .card(UPDATES)
        .origin_on(),
        setting(
            Updates,
            "updates-over-metered-connections",
            t(
                "Download updates over metered connections",
                "Mises à jour sur une connexion limitée",
            ),
            UPDATE_SETTINGS,
            "AllowAutoWindowsUpdateDownloadOverMeteredNetwork",
            1,
            0,
        )
        .card(UPDATES)
        .note(t(
            "Like a phone's mobile hotspot.",
            "Comme le partage de connexion d'un téléphone.",
        )),
        // 0: to Microsoft only
        toggle(
            Updates,
            "share-updates-with-other-pcs",
            t(
                "Share updates with other PCs",
                "Partage des mises à jour avec d'autres PC",
            ),
        )
        .card(UPDATES)
        .note(t(
            "Off: updates come only from Microsoft, and this PC sends them to no one.",
            "Non : les mises à jour ne viennent que de Microsoft, et ce PC n'en envoie à personne.",
        ))
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization",
            "DODownloadMode",
            Dword(0),
        )]),
        // The policy means "exclude drivers": 0 keeps them
        setting(
            Updates,
            "drivers-through-windows-update",
            t("Drivers through Windows Update", "Pilotes par Windows Update"),
            WINDOWS_UPDATE,
            "ExcludeWUDriversInQualityUpdate",
            0,
            1,
        )
        .card(UPDATES)
        .note(t(
            "Off: Windows keeps the drivers from the ISO, and Windows Update installs no others.",
            "Non : Windows garde les pilotes de l'ISO, Windows Update n'en installe pas d'autres.",
        ))
        .origin_on(),
        toggle(
            Updates,
            "auto-restart-even-when-signed-in",
            t(
                "Automatic restart even if someone is signed in",
                "Redémarrage automatique même si quelqu'un est connecté",
            ),
        )
        .card(UPDATES)
        .note(t(
            "Off: no automatic restart while a session is open.",
            "Non : pas de redémarrage tout seul tant qu'une session est ouverte.",
        ))
        .origin_on()
        .off([machine(AUTOMATIC_UPDATES, "NoAutoRebootWithLoggedOnUsers", Dword(1))]),
        toggle(
            Updates,
            "restart-for-updates-during-day",
            t(
                "Restart for an update during the day",
                "Redémarrage pour une mise à jour en pleine journée",
            ),
        )
        .card(UPDATES)
        .note(t(
            "Off: never between 8 AM and 11 PM.",
            "Non : jamais entre 8 h et 23 h.",
        ))
        .origin_on()
        .off([
            machine(WINDOWS_UPDATE, "SetActiveHours", Dword(1)),
            machine(WINDOWS_UPDATE, "ActiveHoursStart", Dword(8)),
            machine(WINDOWS_UPDATE, "ActiveHoursEnd", Dword(23)),
        ]),
        setting(
            Updates,
            "restart-soon-after-update",
            t(
                "Restart as soon as possible after an update",
                "Redémarrer dès que possible après une mise à jour",
            ),
            UPDATE_SETTINGS,
            "IsExpedited",
            1,
            0,
        )
        .card(UPDATES),
        setting(
            Updates,
            "notify-when-restart-required",
            t(
                "Notify when a restart is required",
                "Prévenir quand un redémarrage est nécessaire",
            ),
            UPDATE_SETTINGS,
            "RestartNotificationsAllowed2",
            1,
            0,
        )
        .card(UPDATES)
        .origin_on(),
        toggle(
            Updates,
            "reopen-session-after-restart",
            t(
                "Reopen session automatically after restart",
                "Session rouverte toute seule après un redémarrage",
            ),
        )
        .card(UPDATES)
        .note(t(
            "Off: you sign in again manually after a restart.",
            "Non : tu te reconnectes à la main après un redémarrage.",
        ))
        .origin_on()
        .off([machine(SYSTEM_POLICIES, "DisableAutomaticRestartSignOn", Dword(1))]),
    ]
}

fn security() -> Vec<RowBuilder> {
    const TERMINAL_SERVER: &str = r"SYSTEM\CurrentControlSet\Control\Terminal Server";
    // The firewall rule group "Remote Desktop", by its name, which does not depend on the language
    const REMOTE_DESKTOP_RULES: &str = "group=@FirewallAPI.dll,-28752";
    vec![
        setting(
            Security,
            "detailed-startup-shutdown-messages",
            t(
                "Detailed messages during startup and shutdown",
                "Messages détaillés au démarrage et à l'arrêt",
            ),
            SYSTEM_POLICIES,
            "VerboseStatus",
            1,
            0,
        )
        .card(ACCESS)
        .note(t(
            "On: Windows says what it is doing while it starts, shuts down or signs in.",
            "Oui : Windows dit ce qu'il fait pendant qu'il démarre, s'arrête ou ouvre la session.",
        )),
        // Microsoft Defender
        // 2: never send
        toggle(
            Security,
            "automatic-sample-submission",
            t("Automatic sample submission", "Envoi de fichiers suspects à Microsoft"),
        )
        .card(DEFENDER)
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\Windows Defender\Spynet",
            "SubmitSamplesConsent",
            Dword(2),
        )]),
        toggle(
            Security,
            "non-critical-security-notifications",
            t(
                "Non-critical Windows Security notifications",
                "Notifications non critiques de Sécurité Windows",
            ),
        )
        .card(DEFENDER)
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\Windows Defender Security Center\Notifications",
            "DisableEnhancedNotifications",
            Dword(1),
        )]),
        toggle(
            Security,
            "core-isolation-memory-integrity",
            t(
                "Core isolation (memory integrity)",
                "Isolation du noyau (intégrité de la mémoire)",
            ),
        )
        .card(DEFENDER)
        .note(t(
            "Off: games run a little faster, but the PC is less protected.",
            "Non : jeux un peu plus rapides, PC moins protégé.",
        ))
        .origin_on()
        .off([machine(
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
            "Enabled",
            Dword(0),
        )]),
        // Accounts and remote access
        // The value means "refuse connections": 0 accepts them. The firewall follows
        toggle(Security, "remote-desktop", t("Remote Desktop", "Bureau à distance"))
            .card(ACCESS)
            .note(t(
                "This PC can be controlled over the network.",
                "Ce PC peut être contrôlé par le réseau.",
            ))
            .warning()
            .on([
                machine(TERMINAL_SERVER, "fDenyTSConnections", Dword(0)),
                run(
                    "netsh.exe",
                    &[
                        "advfirewall",
                        "firewall",
                        "set",
                        "rule",
                        REMOTE_DESKTOP_RULES,
                        "new",
                        "enable=Yes",
                    ],
                ),
            ])
            .off([
                machine(TERMINAL_SERVER, "fDenyTSConnections", Dword(1)),
                run(
                    "netsh.exe",
                    &[
                        "advfirewall",
                        "firewall",
                        "set",
                        "rule",
                        REMOTE_DESKTOP_RULES,
                        "new",
                        "enable=No",
                    ],
                ),
            ]),
        toggle(
            Security,
            "remote-assistance",
            t("Remote Assistance", "Assistance à distance"),
        )
        .card(ACCESS)
        .note(t(
            "Someone you invite can see your screen and take control.",
            "Quelqu'un que tu invites peut voir l'écran et prendre la main.",
        ))
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\Windows NT\Terminal Services",
            "fAllowToGetHelp",
            Dword(0),
        )]),
        toggle(
            Security,
            "powershell-scripts-allowed",
            t("PowerShell scripts allowed", "Scripts PowerShell autorisés"),
        )
        .card(ACCESS)
        .on([machine(
            r"SOFTWARE\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell",
            "ExecutionPolicy",
            Sz("RemoteSigned"),
        )]),
        // 3: sudo runs in the current window
        toggle(Security, "sudo-command", t("Sudo command", "Commande sudo"))
            .card(ACCESS)
            .on([machine(
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Sudo",
                "Enabled",
                Dword(3),
            )]),
        toggle(
            Security,
            "program-compatibility-assistant",
            t(
                "Program Compatibility Assistant",
                "Assistant Compatibilité des programmes",
            ),
        )
        .card(ACCESS)
        .note(t(
            "Off: no more \"This program might not have installed correctly\" window.",
            "Non : plus de fenêtre \"ce programme ne s'est peut-être pas installé correctement\".",
        ))
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\Windows\AppCompat",
            "DisablePCA",
            Dword(1),
        )]),
        toggle(
            Security,
            "remote-app-install-from-store",
            t(
                "Remote app installation from the Store",
                "Installation d'applications à distance depuis le Store",
            ),
        )
        .card(ACCESS)
        .note(t(
            "Off: the Microsoft Store website can no longer install apps on this PC.",
            "Non : le site du Microsoft Store ne peut plus installer d'application sur ce PC.",
        ))
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\PushToInstall",
            "DisablePushToInstall",
            Dword(1),
        )]),
        // 81 920 KB: 80 MB per log
        toggle(
            Security,
            "longer-event-logs",
            t("Longer event logs", "Journaux d'événements plus longs"),
        )
        .card(ACCESS)
        .on([
            machine(
                r"SOFTWARE\Policies\Microsoft\Windows\EventLog\Application",
                "MaxSize",
                Dword(81920),
            ),
            machine(
                r"SOFTWARE\Policies\Microsoft\Windows\EventLog\Security",
                "MaxSize",
                Dword(81920),
            ),
            machine(
                r"SOFTWARE\Policies\Microsoft\Windows\EventLog\System",
                "MaxSize",
                Dword(81920),
            ),
        ]),
        // 1: ask for the password, on the dimmed screen
        toggle(
            Security,
            "password-each-uac-prompt",
            t(
                "Password required for each User Account Control prompt",
                "Mot de passe demandé à chaque contrôle de compte",
            ),
        )
        .card(ACCESS)
        .on([machine(SYSTEM_POLICIES, "ConsentPromptBehaviorAdmin", Dword(1))]),
    ]
}
