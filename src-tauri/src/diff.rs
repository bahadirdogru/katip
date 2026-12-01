//! Kelime düzeyinde fark motoru.
//!
//! Metinler kelimelere (ve onları izleyen boşluklara) ayrılır, kelimeler `similar`
//! ile karşılaştırılır ve ardışık aynı türdeki parçalar birleştirilir. Çıktı şu
//! değişmezi sağlar: `equal + delete` parçaları özgün metni, `equal + insert`
//! parçaları iyileştirilmiş metni bayt bayt yeniden üretir.

use serde::{Deserialize, Serialize};
use similar::{capture_diff_slices, Algorithm, DiffOp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiffType {
    Equal,
    Insert,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffChunk {
    #[serde(rename = "type")]
    pub kind: DiffType,
    pub text: String,
}

/// Bir metnin kelimeleri ve boşlukları: `lead` ilk kelimeden önceki boşluk,
/// `gaps[i]` ise `words[i]` kelimesini izleyen boşluktur (sonda boş olabilir).
struct Tokens<'a> {
    lead: &'a str,
    words: Vec<&'a str>,
    gaps: Vec<&'a str>,
}

fn tokenize(text: &str) -> Tokens<'_> {
    let not_space = |c: char| !c.is_whitespace();
    let mut words = Vec::new();
    let mut gaps = Vec::new();
    let first_word = text.find(not_space).unwrap_or(text.len());
    let lead = &text[..first_word];
    let mut rest = &text[first_word..];
    while !rest.is_empty() {
        let word_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let after = &rest[word_end..];
        let gap_end = after.find(not_space).unwrap_or(after.len());
        words.push(&rest[..word_end]);
        gaps.push(&after[..gap_end]);
        rest = &after[gap_end..];
    }
    Tokens { lead, words, gaps }
}

/// Parçaları biriktirir; ardışık değişiklikleri tek bir "sil" ve tek bir "ekle"
/// parçasında toplar (silme her zaman eklemeden önce gelir).
#[derive(Default)]
struct Builder {
    chunks: Vec<DiffChunk>,
    pending_delete: String,
    pending_insert: String,
}

/// İki metnin ortak, yalnızca boşluklardan oluşan önekinin bayt uzunluğu.
fn common_space_prefix(a: &str, b: &str) -> usize {
    a.chars()
        .zip(b.chars())
        .take_while(|(x, y)| x == y && x.is_whitespace())
        .map(|(x, _)| x.len_utf8())
        .sum()
}

/// İki metnin ortak, yalnızca boşluklardan oluşan sonekinin bayt uzunluğu.
fn common_space_suffix(a: &str, b: &str) -> usize {
    a.chars()
        .rev()
        .zip(b.chars().rev())
        .take_while(|(x, y)| x == y && x.is_whitespace())
        .map(|(x, _)| x.len_utf8())
        .sum()
}

impl Builder {
    fn push(&mut self, kind: DiffType, text: &str) {
        if text.is_empty() {
            return;
        }
        match self.chunks.last_mut() {
            Some(last) if last.kind == kind => last.text.push_str(text),
            _ => self.chunks.push(DiffChunk {
                kind,
                text: text.to_owned(),
            }),
        }
    }

    /// Bekleyen değişikliği yazar. Silinen ve eklenen metnin başındaki/sonundaki
    /// ortak boşluk değişiklik sayılmaz, `equal` olarak ayrılır
    /// (`"kitab "` → `"kitap "` yerine `"kitab"` → `"kitap"` + `" "`).
    fn flush(&mut self) {
        let deleted = std::mem::take(&mut self.pending_delete);
        let inserted = std::mem::take(&mut self.pending_insert);

        let prefix = common_space_prefix(&deleted, &inserted);
        let (lead, deleted) = deleted.split_at(prefix);
        let inserted = &inserted[prefix..];
        let suffix = common_space_suffix(deleted, inserted);
        let (deleted, tail) = deleted.split_at(deleted.len() - suffix);
        let inserted = &inserted[..inserted.len() - suffix];

        self.push(DiffType::Equal, lead);
        self.push(DiffType::Delete, deleted);
        self.push(DiffType::Insert, inserted);
        self.push(DiffType::Equal, tail);
    }

    fn equal(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.flush();
        self.push(DiffType::Equal, text);
    }

    fn delete(&mut self, text: &str) {
        self.pending_delete.push_str(text);
    }

    fn insert(&mut self, text: &str) {
        self.pending_insert.push_str(text);
    }

    /// Eşleşen iki konumdaki boşluk: aynıysa `equal`, değilse sil + ekle.
    fn gap(&mut self, old: &str, new: &str) {
        if old == new {
            self.equal(old);
        } else {
            self.delete(old);
            self.insert(new);
        }
    }
}

/// Go'daki `ComputeWordDiff` karşılığı.
pub fn compute_word_diff(original: &str, improved: &str) -> Vec<DiffChunk> {
    let old = tokenize(original);
    let new = tokenize(improved);
    let ops = capture_diff_slices(Algorithm::Myers, &old.words, &new.words);

    let mut b = Builder::default();
    b.gap(old.lead, new.lead);

    let delete_range = |b: &mut Builder, start: usize, len: usize| {
        for i in start..start + len {
            b.delete(old.words[i]);
            b.delete(old.gaps[i]);
        }
    };
    let insert_range = |b: &mut Builder, start: usize, len: usize| {
        for j in start..start + len {
            b.insert(new.words[j]);
            b.insert(new.gaps[j]);
        }
    };

    for op in ops {
        match op {
            DiffOp::Equal {
                old_index,
                new_index,
                len,
            } => {
                for k in 0..len {
                    b.equal(old.words[old_index + k]);
                    b.gap(old.gaps[old_index + k], new.gaps[new_index + k]);
                }
            }
            DiffOp::Delete {
                old_index, old_len, ..
            } => delete_range(&mut b, old_index, old_len),
            DiffOp::Insert {
                new_index, new_len, ..
            } => insert_range(&mut b, new_index, new_len),
            DiffOp::Replace {
                old_index,
                old_len,
                new_index,
                new_len,
            } => {
                delete_range(&mut b, old_index, old_len);
                insert_range(&mut b, new_index, new_len);
            }
        }
    }
    b.flush();
    b.chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rebuild(chunks: &[DiffChunk], side: DiffType) -> String {
        chunks
            .iter()
            .filter(|c| c.kind == DiffType::Equal || c.kind == side)
            .map(|c| c.text.as_str())
            .collect()
    }

    fn check(original: &str, improved: &str) -> Vec<DiffChunk> {
        let chunks = compute_word_diff(original, improved);
        assert_eq!(rebuild(&chunks, DiffType::Delete), original, "özgün metin");
        assert_eq!(rebuild(&chunks, DiffType::Insert), improved, "yeni metin");
        assert!(
            chunks.iter().all(|c| !c.text.is_empty()),
            "boş parça olmamalı"
        );
        for pair in chunks.windows(2) {
            assert_ne!(pair[0].kind, pair[1].kind, "ardışık parçalar birleşmeli");
            assert!(
                !(pair[0].kind == DiffType::Insert && pair[1].kind == DiffType::Delete),
                "silme, eklemeden önce gelmeli"
            );
        }
        chunks
    }

    fn c(kind: DiffType, text: &str) -> DiffChunk {
        DiffChunk {
            kind,
            text: text.into(),
        }
    }

    #[test]
    fn identical_text_is_single_equal_chunk() {
        let chunks = check("Bugün hava çok güzel.", "Bugün hava çok güzel.");
        assert_eq!(chunks, [c(DiffType::Equal, "Bugün hava çok güzel.")]);
    }

    #[test]
    fn empty_inputs() {
        assert!(check("", "").is_empty());
        assert_eq!(check("", "yeni metin"), [c(DiffType::Insert, "yeni metin")]);
        assert_eq!(check("eski metin", ""), [c(DiffType::Delete, "eski metin")]);
    }

    #[test]
    fn single_word_replacement_with_turkish_chars() {
        let chunks = check("Ben yarın okula gidicem.", "Ben yarın okula gideceğim.");
        assert_eq!(
            chunks,
            [
                c(DiffType::Equal, "Ben yarın okula "),
                c(DiffType::Delete, "gidicem."),
                c(DiffType::Insert, "gideceğim."),
            ]
        );
    }

    #[test]
    fn word_granularity_never_splits_words() {
        let chunks = check("kitab okudum", "kitap okudum");
        assert_eq!(
            chunks,
            [
                c(DiffType::Delete, "kitab"),
                c(DiffType::Insert, "kitap"),
                c(DiffType::Equal, " okudum"),
            ]
        );
    }

    #[test]
    fn insertion_and_deletion_in_the_middle() {
        assert_eq!(
            check("a c", "a b c"),
            [
                c(DiffType::Equal, "a "),
                c(DiffType::Insert, "b "),
                c(DiffType::Equal, "c"),
            ]
        );
        assert_eq!(
            check("a b c", "a c"),
            [
                c(DiffType::Equal, "a "),
                c(DiffType::Delete, "b "),
                c(DiffType::Equal, "c"),
            ]
        );
    }

    #[test]
    fn trailing_word_removed_or_added() {
        assert_eq!(
            check("a b", "a"),
            [c(DiffType::Equal, "a"), c(DiffType::Delete, " b")]
        );
        assert_eq!(
            check("a", "a b"),
            [c(DiffType::Equal, "a"), c(DiffType::Insert, " b")]
        );
    }

    #[test]
    fn whitespace_differences_are_preserved_exactly() {
        check("  Şu  çılgın\tTürkler \n", "Şu çılgın Türkler");
        check("İlk satır\nikinci satır", "İlk satır\n\nikinci satır");
        check("ağaç  ığdır", "ağaç ığdır öğle");
        check("   ", "");
        check("", " \n ");
        check("   ", "kelime");
    }

    #[test]
    fn invariant_holds_for_many_turkish_pairs() {
        let samples = [
            "Şişli'de ıhlamur ağaçlarının gölgesinde çay içtik.",
            "Şişlide ıhlamur ağaçlarının gölgesinde, çay içtik",
            "İstanbul'un güzelliği öğleden sonra daha da artıyor; üşüyorum.",
            "Öğleden sonra İSTANBUL'UN güzelliği artıyor.",
            "çok   boşluklu    bir  cümle ",
            "tamamen farklı bir metin",
            "ğüşiöçı ĞÜŞİÖÇI",
            "bir",
            "",
            "bir iki üç dört beş altı yedi sekiz dokuz on",
            "on dokuz sekiz yedi altı beş dört üç iki bir",
            "bir iki iki üç üç üç dört",
        ];
        for a in samples {
            for b in samples {
                check(a, b);
            }
        }
    }

    #[test]
    fn serializes_to_contract_shape() {
        let json = serde_json::to_string(&c(DiffType::Insert, "x")).unwrap();
        assert_eq!(json, r#"{"type":"insert","text":"x"}"#);
        let json = serde_json::to_string(&c(DiffType::Equal, "x")).unwrap();
        assert_eq!(json, r#"{"type":"equal","text":"x"}"#);
        let json = serde_json::to_string(&c(DiffType::Delete, "x")).unwrap();
        assert_eq!(json, r#"{"type":"delete","text":"x"}"#);
    }
}
