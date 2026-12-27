use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    En,
    Te,
    Kn,
    Hi,
    Es,
    Fr,
    De,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Te => "te",
            Language::Kn => "kn",
            Language::Hi => "hi",
            Language::Es => "es",
            Language::Fr => "fr",
            Language::De => "de",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Te => "తెలుగు (Telugu)",
            Language::Kn => "ಕನ್ನಡ (Kannada)",
            Language::Hi => "हिन्दी (Hindi)",
            Language::Es => "Español",
            Language::Fr => "Français",
            Language::De => "Deutsch",
        }
    }

    pub fn all() -> &'static [Language] {
        &[
            Language::En,
            Language::Te,
            Language::Kn,
            Language::Hi,
            Language::Es,
            Language::Fr,
            Language::De,
        ]
    }

    pub fn from_code(code: &str) -> Self {
        match code {
            "te" => Language::Te,
            "kn" => Language::Kn,
            "hi" => Language::Hi,
            "es" => Language::Es,
            "fr" => Language::Fr,
            "de" => Language::De,
            _ => Language::En,
        }
    }
}

pub struct UiStrings {
    pub menu_media: &'static str,
    pub menu_playback: &'static str,
    pub menu_audio: &'static str,
    pub menu_video: &'static str,
    pub menu_subtitle: &'static str,
    pub menu_tools: &'static str,
    pub menu_view: &'static str,
    pub menu_help: &'static str,
    pub open_file: &'static str,
    pub play: &'static str,
    pub pause: &'static str,
    pub stop: &'static str,
    pub ready: &'static str,
    pub playlist: &'static str,
    pub preferences: &'static str,
}

pub fn strings(lang: Language) -> UiStrings {
    match lang {
        Language::Te => UiStrings {
            menu_media: "మీడియా",
            menu_playback: "ప్లేబ్యాక్",
            menu_audio: "ఆడియో",
            menu_video: "వీడియో",
            menu_subtitle: "ఉపశీర్షిక",
            menu_tools: "సాధనాలు",
            menu_view: "వీక్షణ",
            menu_help: "సహాయం",
            open_file: "ఫైల్ తెరువు",
            play: "ప్లే",
            pause: "పాజ్",
            stop: "ఆపు",
            ready: "సిద్ధం",
            playlist: "ప్లేలిస్ట్",
            preferences: "ప్రాధాన్యతలు",
        },
        Language::Kn => UiStrings {
            menu_media: "ಮಾಧ್ಯಮ",
            menu_playback: "ಪ್ಲೇಬ್ಯಾಕ್",
            menu_audio: "ಆಡಿಯೋ",
            menu_video: "ವೀಡಿಯೋ",
            menu_subtitle: "ಉಪಶೀರ್ಷಿಕೆ",
            menu_tools: "ಉಪಕರಣಗಳು",
            menu_view: "ನೋಟ",
            menu_help: "ಸಹಾಯ",
            open_file: "ಫೈಲ್ ತೆರೆಯಿರಿ",
            play: "ಪ್ಲೇ",
            pause: "ವಿರಾಮ",
            stop: "ನಿಲ್ಲಿಸಿ",
            ready: "ಸಿದ್ಧ",
            playlist: "ಪ್ಲೇಪಟ್ಟಿ",
            preferences: "ಆದ್ಯತೆಗಳು",
        },
        Language::Hi => UiStrings {
            menu_media: "मीडिया",
            menu_playback: "प्लेबैक",
            menu_audio: "ऑडियो",
            menu_video: "वीडियो",
            menu_subtitle: "उपशीर्षक",
            menu_tools: "उपकरण",
            menu_view: "दृश्य",
            menu_help: "सहायता",
            open_file: "फ़ाइल खोलें",
            play: "चलाएँ",
            pause: "रोकें",
            stop: "बंद करें",
            ready: "तैयार",
            playlist: "प्लेलिस्ट",
            preferences: "प्राथमिकताएँ",
        },
        Language::Es => UiStrings {
            menu_media: "Medio",
            menu_playback: "Reproducción",
            menu_audio: "Audio",
            menu_video: "Vídeo",
            menu_subtitle: "Subtítulo",
            menu_tools: "Herramientas",
            menu_view: "Ver",
            menu_help: "Ayuda",
            open_file: "Abrir archivo",
            play: "Reproducir",
            pause: "Pausa",
            stop: "Detener",
            ready: "Listo",
            playlist: "Lista",
            preferences: "Preferencias",
        },
        Language::Fr => UiStrings {
            menu_media: "Média",
            menu_playback: "Lecture",
            menu_audio: "Audio",
            menu_video: "Vidéo",
            menu_subtitle: "Sous-titres",
            menu_tools: "Outils",
            menu_view: "Vue",
            menu_help: "Aide",
            open_file: "Ouvrir un fichier",
            play: "Lecture",
            pause: "Pause",
            stop: "Arrêter",
            ready: "Prêt",
            playlist: "Liste",
            preferences: "Préférences",
        },
        Language::De => UiStrings {
            menu_media: "Medien",
            menu_playback: "Wiedergabe",
            menu_audio: "Audio",
            menu_video: "Video",
            menu_subtitle: "Untertitel",
            menu_tools: "Werkzeuge",
            menu_view: "Ansicht",
            menu_help: "Hilfe",
            open_file: "Datei öffnen",
            play: "Wiedergabe",
            pause: "Pause",
            stop: "Stopp",
            ready: "Bereit",
            playlist: "Wiedergabeliste",
            preferences: "Einstellungen",
        },
        Language::En => UiStrings {
            menu_media: "Media",
            menu_playback: "Playback",
            menu_audio: "Audio",
            menu_video: "Video",
            menu_subtitle: "Subtitle",
            menu_tools: "Tools",
            menu_view: "View",
            menu_help: "Help",
            open_file: "Open File",
            play: "Play",
            pause: "Pause",
            stop: "Stop",
            ready: "Ready",
            playlist: "Playlist",
            preferences: "Preferences",
        },
    }
}
