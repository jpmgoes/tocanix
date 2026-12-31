use tocanix::{
    locale::{self as l, Language},
    provider::ALL,
    session::{Engine, Library, Mode, Profile},
};

#[test]
fn language_round_trip_keeps_the_same_profiles_and_commands() {
    // An installation created before the language selector was introduced.
    let mut library: Library = serde_json::from_str(r#"{"theme":2,"profiles":[]}"#).unwrap();
    assert_eq!(library.language, Language::PtBr);
    let mut p = Profile::new("Pesquisa · 開発", Engine::Chrome, Mode::Inside, 2);
    p.flags = "--locale pt-BR".into();
    library.profiles.push(p.clone());
    let ids = ALL.map(|e| e.label());
    let options = ALL.map(|e| e.example());
    let tips = ALL.map(|e| e.tip());
    assert_eq!(l::brand(), "Tocanix");
    assert_eq!(l::save_open(), "Salvar e abrir");
    assert_eq!(l::profiles_count(5), "Perfis  ·  5");
    library.language = Language::En;
    let saved = serde_json::to_string(&library).unwrap();
    let reopened: Library = serde_json::from_str(&saved).unwrap();
    reopened.language.activate();
    assert_eq!(l::current(), Language::En);
    assert_eq!(l::brand(), "Tocanix");
    assert_eq!(l::save_open(), "Save and open");
    assert_eq!(l::profiles_count(5), "Profiles  ·  5");
    assert_eq!(l::package_available("ABC", "2.3"), "ABC 2.3 is available.");
    assert_eq!(reopened.profiles, [p]);
    assert_eq!(ids, ALL.map(|e| e.label()));
    assert_eq!(reopened.profiles[0].flags, "--locale pt-BR");
    for (previous, engine) in options.into_iter().zip(ALL) {
        assert!(engine.settings(previous).is_ok());
        assert!(engine.settings(engine.example()).is_ok());
    }
    for (tip, engine) in tips.into_iter().zip(ALL) {
        assert!(!tip.is_empty() && !engine.tip().is_empty());
        assert_ne!(tip, engine.tip());
        assert_eq!(
            engine.settings("--invalid").unwrap_err().to_string(),
            l::flag_invalid(engine.provider())
        );
    }
    Language::PtBr.activate();
    assert_eq!(l::current().code(), "pt-BR");
}
