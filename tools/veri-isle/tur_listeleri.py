#!/usr/bin/env python3
"""Kök sözlüklerinden sözcük türü (tür) listeleri üretir → veri/islenmis/tur/.

Kaynaklar (veri/kaynak/ altında, git'e girmez):
  zemberek   morfoloji/zemberek-nlp/morphology/src/main/resources/tr/*.dict   Apache-2.0
  starlang   sozluk/starlang-Dictionary/src/main/resources/turkish_dictionary.txt   GPL-3.0
  trmorph    morfoloji/TRmorph/lexicon/*   MIT
  nuve       morfoloji/nuve/nuve/Resources/tr_TR/root.txt   MIT

Çıktı:
  tur_listesi.tsv   kelime, tur, kaynaklar, kaynak_sayisi, sozluk
                    sozluk: "evet" (sozluk.db'de bu türle var; özel adlarda ozel_ad tablosu), "farkli" (sözcük var, bu tür yok), "yok"
  <tur>.txt         en az --esik kaynağın onayladığı sözcükler, satır başına bir sözcük
  OZET.md           sayımlar

Kullanım: python3 -I tools/veri-isle/tur_listeleri.py [--esik 1]
Aynı girdilerle çıktı aynıdır (sıralı yazılır).
"""
import argparse
import re
import sqlite3
import unicodedata
from collections import defaultdict
from pathlib import Path

KOK = Path(__file__).resolve().parents[2]
VERI = KOK / "veri"
KAYNAK = VERI / "kaynak"
CIKTI = VERI / "islenmis" / "tur"

# sozluk.db tanim.tur kodları (tools/sozluk-derle ile aynı sıra) + db'de olmayan iki ek tür
TURLER = ["ad", "eylem", "sıfat", "zarf", "zamir", "edat", "bağlaç", "ünlem",
          "özel ad", "kısaltma", "sayı", "ifade", "diğer", "ikileme", "yansıma"]
DB_KOD = {t: i + 1 for i, t in enumerate(TURLER[:13])}
DOSYA_ADI = {"özel ad": "ozel-ad", "sıfat": "sifat", "bağlaç": "baglac", "ünlem": "unlem",
             "kısaltma": "kisaltma", "sayı": "sayi", "diğer": "diger", "yansıma": "yansima"}
KAYNAK_SIRASI = ["zemberek", "starlang", "trmorph", "nuve"]

ARKA = set("aıouâû")
ON = set("eiöüîê")


def anahtar(s: str) -> str:
    s = unicodedata.normalize("NFC", s).replace("I", "ı").replace("İ", "i").lower()
    return re.sub(r"\s+", " ", s).strip(" .,;:!?\"'")


def mastar(kok: str) -> str:
    """Eylem gövdesine -mak/-mek ekler (zaten mastarsa dokunmaz)."""
    k = kok.strip()
    if k.endswith(("mak", "mek")) and len(k) > 4:
        return k
    for c in reversed(anahtar(k)):
        if c in ARKA:
            return k + "mak"
        if c in ON:
            return k + "mek"
    return k + "mek"


class Toplayici:
    def __init__(self):
        self.kayit = defaultdict(set)      # (anahtar, tur) -> {kaynak}
        self.yazim = {}                    # (anahtar, tur) -> ilk görülen yüzey biçim

    def ekle(self, kelime: str, tur: str, kaynak: str):
        kelime = unicodedata.normalize("NFC", kelime).strip()
        if not kelime or any(ch.isdigit() for ch in kelime) and tur not in ("kısaltma", "sayı"):
            return
        if tur != "kısaltma" and re.search(r"[^\w\s'’\-]|_", kelime):
            return                         # biçimleme kalıntısı (&, @, :, ^ ...)
        if tur == "eylem":
            kelime = mastar(kelime)
        a = anahtar(kelime)
        if not a or len(a) > 60:
            return
        self.kayit[(a, tur)].add(kaynak)
        if tur != "özel ad" and tur != "kısaltma":
            kelime = a
        self.yazim.setdefault((a, tur), kelime)


# --- Zemberek -----------------------------------------------------------------
ZEMBEREK_TUR = {"Noun": "ad", "Adj": "sıfat", "Adv": "zarf", "Verb": "eylem", "Pron": "zamir",
                "Postp": "edat", "Conj": "bağlaç", "Interj": "ünlem", "Prop": "özel ad",
                "Abbrv": "kısaltma", "Num": "sayı", "Det": "sıfat", "Dup": "ikileme", "Ques": "diğer"}
ZEMBEREK_DOSYA = {  # dosya -> varsayılan tür (P: yoksa)
    "master-dictionary.dict": None, "non-tdk.dict": None, "informal.dict": None,
    "abbreviations.dict": "kısaltma", "proper.dict": "özel ad", "person-names.dict": "özel ad",
    "locations-tr.dict": "özel ad", "proper-from-corpus.dict": "özel ad",
}


def zemberek(t: Toplayici):
    d = KAYNAK / "morfoloji/zemberek-nlp/morphology/src/main/resources/tr"
    for ad, varsayilan in ZEMBEREK_DOSYA.items():
        for satir in open(d / ad, encoding="utf-8"):
            satir = satir.strip()
            if not satir or satir.startswith("#"):
                continue
            m = re.match(r"^(.+?)\s*(?:\[(.*)\])?$", satir)
            kelime, nitelik = m.group(1).strip(), m.group(2) or ""
            p = re.search(r"P:\s*([A-Za-z]+)", nitelik)
            if p:
                tur = ZEMBEREK_TUR.get(p.group(1))
                if p.group(1) == "Noun" and "Prop" in nitelik:
                    tur = "özel ad"
            elif varsayilan:
                tur = varsayilan
            elif re.search(r"m[ae]k$", kelime):
                tur = "eylem"
            elif kelime[:1].isupper():
                tur = "özel ad"
            else:
                tur = "ad"
            if tur:
                t.ekle(kelime, tur, "zemberek")


# --- Starlang -----------------------------------------------------------------
STARLANG_TUR = {"CL_ISIM": "ad", "CL_FIIL": "eylem", "IS_ADJ": "sıfat", "IS_PUREADJ": "sıfat",
                "IS_ADVERB": "zarf", "IS_ZM": "zamir", "IS_POSTP": "edat", "IS_CONJ": "bağlaç",
                "IS_INTERJ": "ünlem", "IS_OA": "özel ad", "IS_KIS": "kısaltma", "IS_SAYI": "sayı",
                "IS_ORD": "sayı", "IS_DET": "sıfat", "IS_DUP": "ikileme", "IS_QUES": "diğer"}


def starlang(t: Toplayici):
    f = KAYNAK / "sozluk/starlang-Dictionary/src/main/resources/turkish_dictionary.txt"
    for satir in open(f, encoding="utf-8"):
        p = satir.split()
        if len(p) < 2:
            continue
        for etiket in p[1:]:
            tur = STARLANG_TUR.get(etiket)
            if tur:
                kelime = p[0]
                if tur in ("özel ad",):
                    kelime = kelime[:1].upper() + kelime[1:] if kelime[:1] != "i" else "İ" + kelime[1:]
                t.ekle(kelime, tur, "starlang")


# --- TRmorph ------------------------------------------------------------------
def trmorph_tur(etiket: str, dosya: str):
    if dosya == "abbreviation" or etiket.endswith("_abbr") or etiket == "N_unit":
        return "kısaltma"
    if etiket.startswith("NP"):
        return "özel ad"
    if etiket.startswith("N"):
        return "ad"
    if etiket.startswith("AdjPart"):
        return None
    if etiket.startswith("Adj"):
        return "sıfat"
    if etiket.startswith("Adv"):
        return "zarf"
    if etiket.startswith("V"):
        return "eylem"
    if "Prn" in etiket:
        return "zamir"
    if "PostP" in etiket:
        return "edat"
    if etiket.startswith("Cnj"):
        return "bağlaç"
    if etiket.startswith("Interj"):
        return "ünlem" if dosya != "emoticon" else None
    if etiket.startswith("Det"):
        return "sıfat"
    if etiket.startswith("Onom"):
        return "yansıma"
    if etiket.startswith("Num"):
        return "sayı"
    return None


def trmorph(t: Toplayici):
    d = KAYNAK / "morfoloji/TRmorph/lexicon"
    atla = {"part-word.sh", "todo", "tinglish", "common_typos", "childes-forms", "punctuation",
            "symbol", "emoticon", "alpha", "clitics", "part_word", "reduplication.part"}
    for f in sorted(d.iterdir()):
        if f.name in atla or not f.is_file():
            continue
        for satir in open(f, encoding="utf-8", errors="replace"):
            satir = satir.split("!")[0].strip()
            m = re.match(r"^(\S+(?:%\s\S+)*)\s+([A-Za-z_]+)\s*;", satir)
            if not m:
                continue
            kelime = m.group(1).replace("% ", " ").replace("%", "")
            kelime = kelime.split(":")[0]                       # lexc üst:alt → üst biçim
            kelime = re.sub(r"@[A-Za-z]+@", "", kelime)              # @del@, @dup@ ses olayı işaretleri
            kelime = re.sub(r"\^s[A-Z]+", "", kelime).replace("^", "").replace("ˈ", "")
            tur = trmorph_tur(m.group(2), f.name)
            if f.name == "reduplication" and tur in ("sıfat", "zarf") and " " in kelime:
                tur = "ikileme"
            if tur:
                t.ekle(kelime, tur, "trmorph")


# --- Nuve ---------------------------------------------------------------------
NUVE_TUR = {"ISIM": "ad", "TAMLAMA": "ad", "alıntı/isim": "ad", "SIFAT": "sıfat", "FIIL": "eylem",
            "OZEL": "özel ad", "ZARF": "zarf", "YANSIMA": "yansıma", "UNLEM": "ünlem",
            "BAGLAC": "bağlaç", "SAYI": "sayı", "IKILEME": "ikileme", "SORU": "diğer"}


def nuve(t: Toplayici):
    f = KAYNAK / "morfoloji/nuve/nuve/Resources/tr_TR/root.txt"
    for satir in open(f, encoding="utf-8"):
        p = satir.rstrip("\n").split("\t")
        if len(p) < 6:
            continue
        etiket = p[5]
        tur = NUVE_TUR.get(etiket)
        if tur is None:
            tur = "edat" if etiket.startswith("EDAT") else "zamir" if etiket.startswith("ZAMIR") else None
        if tur:
            t.ekle(p[0], tur, "nuve")


def sozluk_turleri():
    db = VERI / "sozluk.db"
    if not db.exists():
        return {}, set()
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    s = defaultdict(set)
    for a, tur in c.execute("select k.anahtar, t.tur from tanim t join kelime k on k.id=t.kelime_id"):
        s[a].add(tur)
    for (a,) in c.execute("select anahtar from kelime"):
        s.setdefault(a, set())
    ozel = {d for (d,) in c.execute("select duz from ozel_ad")}
    return s, ozel


DUZ = str.maketrans("çğıöşüâîû", "cgiosuaiu")


def duz(a: str) -> str:
    return a.translate(DUZ)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--esik", type=int, default=1, help="<tur>.txt için en az kaynak sayısı")
    arg = ap.parse_args()

    t = Toplayici()
    for f in (zemberek, starlang, trmorph, nuve):
        f(t)
    db, ozel = sozluk_turleri()
    CIKTI.mkdir(parents=True, exist_ok=True)

    satirlar = []
    for (a, tur), ks in t.kayit.items():
        if tur == "özel ad" and duz(a) in ozel:
            durum = "evet"
        elif a in db:
            durum = "evet" if DB_KOD.get(tur) in db[a] else "farkli"
        else:
            durum = "yok"
        satirlar.append((a, tur, t.yazim[(a, tur)], [k for k in KAYNAK_SIRASI if k in ks], durum))
    satirlar.sort(key=lambda r: (r[0], TURLER.index(r[1])))

    with open(CIKTI / "tur_listesi.tsv", "w", encoding="utf-8") as f:
        f.write("kelime\ttur\tkaynaklar\tkaynak_sayisi\tsozluk\n")
        for a, tur, yaz, ks, durum in satirlar:
            f.write(f"{yaz}\t{tur}\t{','.join(ks)}\t{len(ks)}\t{durum}\n")

    sayim = defaultdict(lambda: defaultdict(int))
    for tur in TURLER:
        secili = [r for r in satirlar if r[1] == tur and len(r[3]) >= arg.esik]
        with open(CIKTI / f"{DOSYA_ADI.get(tur, tur)}.txt", "w", encoding="utf-8") as f:
            for r in secili:
                f.write(r[2] + "\n")
        for r in [r for r in satirlar if r[1] == tur]:
            s = sayim[tur]
            s["toplam"] += 1
            s[f"k{min(len(r[3]), 3)}"] += 1
            s[r[4]] += 1
            for k in r[3]:
                s[k] += 1

    with open(CIKTI / "OZET.md", "w", encoding="utf-8") as f:
        f.write("# Tür listeleri — özet\n\n`tools/veri-isle/tur_listeleri.py` üretir; elle düzenlenmez. "
                f"`<tür>.txt` dosyaları en az {arg.esik} kaynağın onayladığı sözcükleri içerir.\n\n")
        f.write("| Tür | Toplam | 1 kaynak | 2 kaynak | 3+ kaynak | zemberek | starlang | trmorph | nuve "
                "| sozluk.db'de aynı tür | sözcük var, tür farklı | sozluk.db'de yok |\n")
        f.write("|---|" + "---:|" * 11 + "\n")
        for tur in TURLER:
            s = sayim[tur]
            f.write(f"| {tur} | {s['toplam']} | {s['k1']} | {s['k2']} | {s['k3']} | {s['zemberek']} | "
                    f"{s['starlang']} | {s['trmorph']} | {s['nuve']} | {s['evet']} | {s['farkli']} | {s['yok']} |\n")
    print(open(CIKTI / "OZET.md", encoding="utf-8").read())


if __name__ == "__main__":
    main()
