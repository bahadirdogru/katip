//! BERT (WordPiece) parçalayıcısı. Dağarcık `veri/vocab.txt` dosyasıdır
//! (dbmdz/bert-base-turkish-cased, MIT); büyük/küçük harf korunur.

use std::collections::HashMap;

const DAGARCIK: &str = include_str!("../veri/vocab.txt");
const BILINMEYEN: u32 = 1;
/// Bundan uzun parçalar dağarcıkta aranmaz (özgün parçalayıcının sınırı).
const EN_UZUN: usize = 100;

pub struct Parcalayici {
    dagarcik: HashMap<Box<str>, u32>,
}

impl Default for Parcalayici {
    fn default() -> Self {
        Self::new()
    }
}

impl Parcalayici {
    /// BERTurk (cased) dağarcığıyla.
    pub fn new() -> Self {
        Self::dagarciktan(DAGARCIK)
    }

    /// Başka bir dağarcıkla (`vocab.txt` içeriği; her satır bir parça).
    pub fn dagarciktan(metin: &str) -> Self {
        let dagarcik = metin
            .lines()
            .enumerate()
            .filter(|(_, s)| !s.is_empty())
            .map(|(i, s)| (Box::from(s), i as u32))
            .collect();
        Self { dagarcik }
    }

    /// Boşluk içermeyen bir kelimenin parça kimlikleri.
    pub fn kelime(&self, kelime: &str) -> Vec<u32> {
        let mut out = Vec::new();
        let mut biriken = String::new();
        for c in kelime.chars() {
            if denetim(c) {
                continue;
            }
            if noktalama(c) || cince(c) {
                self.wordpiece(&biriken, &mut out);
                biriken.clear();
                self.wordpiece(c.encode_utf8(&mut [0; 4]), &mut out);
            } else {
                biriken.push(c);
            }
        }
        self.wordpiece(&biriken, &mut out);
        out
    }

    fn wordpiece(&self, parca: &str, out: &mut Vec<u32>) {
        if parca.is_empty() {
            return;
        }
        if parca.chars().count() > EN_UZUN {
            out.push(BILINMEYEN);
            return;
        }
        let ilk = out.len();
        let mut bas = 0;
        let mut aday = String::new();
        while bas < parca.len() {
            let mut son = parca.len();
            let bulunan = loop {
                if son <= bas {
                    break None;
                }
                aday.clear();
                if bas > 0 {
                    aday.push_str("##");
                }
                aday.push_str(&parca[bas..son]);
                if let Some(&id) = self.dagarcik.get(aday.as_str()) {
                    break Some(id);
                }
                son -= 1;
                while !parca.is_char_boundary(son) {
                    son -= 1;
                }
            };
            match bulunan {
                Some(id) => {
                    out.push(id);
                    bas = son;
                }
                // Tek bir bölümü bile tanınmayan parça bütünüyle bilinmeyendir.
                None => {
                    out.truncate(ilk);
                    out.push(BILINMEYEN);
                    return;
                }
            }
        }
    }
}

fn denetim(c: char) -> bool {
    c == '\u{fffd}'
        || c.is_control()
        || matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}' | '\u{feff}')
}

fn cince(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{2ceaf}' | '\u{2f800}'..='\u{2fa1f}')
}

/// ASCII simgeleri ile Türkçe metinde geçebilecek Unicode noktalama işaretleri.
fn noktalama(c: char) -> bool {
    c.is_ascii_punctuation()
        || matches!(c, '¡' | '§' | '«' | '¶' | '·' | '»' | '¿'
            | '\u{2010}'..='\u{2027}' | '\u{2030}'..='\u{2043}' | '\u{2045}'..='\u{2051}'
            | '\u{2053}'..='\u{205e}' | '\u{3001}'..='\u{3003}' | '\u{3008}'..='\u{3011}')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geri(p: &Parcalayici, kelime: &str) -> Vec<&'static str> {
        let satirlar: Vec<&str> = DAGARCIK.lines().collect();
        p.kelime(kelime)
            .iter()
            .map(|&i| satirlar[i as usize])
            .collect()
    }

    #[test]
    fn parcalar() {
        let p = Parcalayici::new();
        assert_eq!(p.dagarcik["[UNK]"], BILINMEYEN);
        assert_eq!(p.dagarcik["[CLS]"], 2);
        assert_eq!(p.dagarcik["[SEP]"], 3);
        assert_eq!(geri(&p, "kitap"), ["kitap"]);
        assert_eq!(geri(&p, "Ayşe'de"), ["Ayşe", "'", "de"]);
        // Parçalar birleşince kelimeyi verir.
        let birlesik = geri(&p, "geliyormusun").join("").replace("##", "");
        assert_eq!(birlesik, "geliyormusun");
        assert_eq!(p.kelime("𐌰"), [BILINMEYEN]);
        assert_eq!(p.kelime(&"a".repeat(500)), [BILINMEYEN]);
        assert!(p.kelime("\u{200b}").is_empty());
    }
}
