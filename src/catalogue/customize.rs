//! "Personalize" screen:

use super::Tab::{self, Desktop, Explorer, FirstRun, LockScreen, Privacy, Start, Taskbar, Windows};
use super::builder::{RowBuilder, collect, select, toggle};
use crate::catalogue::Row;
use crate::effect::RegValue::{Absent, Dword, Sz};
use crate::effect::{Effect, ServiceStart, machine, no_appx, service, user};
use crate::text::{Text, t};

const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";
const DESKTOP_ICONS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel";
const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const CONTENT_DELIVERY: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const USER_CLOUD_CONTENT: &str = r"Software\Policies\Microsoft\Windows\CloudContent";
const CLOUD_CONTENT: &str = r"SOFTWARE\Policies\Microsoft\Windows\CloudContent";
const EXPLORER_POLICY: &str = r"SOFTWARE\Policies\Microsoft\Windows\Explorer";
const USER_EXPLORER_POLICY: &str = r"Software\Policies\Microsoft\Windows\Explorer";
const USER_EXPLORER_POLICIES: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer";
const SYSTEM_POLICIES: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
const SYSTEM_POLICY: &str = r"SOFTWARE\Policies\Microsoft\Windows\System";
const EDGE_POLICY: &str = r"SOFTWARE\Policies\Microsoft\Edge";
const SHUTDOWN_MENU: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\FlyoutMenuSettings";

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

fn desktop_icon(id: &'static str, label: Text, guid: &'static str) -> RowBuilder {
    // The value means "hidden": 0 shows the icon
    preference(Desktop, id, label, DESKTOP_ICONS, guid, 0, 1)
}

pub(super) fn rows() -> Vec<Row> {
    collect(
        windows()
            .into_iter()
            .chain(desktop())
            .chain(taskbar())
            .chain(explorer())
            .chain(lock_screen())
            .chain(start())
            .chain(first_run())
            .chain(privacy()),
    )
}

fn windows() -> Vec<RowBuilder> {
    vec![
        toggle(Windows, "dark-mode", t("Dark mode", "Thème sombre"))
            .on([
                user(PERSONALIZE, "AppsUseLightTheme", Dword(0)),
                user(PERSONALIZE, "SystemUsesLightTheme", Dword(0)),
            ])
            .off([
                user(PERSONALIZE, "AppsUseLightTheme", Dword(1)),
                user(PERSONALIZE, "SystemUsesLightTheme", Dword(1)),
            ]),
        preference(
            Windows,
            "accent-color-start-taskbar",
            t(
                "Accent color on Start and taskbar",
                "Couleur d'accentuation sur Démarrer et la barre des tâches",
            ),
            PERSONALIZE,
            "ColorPrevalence",
            1,
            0,
        ),
        preference(
            Windows,
            "accent-color-on-windows",
            t("Accent color on windows", "Couleur d'accentuation sur les fenêtres"),
            r"Software\Microsoft\Windows\DWM",
            "ColorPrevalence",
            1,
            0,
        ),
        preference(
            Windows,
            "transparency-effects",
            t("Transparency effects", "Effets de transparence"),
            PERSONALIZE,
            "EnableTransparency",
            1,
            0,
        )
        .origin_on(),
        preference(
            Windows,
            "snap-layouts-maximize-button",
            t(
                "Snap layouts when hovering over the Maximize button",
                "Dispositions proposées au survol du bouton Agrandir",
            ),
            ADVANCED,
            "EnableSnapAssistFlyout",
            1,
            0,
        )
        .origin_on(),
        // 2: the last three tabs (original setting); 3: windows only
        preference(
            Windows,
            "edge-tabs-in-alt-tab",
            t("Edge tabs in Alt + Tab", "Onglets Edge dans Alt + Tab"),
            ADVANCED,
            "MultiTaskingAltTabFilter",
            2,
            3,
        )
        .origin_on(),
        // The value means "hidden automatically": 0 keeps them visible
        preference(
            Windows,
            "always-show-scroll-bars",
            t("Always show scroll bars", "Barres de défilement toujours visibles"),
            r"Control Panel\Accessibility",
            "DynamicScrollbars",
            0,
            1,
        ),
        preference(
            Windows,
            "snap-layouts-drag-to-top",
            t(
                "Snap layouts when dragging a window to the top of the screen",
                "Dispositions proposées en glissant une fenêtre vers le haut",
            ),
            ADVANCED,
            "EnableSnapBar",
            1,
            0,
        )
        .origin_on(),
        setting(
            Windows,
            "edge-sidebar",
            t("Edge sidebar", "Barre latérale d'Edge"),
            EDGE_POLICY,
            "HubsSidebarEnabled",
            1,
            0,
        )
        .origin_on(),
        toggle(
            Windows,
            "animation-effects",
            t("Animation effects", "Animations des fenêtres"),
        )
        .origin_on()
        .off([user(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", Sz("0"))]),
        toggle(
            Windows,
            "smooth-edges-screen-fonts",
            t("Smooth edges of screen fonts", "Lissage des caractères à l'écran"),
        )
        .origin_on()
        .on([user(r"Control Panel\Desktop", "FontSmoothing", Sz("2"))])
        .off([user(r"Control Panel\Desktop", "FontSmoothing", Sz("0"))]),
    ]
}

fn desktop() -> Vec<RowBuilder> {
    vec![
        desktop_icon(
            "this-pc",
            t("This PC", "Ce PC"),
            "{20D04FE0-3AEA-1069-A2D8-08002B30309D}",
        ),
        desktop_icon(
            "recycle-bin",
            t("Recycle Bin", "Corbeille"),
            "{645FF040-5081-101B-9F08-00AA002F954E}",
        )
        .origin_on(),
        desktop_icon(
            "user-files",
            t("User's files", "Dossier personnel"),
            "{59031a47-3f72-44a7-89c5-5595fe6b30ee}",
        ),
        desktop_icon(
            "control-panel",
            t("Control Panel", "Panneau de configuration"),
            "{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}",
        ),
        desktop_icon(
            "network-icon",
            t("Network", "Réseau"),
            "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}",
        ),
        toggle(
            Desktop,
            "windows-spotlight-choices",
            t(
                "\"Windows Spotlight\" choices for desktop background",
                "Choix \"Windows à la une\" pour le fond d'écran",
            ),
        )
        .origin_on()
        .off([user(
            USER_CLOUD_CONTENT,
            "DisableSpotlightCollectionOnDesktop",
            Dword(1),
        )]),
    ]
}

fn taskbar() -> Vec<RowBuilder> {
    const SEARCH: &str = r"Software\Microsoft\Windows\CurrentVersion\Search";
    vec![
        // 0: left; 1: center
        preference(
            Taskbar,
            "left-aligned",
            t("Left-aligned", "Alignée à gauche"),
            ADVANCED,
            "TaskbarAl",
            0,
            1,
        ),
        select(Taskbar, "search-box", t("Search", "Recherche"))
            .option(
                "hidden",
                t("Hidden", "Masquée"),
                [user(SEARCH, "SearchboxTaskbarMode", Dword(0))],
            )
            .option(
                "icon",
                t("Icon", "Icône"),
                [user(SEARCH, "SearchboxTaskbarMode", Dword(1))],
            )
            .option(
                "box",
                t("Search box", "Zone"),
                [user(SEARCH, "SearchboxTaskbarMode", Dword(2))],
            )
            .origin("box"),
        toggle(
            Taskbar,
            "task-view-button",
            t("Task View button", "Bouton Vue des tâches"),
        )
        .origin_on()
        .off([user(ADVANCED, "ShowTaskViewButton", Dword(0))]),
        toggle(
            Taskbar,
            "widgets-button",
            t(
                "Widgets button (weather and news)",
                "Bouton Widgets (météo et actualités)",
            ),
        )
        .note(t(
            "Off: also removes the Widgets app.",
            "Non : retire aussi l'application Widgets.",
        ))
        .origin_on()
        .off([
            machine(r"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", Dword(0)),
            no_appx("MicrosoftWindows.Client.WebExperience"),
        ]),
        toggle(
            Taskbar,
            "app-notifications",
            t("App notifications", "Notifications des applications"),
        )
        .origin_on()
        .off([user(
            r"Software\Microsoft\Windows\CurrentVersion\PushNotifications",
            "ToastEnabled",
            Dword(0),
        )]),
        preference(
            Taskbar,
            "show-seconds-in-clock",
            t("Show seconds in system tray clock", "Secondes dans l'horloge"),
            ADVANCED,
            "ShowSecondsInSystemClock",
            1,
            0,
        ),
        preference(
            Taskbar,
            "end-task-right-click",
            t("\"End task\" on right click", "\"Fin de tâche\" au clic droit"),
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings",
            "TaskbarEndTask",
            1,
            0,
        ),
        select(
            Taskbar,
            "combine-taskbar-buttons",
            t("Combine taskbar buttons", "Boutons regroupés par application"),
        )
        .note(t(
            "Full bar: only when it overflows.",
            "Barre pleine : seulement quand elle déborde.",
        ))
        .option(
            "always",
            t("Always", "Toujours"),
            [user(ADVANCED, "TaskbarGlomLevel", Dword(0))],
        )
        .option(
            "when-full",
            t("When taskbar is full", "Barre pleine"),
            [user(ADVANCED, "TaskbarGlomLevel", Dword(1))],
        )
        .option(
            "never",
            t("Never", "Jamais"),
            [user(ADVANCED, "TaskbarGlomLevel", Dword(2))],
        ),
        preference(
            Taskbar,
            "show-on-all-displays",
            t("Show on all displays", "Affichée sur tous les écrans"),
            ADVANCED,
            "MMTaskbarEnabled",
            1,
            0,
        ),
        preference(
            Taskbar,
            "far-corner-show-desktop",
            t(
                "Select far corner of taskbar to show desktop",
                "Clic au bout de la barre pour montrer le bureau",
            ),
            ADVANCED,
            "TaskbarSd",
            1,
            0,
        ),
        // The policy means "do not pin": 0 leaves the Store pinned
        preference(
            Taskbar,
            "pinned-microsoft-store",
            t("Microsoft Store pinned", "Microsoft Store épinglé"),
            USER_EXPLORER_POLICY,
            "NoPinningStoreToTaskbar",
            0,
            1,
        )
        .origin_on(),
        preference(
            Taskbar,
            "share-window-from-taskbar",
            t(
                "Share window from taskbar",
                "Partager une fenêtre depuis la barre des tâches",
            ),
            ADVANCED,
            "TaskbarSn",
            1,
            0,
        ),
        preference(
            Taskbar,
            "battery-percentage",
            t("Battery percentage", "Pourcentage de la batterie"),
            ADVANCED,
            "IsBatteryPercentageEnabled",
            1,
            0,
        ),
    ]
}

fn explorer() -> Vec<RowBuilder> {
    vec![
        // The value means "hide extensions": 0 shows them
        preference(
            Explorer,
            "file-extensions",
            t("File name extensions", "Extensions des noms de fichiers"),
            ADVANCED,
            "HideFileExt",
            0,
            1,
        ),
        // 1: show hidden files; 2: do not show them
        preference(
            Explorer,
            "hidden-files-and-folders",
            t("Hidden files and folders", "Fichiers et dossiers cachés"),
            ADVANCED,
            "Hidden",
            1,
            2,
        ),
        preference(
            Explorer,
            "compact-view",
            t("Compact view", "Affichage compact"),
            ADVANCED,
            "UseCompactMode",
            1,
            0,
        ),
        preference(
            Explorer,
            "status-bar",
            t("Status bar", "Barre d'état"),
            ADVANCED,
            "ShowStatusBar",
            1,
            0,
        )
        .origin_on(),
        // 1: This PC; 2: Home
        preference(
            Explorer,
            "open-to-this-pc",
            t(
                "Open File Explorer to This PC rather than Home",
                "Ouverture sur \"Ce PC\" plutôt que sur Accueil",
            ),
            ADVANCED,
            "LaunchTo",
            1,
            2,
        ),
        preference(
            Explorer,
            "full-path-in-title-bar",
            t("Full path in the title bar", "Chemin complet dans le titre"),
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\CabinetState",
            "FullPath",
            1,
            0,
        ),
        preference(
            Explorer,
            "check-boxes-to-select",
            t("Check boxes to select items", "Cases à cocher pour sélectionner"),
            ADVANCED,
            "AutoCheckSelect",
            1,
            0,
        ),
        toggle(
            Explorer,
            "confirm-before-deleting",
            t("Confirm before deleting", "Confirmation avant de supprimer"),
        )
        .on([user(USER_EXPLORER_POLICIES, "ConfirmFileDelete", Dword(1))]),
        preference(
            Explorer,
            "always-show-copy-details",
            t("Always show copy details", "Détails des copies toujours affichés"),
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\OperationStatusManager",
            "EnthusiastMode",
            1,
            0,
        ),
        toggle(
            Explorer,
            "recent-files-and-frequent-folders",
            t(
                "Recently used files and frequently used folders",
                "Fichiers récents et dossiers fréquents",
            ),
        )
        .origin_on()
        .on([
            user(EXPLORER, "ShowRecent", Dword(1)),
            user(EXPLORER, "ShowFrequent", Dword(1)),
        ])
        .off([
            user(EXPLORER, "ShowRecent", Dword(0)),
            user(EXPLORER, "ShowFrequent", Dword(0)),
        ]),
        // The policy means "turn off search box suggestions": 0 keeps the history
        preference(
            Explorer,
            "search-history",
            t("Search history", "Historique des recherches"),
            USER_EXPLORER_POLICY,
            "DisableSearchBoxSuggestions",
            0,
            1,
        )
        .origin_on(),
        toggle(
            Explorer,
            "search-store-for-unknown-files",
            t(
                "\"Search the Store\" for unknown file types",
                "\"Rechercher dans le Store\" pour un fichier inconnu",
            ),
        )
        .origin_on()
        .off([machine(EXPLORER_POLICY, "NoUseStoreOpenWith", Dword(1))]),
        preference(
            Explorer,
            "hide-empty-drives",
            t(
                "Hide empty drives in \"This PC\"",
                "Lecteurs vides cachés dans \"Ce PC\"",
            ),
            ADVANCED,
            "HideDrivesWithNoMedia",
            1,
            0,
        )
        .origin_on(),
        preference(
            Explorer,
            "reopen-folders-at-sign-in",
            t("Reopen folders at sign-in", "Dossiers rouverts à la connexion"),
            ADVANCED,
            "PersistBrowsers",
            1,
            0,
        ),
        preference(
            Explorer,
            "show-all-folders",
            t(
                "Show all folders in the navigation pane",
                "Tous les dossiers dans le volet de gauche",
            ),
            ADVANCED,
            "NavPaneShowAllFolders",
            1,
            0,
        ),
        preference(
            Explorer,
            "expand-to-current-folder",
            t(
                "Navigation pane expands to current folder",
                "Volet de gauche qui suit le dossier ouvert",
            ),
            ADVANCED,
            "NavPaneExpandToCurrentFolder",
            1,
            0,
        ),
        // The value means "turn off autoplay": 0 keeps it
        preference(
            Explorer,
            "autoplay-for-drives",
            t("AutoPlay for drives", "Lecture automatique des clés et disques"),
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\AutoplayHandlers",
            "DisableAutoplay",
            0,
            1,
        )
        .origin_on(),
    ]
}

fn lock_screen() -> Vec<RowBuilder> {
    // The delay before asking for the password again on wake, plugged in and on battery
    const WAKE_PASSWORD: &str = r"SOFTWARE\Policies\Microsoft\Power\PowerSettings\0e796bdb-100d-47d6-a2d5-f7d2daa51f51";
    vec![
        toggle(
            LockScreen,
            "lock-screen-before-sign-in",
            t("Lock screen before sign-in", "Écran de verrouillage avant la connexion"),
        )
        .origin_on()
        .off([machine(
            r"SOFTWARE\Policies\Microsoft\Windows\Personalization",
            "NoLockScreen",
            Dword(1),
        )]),
        toggle(
            LockScreen,
            "blur-sign-in-screen",
            t("Blur sign-in screen", "Flou de l'écran de connexion"),
        )
        .origin_on()
        .off([machine(SYSTEM_POLICY, "DisableAcrylicBackgroundOnLogon", Dword(1))]),
        toggle(
            LockScreen,
            "sign-in-on-wake",
            t(
                "Require sign-in when waking up",
                "Mot de passe demandé à la sortie de veille",
            ),
        )
        .origin_on()
        .off([
            machine(WAKE_PASSWORD, "ACSettingIndex", Dword(0)),
            machine(WAKE_PASSWORD, "DCSettingIndex", Dword(0)),
        ]),
    ]
}

fn start() -> Vec<RowBuilder> {
    vec![
        toggle(Start, "recommended-section", t("Recommended section", "Section \"Recommandé\""))
            .origin_on()
            .off([
                machine(EXPLORER_POLICY, "HideRecommendedSection", Dword(1)),
                user(ADVANCED, "Start_IrisRecommendations", Dword(0)),
            ]),
        toggle(Start, "recently-added-list", t("Recently added list", "Liste \"Récemment ajoutées\""))
            .origin_on()
            .off([machine(EXPLORER_POLICY, "HideRecentlyAddedApps", Dword(1))]),
        // 1: no more pins; 0: the original layout
        preference(
            Start,
            "more-space-for-pinned-apps",
            t("More space for pinned apps", "Plus de place pour les applications épinglées"),
            ADVANCED,
            "Start_Layout",
            1,
            0,
        ),
        preference(
            Start,
            "show-all-pinned-apps",
            t("Show all pinned apps right away", "Toutes les applications épinglées visibles d'emblée"),
            r"Software\Microsoft\Windows\CurrentVersion\Start",
            "ShowAllPinsList",
            1,
            0,
        ),
        setting(
            Start,
            "hibernate-in-power-menu",
            t("Hibernate in power menu", "Veille prolongée dans le menu d'arrêt"),
            SHUTDOWN_MENU,
            "ShowHibernateOption",
            1,
            0,
        )
        .note(t("This also requires hibernate to be available on this PC.", "Il faut aussi que la veille prolongée soit possible sur ce PC.")),
        setting(
            Start,
            "sleep-in-power-menu",
            t("Sleep in power menu", "Mise en veille dans le menu d'arrêt"),
            SHUTDOWN_MENU,
            "ShowSleepOption",
            1,
            0,
        )
        .note(t("Depending on the hardware, sleep may not be offered.", "Selon le matériel, la veille peut ne pas être proposée."))
        .origin_on(),
        // 2: the list is hidden and the setting grayed out
        toggle(Start, "most-used-list", t("Most used list", "Liste \"Les plus utilisées\""))
            .origin_on()
            .off([machine(EXPLORER_POLICY, "ShowOrHideMostUsedApps", Dword(2))]),
        // Windows cannot remove a single pin: the whole list is replaced by an empty one
        toggle(Start, "default-pins", t("Default pins", "Épingles d'origine"))
            .note(t("Off: the Start menu opens with no pinned apps at all, not even those that were removed.", "Non : le menu Démarrer s'ouvre sans aucune application épinglée, pas même celles qui ont été retirées."))
            .origin_on()
            .off([machine(
                r"SOFTWARE\Microsoft\PolicyManager\current\device\Start",
                "ConfigureStartPins",
                Sz(r#"{"pinnedList":[]}"#),
            )])
            .policy(),
    ]
}

pub(crate) fn privacy_questions_off() -> Effect {
    machine(
        r"SOFTWARE\Policies\Microsoft\Windows\OOBE",
        "DisablePrivacyExperience",
        Dword(1),
    )
}

fn first_run() -> Vec<RowBuilder> {
    const UNSUPPORTED: &str = r"Control Panel\UnsupportedHardwareNotificationCache";
    vec![
        toggle(
            FirstRun,
            "privacy-questions-at-setup",
            t(
                "Privacy questions during first setup",
                "Questions de confidentialité au premier démarrage",
            ),
        )
        .origin_on()
        .off([privacy_questions_off()]),
        setting(
            FirstRun,
            "welcome-animation",
            t(
                "Welcome animation at first sign-in",
                "Animation \"Bienvenue\" à la première connexion",
            ),
            SYSTEM_POLICIES,
            "EnableFirstLogonAnimation",
            1,
            0,
        )
        .origin_on(),
        // The policy means "hide first-run screens": 0 shows them
        setting(
            FirstRun,
            "edge-welcome-screens",
            t(
                "Edge welcome screens on first launch",
                "Écrans d'accueil d'Edge à sa première ouverture",
            ),
            EDGE_POLICY,
            "HideFirstRunExperience",
            0,
            1,
        )
        .origin_on(),
        toggle(
            FirstRun,
            "pc-not-supported-messages",
            t("\"PC not supported\" messages", "Messages \"PC non pris en charge\""),
        )
        .origin_on()
        .off([user(UNSUPPORTED, "SV1", Dword(0)), user(UNSUPPORTED, "SV2", Dword(0))]),
    ]
}

fn privacy() -> Vec<RowBuilder> {
    const SETTING_SYNC: &str = r"SOFTWARE\Policies\Microsoft\Windows\SettingSync";
    vec![
        toggle(
            Privacy,
            "send-usage-statistics",
            t(
                "Send usage statistics to Microsoft (telemetry)",
                "Envoi de statistiques à Microsoft (télémétrie)",
            ),
        )
        .note(t(
            "Off: also turns off the Most used list.",
            "Non : coupe aussi la liste \"Les plus utilisées\".",
        ))
        .origin_on()
        .off([
            machine(
                r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
                "AllowTelemetry",
                Dword(0),
            ),
            service("DiagTrack", ServiceStart::Disabled),
        ]),
        preference(
            Privacy,
            "advertising-id",
            t("Advertising ID", "Identifiant de publicité"),
            r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo",
            "Enabled",
            1,
            0,
        )
        .origin_on(),
        preference(
            Privacy,
            "microsoft-account-reminders",
            t(
                "Microsoft account reminders and offers",
                "Rappels et offres du compte Microsoft",
            ),
            ADVANCED,
            "Start_AccountNotifications",
            1,
            0,
        )
        .origin_on(),
        toggle(Privacy, "windows-tips", t("Windows tips", "Conseils de Windows"))
            .origin_on()
            .off([
                machine(CLOUD_CONTENT, "DisableSoftLanding", Dword(1)),
                user(CONTENT_DELIVERY, "SubscribedContent-338389Enabled", Dword(0)),
            ]),
        // The policy means "turn off Windows spotlight": 0 keeps it
        preference(
            Privacy,
            "windows-spotlight",
            t(
                "\"Windows Spotlight\" (pictures, tips and offers)",
                "\"Windows à la une\" (images, conseils et offres)",
            ),
            USER_CLOUD_CONTENT,
            "DisableWindowsSpotlightFeatures",
            0,
            1,
        )
        .origin_on(),
        toggle(Privacy, "suggested-apps", t("Suggested apps", "Applications suggérées"))
            .origin_on()
            .off([
                machine(CLOUD_CONTENT, "DisableWindowsConsumerFeatures", Dword(1)),
                user(CONTENT_DELIVERY, "SilentInstalledAppsEnabled", Dword(0)),
            ]),
        toggle(
            Privacy,
            "suggestions-in-settings",
            t("Suggestions in Settings", "Suggestions dans Paramètres"),
        )
        .origin_on()
        .on([
            user(CONTENT_DELIVERY, "SubscribedContent-338393Enabled", Dword(1)),
            user(CONTENT_DELIVERY, "SubscribedContent-353694Enabled", Dword(1)),
            user(CONTENT_DELIVERY, "SubscribedContent-353696Enabled", Dword(1)),
        ])
        .off([
            user(CONTENT_DELIVERY, "SubscribedContent-338393Enabled", Dword(0)),
            user(CONTENT_DELIVERY, "SubscribedContent-353694Enabled", Dword(0)),
            user(CONTENT_DELIVERY, "SubscribedContent-353696Enabled", Dword(0)),
        ]),
        toggle(
            Privacy,
            "suggestions-in-notifications",
            t("Suggestions in notifications", "Suggestions dans les notifications"),
        )
        .origin_on()
        .off([user(
            r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\Windows.SystemToast.Suggested",
            "Enabled",
            Dword(0),
        )]),
        toggle(Privacy, "pc-location", t("PC location", "Localisation du PC"))
            .note(t(
                "Off: also turns off \"Find my device\".",
                "Non : coupe aussi \"Localiser mon appareil\".",
            ))
            .origin_on()
            .off([
                machine(
                    r"SOFTWARE\Policies\Microsoft\Windows\LocationAndSensors",
                    "DisableLocation",
                    Dword(1),
                ),
                machine(
                    r"SOFTWARE\Policies\Microsoft\FindMyDevice",
                    "AllowFindMyDevice",
                    Dword(0),
                ),
            ]),
        preference(
            Privacy,
            "online-speech-recognition",
            t("Online speech recognition", "Reconnaissance vocale en ligne"),
            r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy",
            "HasAccepted",
            1,
            0,
        )
        .origin_on(),
        // 2: sync is turned off and the person cannot turn it back on
        toggle(
            Privacy,
            "sync-settings",
            t(
                "Sync settings with Microsoft account",
                "Synchronisation des réglages avec le compte Microsoft",
            ),
        )
        .origin_on()
        .on([
            machine(SETTING_SYNC, "DisableSettingSync", Absent),
            machine(SETTING_SYNC, "DisableSettingSyncUserOverride", Absent),
        ])
        .off([
            machine(SETTING_SYNC, "DisableSettingSync", Dword(2)),
            machine(SETTING_SYNC, "DisableSettingSyncUserOverride", Dword(1)),
        ]),
        setting(
            Privacy,
            "cross-device-copy-paste",
            t(
                "Link with your other devices (shared copy and paste)",
                "Lien avec tes autres appareils (copier-coller partagé)",
            ),
            SYSTEM_POLICY,
            "EnableCdp",
            1,
            0,
        )
        .origin_on(),
        toggle(
            Privacy,
            "language-list-for-websites",
            t(
                "Language list shared with websites",
                "Liste de tes langues donnée aux sites web",
            ),
        )
        .origin_on()
        .off([user(
            r"Control Panel\International\User Profile",
            "HttpAcceptLanguageOptOut",
            Dword(1),
        )]),
        preference(
            Privacy,
            "windows-search-history",
            t("Windows search history", "Historique de la recherche de Windows"),
            r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
            "IsDeviceSearchHistoryEnabled",
            1,
            0,
        )
        .origin_on(),
        toggle(
            Privacy,
            "home-page-in-settings",
            t("Home page in Settings", "Page \"Accueil\" dans Paramètres"),
        )
        .origin_on()
        .off([machine(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer",
            "SettingsPageVisibility",
            Sz("hide:home"),
        )]),
        toggle(
            Privacy,
            "clear-recent-documents",
            t(
                "Recent documents cleared when signing out",
                "Documents récents effacés à la fermeture de session",
            ),
        )
        .on([user(USER_EXPLORER_POLICIES, "ClearRecentDocsOnExit", Dword(1))]),
        toggle(
            Privacy,
            "activity-history",
            t("Activity history", "Historique d'activité"),
        )
        .note(t(
            "Off: Windows no longer keeps the list of what you open and no longer sends it to Microsoft.",
            "Non : Windows ne garde plus la liste de ce que tu ouvres et ne l'envoie plus à Microsoft.",
        ))
        .origin_on()
        .off([
            machine(SYSTEM_POLICY, "PublishUserActivities", Dword(0)),
            machine(SYSTEM_POLICY, "UploadUserActivities", Dword(0)),
        ]),
    ]
}
