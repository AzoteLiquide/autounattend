//! "Remove" screen:

use super::Tab::{Apps, Components, Tasks};
use super::builder::{RowBuilder, collect, remove};
use crate::catalogue::Row;
use crate::effect::RegValue::{Absent, Dword};
use crate::effect::{ServiceStart, feature, machine, no_appx, no_capability, no_task, service, user};
use crate::text::{Text, t};

const SENDS_TO_MICROSOFT: Text = t("Send information to Microsoft", "Envoient des informations à Microsoft");
const UPKEEP: Text = t(
    "Reminders, maintenance and sync",
    "Rappels, entretien et synchronisation",
);

fn app(id: &'static str, label: Text, note: Text, package: &'static str) -> RowBuilder {
    remove(Apps, id, label)
        .card(t("Bundled apps", "Applications fournies"))
        .note(note)
        .removes([no_appx(package)])
}

fn component(id: &'static str, label: Text, note: Text, capability: &'static str) -> RowBuilder {
    remove(Components, id, label)
        .card(t("Windows components", "Composants Windows"))
        .note(note)
        .removes([no_capability(capability)])
}

fn tasks(
    id: &'static str,
    label: Text,
    card: Text,
    note: Text,
    path: &'static str,
    names: &[&'static str],
) -> RowBuilder {
    remove(Tasks, id, label)
        .card(card)
        .note(note)
        .removes(names.iter().map(|name| no_task(path, name)))
}

pub(super) fn rows() -> Vec<Row> {
    collect([
        // Bundled apps
        app(
            "clipchamp-video-editor",
            t("Clipchamp (video editor)", "Clipchamp (montage vidéo)"),
            t("Video editing.", "Montage vidéo."),
            "Clipchamp.Clipchamp",
        ),
        app(
            "news",
            t("News", "Actualités"),
            t("The MSN news feed.", "Le fil d'actualités MSN."),
            "Microsoft.BingNews",
        ),
        app(
            "web-results-in-search",
            t(
                "Web results (Bing) in search",
                "Résultats du Web (Bing) dans la recherche",
            ),
            t(
                "Bing and the \"highlights\" in Start menu search.",
                "Bing et les \"temps forts\" dans la recherche du menu Démarrer.",
            ),
            "Microsoft.BingSearch",
        ),
        app(
            "weather",
            t("Weather", "Météo"),
            t("Weather forecasts.", "Prévisions météo."),
            "Microsoft.BingWeather",
        ),
        app(
            "xbox-app",
            t("Xbox (app)", "Xbox (application)"),
            t(
                "Game Pass and Store games, cloud gaming, Xbox friends. To remove everything: \"Everything used by Xbox\".",
                "Jeux du Game Pass et du Store, jeu en nuage, amis Xbox. Pour tout retirer : \"Tout ce qui sert à Xbox\".",
            ),
            "Microsoft.GamingApp",
        ),
        app(
            "get-help",
            t("Get Help", "Obtenir de l'aide"),
            t(
                "Microsoft assistance and automatic troubleshooting.",
                "Assistance Microsoft et dépannages automatiques.",
            ),
            "Microsoft.GetHelp",
        ),
        app(
            "microsoft-365-copilot",
            t("Microsoft 365 Copilot", "Microsoft 365 Copilot"),
            t(
                "Portal to online Office. It is neither Office nor the Copilot assistant.",
                "Portail vers Office en ligne. Ce n'est ni Office, ni l'assistant Copilot.",
            ),
            "Microsoft.MicrosoftOfficeHub",
        ),
        app(
            "solitaire-casual-games",
            t("Solitaire & Casual Games", "Solitaire et jeux de cartes"),
            t("Solitaire, Spider, FreeCell...", "Solitaire, Spider, FreeCell..."),
            "Microsoft.MicrosoftSolitaireCollection",
        ),
        app(
            "sticky-notes",
            t("Sticky Notes", "Pense-bêtes"),
            t("Notes on the desktop.", "Notes sur le bureau."),
            "Microsoft.MicrosoftStickyNotes",
        ),
        app(
            "outlook-mail-calendar",
            t("Outlook (mail and calendar)", "Outlook (courrier et calendrier)"),
            t("Microsoft's mail and calendar.", "Courrier et calendrier de Microsoft."),
            "Microsoft.OutlookForWindows",
        ),
        app(
            "paint",
            t("Paint", "Paint"),
            t("Simple drawing and editing.", "Dessin et retouche simple."),
            "Microsoft.Paint",
        ),
        app(
            "power-automate",
            t("Power Automate", "Power Automate"),
            t("Automate repetitive tasks.", "Automatiser des tâches répétitives."),
            "Microsoft.PowerAutomateDesktop",
        ),
        app(
            "snipping-tool",
            t("Snipping Tool", "Outil Capture d'écran"),
            t(
                "Windows + Shift + S, and screen recording.",
                "Windows + Maj + S, et filmer l'écran.",
            ),
            "Microsoft.ScreenSketch",
        ),
        app(
            "to-do",
            t("To Do", "To Do"),
            t("Tasks and reminders.", "Tâches et rappels."),
            "Microsoft.Todos",
        ),
        app(
            "dev-home",
            t("Dev Home", "Dev Home"),
            t(
                "Developer tool, discontinued since May 2025.",
                "Outil pour développeurs, abandonné depuis mai 2025.",
            ),
            "Microsoft.Windows.DevHome",
        ),
        app(
            "photos",
            t("Photos", "Photos"),
            t("Image viewer.", "Visionneuse d'images."),
            "Microsoft.Windows.Photos",
        ),
        app(
            "clock",
            t("Clock", "Horloge"),
            t("Alarms, timers, stopwatch.", "Alarmes, minuteurs, chronomètre."),
            "Microsoft.WindowsAlarms",
        ),
        app(
            "calculator",
            t("Calculator", "Calculatrice"),
            t("", ""),
            "Microsoft.WindowsCalculator",
        ),
        app(
            "camera",
            t("Camera", "Caméra"),
            t("Photos and videos from the webcam.", "Photos et vidéos par la webcam."),
            "Microsoft.WindowsCamera",
        ),
        app(
            "feedback-hub",
            t("Feedback Hub", "Hub de commentaires"),
            t("Feedback sent to Microsoft.", "Remarques envoyées à Microsoft."),
            "Microsoft.WindowsFeedbackHub",
        ),
        app(
            "notepad",
            t("Notepad", "Bloc-notes"),
            t("Simple text editor.", "Éditeur de texte simple."),
            "Microsoft.WindowsNotepad",
        ),
        app(
            "sound-recorder",
            t("Sound Recorder", "Magnétophone"),
            t("Record from the microphone.", "Enregistrer le micro."),
            "Microsoft.WindowsSoundRecorder",
        ),
        app(
            "game-bar",
            t("Game Bar", "Barre de jeu (Game Bar)"),
            t(
                "Windows + G during a game: videos, captures, sound.",
                "Windows + G pendant un jeu : vidéos, captures, son.",
            ),
            "Microsoft.XboxGamingOverlay",
        ),
        app(
            "phone-link",
            t("Phone Link", "Mobile connecté"),
            t(
                "Calls, texts and phone photos on the PC.",
                "Appels, SMS et photos du téléphone sur le PC.",
            ),
            "Microsoft.YourPhone",
        ),
        app(
            "media-player",
            t("Media Player", "Lecteur multimédia"),
            t("Audio and video player.", "Lecteur audio et vidéo."),
            "Microsoft.ZuneMusic",
        ),
        app(
            "quick-assist",
            t("Quick Assist", "Assistance rapide"),
            t("Remote help, with a code.", "Aide à distance, avec un code."),
            "MicrosoftCorporationII.QuickAssist",
        ),
        app(
            "mobile-devices",
            t("Mobile devices", "Appareils mobiles"),
            t("The phone as a webcam.", "Le téléphone comme webcam."),
            "MicrosoftWindows.CrossDevice",
        ),
        app(
            "microsoft-teams",
            t("Microsoft Teams", "Microsoft Teams"),
            t("Chat and video calls.", "Discussion et visioconférence."),
            "MSTeams",
        ),
        app(
            "microsoft-family-parental-controls",
            t(
                "Microsoft Family (parental controls)",
                "Microsoft Family (contrôle parental)",
            ),
            t(
                "Screen time and filters for children's accounts. Included with Windows Family.",
                "Temps d'écran et filtres pour les comptes des enfants. Fournie avec Windows Famille.",
            ),
            "MicrosoftCorporationII.MicrosoftFamily",
        ),
        // Windows components
        component(
            "windows-media-player-legacy",
            t("Windows Media Player Legacy", "Ancien Lecteur Windows Media"),
            t("The old player, kept as a duplicate.", "L'ancien lecteur, en double."),
            "Media.WindowsMediaPlayer",
        ),
        component(
            "steps-recorder",
            t("Steps Recorder", "Enregistreur d'actions"),
            t(
                "Old tool that records what you do on screen, to show a problem.",
                "Vieil outil qui note ce que tu fais à l'écran, pour montrer un problème.",
            ),
            "App.StepsRecorder",
        ),
        component(
            "ie-mode-in-edge",
            t("Internet Explorer mode in Edge", "Mode Internet Explorer d'Edge"),
            t("For very old sites.", "Pour les très vieux sites."),
            "Browser.InternetExplorer",
        ),
        component(
            "windows-hello-face-recognition",
            t("Windows Hello face recognition", "Reconnaissance faciale Windows Hello"),
            t("Sign-in with your face.", "Connexion par le visage."),
            "Hello.Face",
        ),
        component(
            "powershell-ise",
            t("PowerShell ISE", "PowerShell ISE"),
            t("Old script editor.", "Ancien éditeur de scripts."),
            "Microsoft.Windows.PowerShell.ISE",
        ),
        remove(
            Components,
            "print-to-pdf",
            t("Microsoft Print to PDF", "Imprimer dans un PDF"),
        )
        .card(t("Windows components", "Composants Windows"))
        .note(t(
            "The printer that saves a PDF instead of printing.",
            "L'imprimante qui enregistre un PDF au lieu d'imprimer.",
        ))
        .removes([feature("Printing-PrintToPDFServices-Features", false)]),
        // Windows integrations
        remove(Components, "copilot", t("Copilot", "Copilot"))
            .card(t("Windows integrations", "Intégrations de Windows"))
            .note(t(
                "The AI assistant in the taskbar.",
                "L'assistant IA de la barre des tâches.",
            ))
            .removes([
                no_appx("Microsoft.Copilot"),
                machine(
                    r"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot",
                    "TurnOffWindowsCopilot",
                    Dword(1),
                ),
            ]),
        remove(Components, "recall", t("Recall", "Recall"))
            .card(t("Windows integrations", "Intégrations de Windows"))
            .note(t("Regular screen captures.", "Captures régulières de l'écran."))
            .removes([
                feature("Recall", false),
                machine(
                    r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI",
                    "AllowRecallEnablement",
                    Dword(0),
                ),
                machine(
                    r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI",
                    "DisableAIDataAnalysis",
                    Dword(1),
                ),
            ]),
        remove(Components, "onedrive", t("OneDrive", "OneDrive"))
            .card(t("Windows integrations", "Intégrations de Windows"))
            .note(t("Copies files to the Internet.", "Copie des fichiers sur Internet."))
            .removes([
                // Windows installs OneDrive at the first sign-in of each account through this entry
                user(
                    r"Software\Microsoft\Windows\CurrentVersion\Run",
                    "OneDriveSetup",
                    Absent,
                ),
                machine(
                    r"SOFTWARE\Policies\Microsoft\Windows\OneDrive",
                    "DisableFileSyncNGSC",
                    Dword(1),
                ),
            ]),
        remove(
            Components,
            "everything-used-by-xbox",
            t("Everything used by Xbox", "Tout ce qui sert à Xbox"),
        )
        .card(t("Windows integrations", "Intégrations de Windows"))
        .note(t(
            "The app, Game Bar and services. Controllers remain supported.",
            "Application, barre de jeu et services. Les manettes restent prises en charge.",
        ))
        .removes([
            no_appx("Microsoft.GamingApp"),
            no_appx("Microsoft.XboxGamingOverlay"),
            no_appx("Microsoft.XboxIdentityProvider"),
            no_appx("Microsoft.XboxSpeechToTextOverlay"),
            no_appx("Microsoft.Xbox.TCUI"),
            service("XblAuthManager", ServiceStart::Disabled),
            service("XblGameSave", ServiceStart::Disabled),
            service("XboxNetApiSvc", ServiceStart::Disabled),
        ]),
        // Background tasks
        tasks(
            "program-and-hardware-inventory",
            t(
                "Program and hardware inventory",
                "Inventaire des programmes et du matériel",
            ),
            SENDS_TO_MICROSOFT,
            t(
                "For Microsoft. Without it, a new version of Windows may take longer to be offered to you.",
                "Pour Microsoft. Sans elle, une nouvelle version de Windows peut tarder à t'être proposée.",
            ),
            r"\Microsoft\Windows\Application Experience\",
            // The name changed with Windows 11 25H2: both are targeted
            &[
                "Microsoft Compatibility Appraiser",
                "Microsoft Compatibility Appraiser Exp",
            ],
        ),
        tasks(
            "send-pending-error-reports",
            t("Send pending error reports", "Envoi des rapports d'erreurs en attente"),
            SENDS_TO_MICROSOFT,
            t(
                "Sends crash reports that are still pending to Microsoft.",
                "Envoie à Microsoft les rapports de plantage restés en attente.",
            ),
            r"\Microsoft\Windows\Windows Error Reporting\",
            &["QueueReporting"],
        ),
        tasks(
            "xbox-live-game-saves",
            t("Xbox Live game saves", "Sauvegardes de jeux Xbox Live"),
            UPKEEP,
            t("Syncs game saves.", "Synchronise les sauvegardes de jeux."),
            r"\Microsoft\XblGameSave\",
            &["XblGameSaveTask"],
        ),
        tasks(
            "offline-maps",
            t("Offline maps", "Cartes hors connexion"),
            UPKEEP,
            t("Updates downloaded maps.", "Met à jour les cartes téléchargées."),
            r"\Microsoft\Windows\Maps\",
            &["MapsUpdateTask", "MapsToastTask"],
        ),
        tasks(
            "too-many-startup-programs-alert",
            t(
                "Too many startup programs alert",
                "Avis \"trop de programmes au démarrage\"",
            ),
            UPKEEP,
            t(
                "Warns you when many programs start with Windows.",
                "Te prévient quand beaucoup de programmes se lancent avec Windows.",
            ),
            r"\Microsoft\Windows\Application Experience\",
            &["StartupAppTask"],
        ),
        tasks(
            "reminder-to-set-up-backup",
            t("Reminder to set up backup", "Rappel de configurer la sauvegarde"),
            UPKEEP,
            t(
                "Keeps reminding you until Windows Backup is set up.",
                "Te relance tant que Sauvegarde Windows n'est pas configurée.",
            ),
            r"\Microsoft\Windows\WindowsBackup\",
            &["ConfigNotification"],
        ),
        tasks(
            "usage-reports-for-new-features",
            t(
                "Usage reports for new features",
                "Rapports d'utilisation des nouveautés",
            ),
            SENDS_TO_MICROSOFT,
            t(
                "Reports to Microsoft the new features you use.",
                "Rend compte à Microsoft des nouvelles fonctions que tu utilises.",
            ),
            r"\Microsoft\Windows\Flighting\FeatureConfig\",
            &["UsageDataReporting", "UsageDataFlushing"],
        ),
        tasks(
            "energy-diagnostic-data",
            t("Energy diagnostic data", "Données de diagnostic sur l'énergie"),
            SENDS_TO_MICROSOFT,
            t(
                "Measures PC power consumption and sends them to Microsoft.",
                "Relève des mesures sur la consommation du PC, pour Microsoft.",
            ),
            r"\Microsoft\Windows\Sustainability\",
            &["SustainabilityTelemetry"],
        ),
        tasks(
            "security-chip-report",
            t("Security chip report", "Relevé sur la puce de sécurité"),
            UPKEEP,
            t(
                "Collects information about the security chip (TPM) and Secure Boot.",
                "Rassemble des informations sur la puce de sécurité (TPM) et le démarrage sécurisé.",
            ),
            r"\Microsoft\Windows\PI\",
            &["Sqm-Tasks"],
        ),
        tasks(
            "performance-feedback-request",
            t("Performance feedback request", "Demande d'avis sur les performances"),
            SENDS_TO_MICROSOFT,
            t(
                "Shows a request for feedback on the PC's performance.",
                "Affiche une demande de commentaires sur les performances du PC.",
            ),
            r"\Microsoft\Windows\PerformanceTrace\",
            &["WhesvcToast"],
        ),
        tasks(
            "microsoft-recommended-troubleshooting",
            t(
                "Microsoft-recommended troubleshooting",
                "Dépannage recommandé par Microsoft",
            ),
            UPKEEP,
            t(
                "Automatically looks for the fixes Microsoft recommends for this PC.",
                "Cherche tout seul les corrections que Microsoft recommande pour ce PC.",
            ),
            r"\Microsoft\Windows\Diagnosis\",
            &["RecommendedTroubleshootingScanner"],
        ),
        tasks(
            "pc-performance-measurement",
            t("PC performance measurement", "Mesure des performances du PC"),
            UPKEEP,
            t(
                "Runs a PC speed test while it is idle.",
                "Fait tourner un test de vitesse du PC pendant qu'il est au repos.",
            ),
            r"\Microsoft\Windows\Maintenance\",
            &["WinSAT"],
        ),
        tasks(
            "power-usage-analysis",
            t("Power usage analysis", "Analyse de la consommation d'énergie"),
            UPKEEP,
            t(
                "Looks for what makes the PC use too much power.",
                "Cherche ce qui fait trop consommer le PC.",
            ),
            r"\Microsoft\Windows\Power Efficiency Diagnostics\",
            &["AnalyzeSystem"],
        ),
        tasks(
            "family-safety",
            t(
                "Family safety (Microsoft Family)",
                "Contrôle parental (Famille Microsoft)",
            ),
            UPKEEP,
            t(
                "Without it, the limits set for a child no longer apply on this PC.",
                "Sans elle, les limites fixées pour un enfant ne s'appliquent plus sur ce PC.",
            ),
            r"\Microsoft\Windows\Shell\",
            &["FamilySafetyMonitor", "FamilySafetyRefreshTask"],
        ),
        tasks(
            "network-media-sharing",
            t("Network media sharing", "Partage multimédia sur le réseau"),
            UPKEEP,
            t(
                "Keeps up to date the library that the old Windows Media Player shares.",
                "Tient à jour la bibliothèque que l'ancien Lecteur Windows Media partage.",
            ),
            r"\Microsoft\Windows\Windows Media Sharing\",
            &["UpdateLibrary"],
        ),
        remove(
            Tasks,
            "offline-work-files",
            t("Offline work files", "Fichiers d'entreprise hors connexion"),
        )
        .card(UPKEEP)
        .note(t(
            "Syncs Work Folders and Offline Files from an enterprise server.",
            "Synchronise les Dossiers de travail et les Fichiers hors connexion d'un serveur d'entreprise.",
        ))
        .removes([
            no_task(r"\Microsoft\Windows\Offline Files\", "Background Synchronization"),
            no_task(r"\Microsoft\Windows\Offline Files\", "Logon Synchronization"),
            no_task(
                r"\Microsoft\Windows\Work Folders\",
                "Work Folders Logon Synchronization",
            ),
            no_task(r"\Microsoft\Windows\Work Folders\", "Work Folders Maintenance Work"),
        ]),
    ])
}
