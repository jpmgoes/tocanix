use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Language {
    #[default]
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "en")]
    En,
}

// Background session and installer jobs use the same locale as the window.
static ENGLISH: AtomicBool = AtomicBool::new(false);

impl Language {
    fn select(self, pt: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::PtBr => pt,
            Self::En => en,
        }
    }
    pub fn code(self) -> &'static str {
        self.select("pt-BR", "en")
    }
    pub fn activate(self) {
        ENGLISH.store(self == Self::En, Ordering::Relaxed);
    }
}
pub fn current() -> Language {
    if ENGLISH.load(Ordering::Relaxed) {
        Language::En
    } else {
        Language::PtBr
    }
}
include!(concat!(env!("OUT_DIR"), "/messages.rs"));
