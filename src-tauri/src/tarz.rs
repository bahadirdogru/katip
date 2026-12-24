//! `.tarz` stil profilleri: basit "şunu yazma, bunu yaz" kuralları.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::paths;

pub const DEFAULT_PROFILE_NAME: &str = "varsayilan";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub pattern: String,
    pub replacement: String,
    pub description: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub description: String,
    #[serde(deserialize_with = "crate::kitap::null_as_default")]
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleViolation {
    pub rule_id: String,
    pub rule_name: String,
    pub original: String,
    pub suggestion: String,
    pub description: String,
}

pub fn list_profiles() -> Result<Vec<String>, String> {
    list_profiles_in(&paths::profiles_dir())
}

pub fn load_profile(name: &str) -> Result<Profile, String> {
    load_profile_from(&paths::profiles_dir(), name)
}

pub fn ensure_default_profile() -> Result<(), String> {
    ensure_default_profile_in(&paths::profiles_dir())
}

pub fn list_profiles_in(dir: &Path) -> Result<Vec<String>, String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("profiller listelenemedi: {e}")),
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()
                .and_then(|n| n.strip_suffix(".tarz"))
                .map(str::to_owned)
        })
        .collect();
    names.sort();
    Ok(names)
}

/// Profil adı yalnızca düz bir dosya adı olabilir (dizin dışına çıkılamaz).
fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.contains(['/', '\\', ':']) || name.contains("..") {
        return Err(format!("geçersiz profil adı: {name}"));
    }
    Ok(())
}

pub fn load_profile_from(dir: &Path, name: &str) -> Result<Profile, String> {
    validate_name(name)?;
    let path = dir.join(format!("{name}.tarz"));
    let data = std::fs::read_to_string(&path).map_err(|e| format!("profil okunamadı: {e}"))?;
    serde_json::from_str(&data).map_err(|e| format!("profil ayrıştırılamadı: {e}"))
}

pub fn save_profile_in(dir: &Path, name: &str, profile: &Profile) -> Result<(), String> {
    validate_name(name)?;
    let err = |e: std::io::Error| format!("profil kaydedilemedi: {e}");
    std::fs::create_dir_all(dir).map_err(err)?;
    let data =
        serde_json::to_string_pretty(profile).map_err(|e| format!("profil kaydedilemedi: {e}"))?;
    std::fs::write(dir.join(format!("{name}.tarz")), data).map_err(err)
}

/// Kalıbın metinde ilk geçtiği yer, metindeki yazımıyla ("Ve Benzeri"). Büyük/küçük harf
/// Türkçe kurallarıyla (İ→i, I→ı) yok sayılır. Kalıp harfle başlıyorsa önünde kelime sınırı
/// aranır. Birden çok kelimelik kalıpta sonda da aranır ("ve benzeri", "ve benzerini" içinde
/// eşleşmez); tek kelimelik kalıp ek almış yazımı da yakalar ("herkez" → "herkezin").
fn kalibi_bul<'a>(text: &'a str, pattern: &str) -> Option<&'a str> {
    let kalip: Vec<char> = crate::dil::kucuk(pattern).chars().collect();
    if kalip.is_empty() {
        return None;
    }
    // Metnin küçük harfli karakterleri ve her birinin asıl metindeki bayt aralığı.
    let mut harfler: Vec<(char, usize, usize)> = Vec::with_capacity(text.len());
    let mut tampon = [0u8; 4];
    for (bas, c) in text.char_indices() {
        let son = bas + c.len_utf8();
        for k in crate::dil::kucuk(c.encode_utf8(&mut tampon)).chars() {
            harfler.push((k, bas, son));
        }
    }
    let harf_mi = |c: char| c.is_alphabetic();
    let cok_kelimeli = kalip.iter().any(|c| c.is_whitespace());
    let (ilk, sonuncu) = (kalip[0], kalip[kalip.len() - 1]);
    (0..harfler.len().saturating_sub(kalip.len() - 1)).find_map(|i| {
        let j = i + kalip.len();
        if !harfler[i..j].iter().map(|h| h.0).eq(kalip.iter().copied()) {
            return None;
        }
        let (bas, son) = (harfler[i].1, harfler[j - 1].2);
        let once = text[..bas].chars().next_back();
        let sonra = text[son..].chars().next();
        if (harf_mi(ilk) && once.is_some_and(harf_mi))
            || (cok_kelimeli && harf_mi(sonuncu) && sonra.is_some_and(harf_mi))
        {
            return None;
        }
        Some(&text[bas..son])
    })
}

pub fn check_text(profile: &Profile, text: &str) -> Vec<StyleViolation> {
    profile
        .rules
        .iter()
        .filter_map(|rule| {
            // `original` metindeki yazımdır; arayüz onu metinde arayıp yalnızca o bölümü değiştirir.
            kalibi_bul(text, &rule.pattern).map(|bulunan| StyleViolation {
                rule_id: rule.id.clone(),
                rule_name: rule.name.clone(),
                original: bulunan.to_owned(),
                suggestion: rule.replacement.clone(),
                description: rule.description.clone(),
            })
        })
        .collect()
}

pub fn default_profile() -> Profile {
    Profile {
        name: DEFAULT_PROFILE_NAME.into(),
        description: "Temel Türkçe yayınevi kuralları".into(),
        rules: vec![
            Rule {
                id: "r1".into(),
                name: "vb. kısaltması".into(),
                pattern: "ve benzeri".into(),
                replacement: "vb.".into(),
                description: "Akademik metinlerde 've benzeri' yerine 'vb.' kullanılmalı".into(),
            },
            Rule {
                id: "r2".into(),
                name: "vs. kısaltması".into(),
                pattern: "ve saire".into(),
                replacement: "vs.".into(),
                description: "Akademik metinlerde 've saire' yerine 'vs.' kullanılmalı".into(),
            },
        ],
    }
}

/// 0.7.0 ve öncesinin varsayılan profili. İkinci kuralı "yani" yerine Almanca bir
/// kısaltma ("d.h.") öneriyordu; diskte değiştirilmeden duruyorsa yenisiyle değiştirilir.
fn eski_varsayilan_profil() -> Profile {
    let mut p = default_profile();
    p.rules[1] = Rule {
        id: "r2".into(),
        name: "yani kısaltması".into(),
        pattern: "yani".into(),
        replacement: "d.h.".into(),
        description: "Resmi metinlerde 'yani' yerine 'd.h.' tercih edilebilir".into(),
    };
    p
}

pub fn ensure_default_profile_in(dir: &Path) -> Result<(), String> {
    if dir.join(format!("{DEFAULT_PROFILE_NAME}.tarz")).exists() {
        // Kullanıcının düzenlediği profil ezilmez; yalnızca dokunulmamış eski varsayılan yenilenir.
        return match load_profile_from(dir, DEFAULT_PROFILE_NAME) {
            Ok(p) if p == eski_varsayilan_profil() => {
                save_profile_in(dir, DEFAULT_PROFILE_NAME, &default_profile())
            }
            _ => Ok(()),
        };
    }
    save_profile_in(dir, DEFAULT_PROFILE_NAME, &default_profile())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_text_finds_case_insensitive_matches() {
        let profile = default_profile();
        let v = check_text(&profile, "Elma, armut Ve Saire; yani hepsi.");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].rule_id, "r2");
        assert_eq!(v[0].suggestion, "vs.");

        let v = check_text(
            &profile,
            "Elma, armut Ve Benzeri meyveler; kalem, defter VE SAİRE.",
        );
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].rule_id, "r1");
        assert_eq!(v[0].rule_name, "vb. kısaltması");
        // Metindeki yazım döner; arayüz yalnızca o bölümü değiştirir.
        assert_eq!(v[0].original, "Ve Benzeri");
        assert_eq!(v[0].suggestion, "vb.");
        assert_eq!(v[1].original, "VE SAİRE");
        assert_eq!(v[1].rule_id, "r2");
    }

    #[test]
    fn check_text_kelime_sinirina_bakar() {
        let profile = default_profile();
        assert!(check_text(&profile, "Elma ve benzerini aldım.").is_empty());
        assert!(check_text(&profile, "Neve benzeri bir ad.").is_empty());
        assert_eq!(check_text(&profile, "(ve benzeri)").len(), 1);
        // Tek kelimelik kalıp ek almış yazımı da bulur, ama kelimenin ortasında eşleşmez.
        let mut tek = Profile::default();
        tek.rules.push(Rule {
            id: "t".into(),
            pattern: "herkez".into(),
            replacement: "herkes".into(),
            ..Rule::default()
        });
        assert_eq!(check_text(&tek, "Herkezin işi var.")[0].original, "Herkez");
        assert!(check_text(&tek, "biherkez").is_empty());
        // İlk geçiş sınıra uymuyorsa sonraki bulunur.
        assert_eq!(
            check_text(&profile, "Neve benzeri bir ad; kalem Ve benzeri.")[0].original,
            "Ve benzeri"
        );
        // Harfle bitmeyen kalıpta sonda sınır aranmaz.
        let mut p = Profile::default();
        p.rules.push(Rule {
            id: "x".into(),
            pattern: "v.b.".into(),
            replacement: "vb.".into(),
            ..Rule::default()
        });
        assert_eq!(check_text(&p, "elma v.b.dir").len(), 1);
        assert!(check_text(&p, "hav.b.").is_empty());
    }

    #[test]
    fn check_text_no_match_and_empty_pattern() {
        let mut profile = default_profile();
        profile.rules.push(Rule {
            id: "bos".into(),
            ..Rule::default()
        });
        assert!(check_text(&profile, "Temiz bir cümle.").is_empty());
        assert!(check_text(&Profile::default(), "ve saire").is_empty());
    }

    #[test]
    fn violation_json_shape() {
        let v = check_text(&default_profile(), "ve saire");
        let json = serde_json::to_value(&v).unwrap();
        let mut keys: Vec<_> = json[0].as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "description",
                "original",
                "ruleId",
                "ruleName",
                "suggestion"
            ]
        );
    }

    #[test]
    fn default_profile_is_created_once_and_listed() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("profiles");
        assert_eq!(list_profiles_in(&dir).unwrap(), Vec::<String>::new());

        ensure_default_profile_in(&dir).unwrap();
        assert_eq!(list_profiles_in(&dir).unwrap(), ["varsayilan"]);
        assert_eq!(
            load_profile_from(&dir, "varsayilan").unwrap(),
            default_profile()
        );

        // Dokunulmamış eski varsayılan ("yani" → "d.h.") yenisiyle değiştirilir.
        save_profile_in(&dir, "varsayilan", &eski_varsayilan_profil()).unwrap();
        ensure_default_profile_in(&dir).unwrap();
        assert_eq!(
            load_profile_from(&dir, "varsayilan").unwrap(),
            default_profile()
        );

        // Kullanıcının düzenlediği profil ezilmemeli.
        let custom = Profile {
            name: "varsayilan".into(),
            description: "özel".into(),
            rules: vec![],
        };
        save_profile_in(&dir, "varsayilan", &custom).unwrap();
        ensure_default_profile_in(&dir).unwrap();
        assert_eq!(load_profile_from(&dir, "varsayilan").unwrap(), custom);

        save_profile_in(&dir, "akademik", &custom).unwrap();
        std::fs::write(dir.join("not.txt"), "x").unwrap();
        assert_eq!(list_profiles_in(&dir).unwrap(), ["akademik", "varsayilan"]);
    }

    #[test]
    fn go_written_profile_is_readable() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(
            tmp.path().join("eski.tarz"),
            r#"{
  "name": "eski",
  "description": "Go ile yazıldı",
  "rules": [
    {"id": "r1", "name": "n", "pattern": "falan", "replacement": "vb.", "description": "d"}
  ]
}"#,
        )
        .unwrap();
        let p = load_profile_from(tmp.path(), "eski").unwrap();
        assert_eq!(p.rules.len(), 1);
        assert_eq!(check_text(&p, "Falan filan").len(), 1);

        std::fs::write(
            tmp.path().join("bos.tarz"),
            r#"{"name":"bos","rules":null}"#,
        )
        .unwrap();
        assert!(load_profile_from(tmp.path(), "bos")
            .unwrap()
            .rules
            .is_empty());
    }

    #[test]
    fn load_errors_are_turkish_and_names_are_validated() {
        let tmp = tempfile::tempdir().unwrap();
        let err = load_profile_from(tmp.path(), "yok").unwrap_err();
        assert!(err.starts_with("profil okunamadı: "), "{err}");

        std::fs::write(tmp.path().join("bozuk.tarz"), "{").unwrap();
        let err = load_profile_from(tmp.path(), "bozuk").unwrap_err();
        assert!(err.starts_with("profil ayrıştırılamadı: "), "{err}");

        for bad in ["../gizli", "a/b", "a\\b", "C:x", ""] {
            let err = load_profile_from(tmp.path(), bad).unwrap_err();
            assert!(err.starts_with("geçersiz profil adı"), "{err}");
        }
    }
}
