// Çevrimdışı sözlük komutları (LLM gerekmez). Rust tarafı: src-tauri/src/sozluk.rs +
// commands.rs (sozluk_*); dönen yapılar crates/katip-sozluk/src/oku.rs içindekilerle
// birebirdir (camelCase JSON). Arayüz alanları bir arka uç sınamasıyla gerçek JSON'a
// karşı doğrulanır; burada alan eklerken/çıkarırken Rust yapısını da güncelleyin.
// Veritabanı bulunamazsa her komut "Sözlük veritabanı bulunamadı …" metniyle reddedilir.
import { invoke } from '@tauri-apps/api/core';
import type { BolumOlcumu } from './dil';

/** Kaynak kodu (ör. "kenet", "vikisozluk"); ayrıntıları `sozlukKaynaklar()` verir. */
export type KaynakKodu = string;

/** Sorgunun maddeyle nasıl eşleştiği: birebir, aksansız ("kagit" → "kâğıt") ya da çekimli biçimden köke. */
export type Eslesme = 'tam' | 'duz' | 'cekim';

export type SozlukTuru =
	| 'ad'
	| 'eylem'
	| 'sifat'
	| 'zarf'
	| 'zamir'
	| 'edat'
	| 'baglac'
	| 'unlem'
	| 'ozel-ad'
	| 'kisaltma'
	| 'sayi'
	| 'ifade'
	| 'diger';

export type SozTipi = 'deyim' | 'atasozu';
export type OzelAdTuru = 'kisi' | 'yer';
export type Cinsiyet = 'erkek' | 'kadin' | 'uniseks';

export interface Ornek {
	metin: string;
	/** Alıntının yazarı (kaynak belirtmişse) */
	yazar: string | null;
}

export interface Tanim {
	/** Madde içi anlam numarası (1'den başlar) */
	no: number;
	metin: string;
	/** Kullanım etiketleri: "mecaz", "eskimiş", "halk ağzında" ... */
	etiketler: string[];
	ornekler: Ornek[];
	ornekKaynagi: KaynakKodu | null;
	/** Bu tanımı veren kaynaklar, öncelik sırasıyla */
	kaynaklar: KaynakKodu[];
	/** Yalnızca bu anlamdaki eş anlamlılar (en çok 12) */
	esAnlamlilar: string[];
}

export interface TurGrubu {
	tur: SozlukTuru;
	/** Türün Türkçe adı: "ad", "sıfat" ... */
	turAdi: string;
	tanimlar: Tanim[];
}

export interface Iliskili {
	kelime: string;
	kaynaklar: KaynakKodu[];
	/** Sıklık sırası (1 = en sık); bilinmiyorsa null */
	siklikSirasi: number | null;
}

export interface SozAnlami {
	metin: string;
	ornek: string | null;
	kaynaklar: KaynakKodu[];
}

/** Deyim ya da atasözü */
export interface Soz {
	id: number;
	tip: SozTipi;
	metin: string;
	anlamlar: SozAnlami[];
	kaynaklar: KaynakKodu[];
}

/** Yazım listesi kaydı */
export interface Yazim {
	kelime: string;
	/** Ek aldığında son sesin değişimi (ör. "-ğı") */
	ek: string | null;
	kaynaklar: KaynakKodu[];
}

/** Bir madde başının tüm bilgisi */
export interface Girdi {
	kelime: string;
	eslesme: Eslesme;
	siklikSirasi: number | null;
	/** Köken (ör. "Arapça uʿcūbe") */
	koken: string | null;
	/** Söyleyiş (ör. "acu:be") */
	telaffuz: string | null;
	kokenKaynagi: KaynakKodu | null;
	yazim: Yazim | null;
	turler: TurGrubu[];
	esAnlamlilar: Iliskili[];
	zitAnlamlilar: Iliskili[];
	/** Sözcüğü içeren deyimler (en çok 60; toplamı deyimSayisi) */
	deyimler: Soz[];
	deyimSayisi: number;
	atasozleri: Soz[];
	atasozuSayisi: number;
	/** Birleşik sözler ve bu sözcükle başlayan çok sözcüklü maddeler (en çok 80) */
	birlesikler: string[];
	/** Aksansız yazımı aynı olan başka maddeler ("kar" için "kâr") */
	benzerYazilanlar: string[];
}

/** Kayıt sayıları (kaynak başına ya da toplam) */
export interface Sayim {
	madde: number;
	tanim: number;
	esAnlam: number;
	zitAnlam: number;
	deyim: number;
	atasozu: number;
	cekim: number;
	siklik: number;
	etkisiz: number;
	yanlis: number;
	yazim: number;
	ozelAd: number;
	bulmaca: number;
	birlesik: number;
	koken: number;
}

export interface KaynakKaydi {
	id: number;
	kod: KaynakKodu;
	ad: string;
	url: string;
	lisans: string;
	lisansUrl: string;
	atif: string;
	notlar: string;
	tarih: string | null;
	sha256: string | null;
	/** Bu derlemeye katıldı mı? */
	dahil: boolean;
	sayim: Sayim;
}

/** Toplam sayımlar; Rust tarafında Sayim alanları düzleştirilmiştir (flatten). */
export type Istatistik = Sayim & {
	semaSurumu: number;
	/** kelime tablosundaki satır sayısı */
	kelime: number;
	/** Tekil tanım metni sayısı */
	anlamMetni: number;
};

/** Bilinen yazım yanlışı ve doğrusu */
export interface Duzeltme {
	yanlis: string;
	dogru: string;
	aciklama: string | null;
	kaynak: KaynakKodu;
}

export interface OzelAd {
	ad: string;
	tur: OzelAdTuru;
	cinsiyet: Cinsiyet | null;
	koken: string | null;
	soyleyis: string | null;
	anlam: string | null;
	kaynaklar: KaynakKodu[];
}

export interface Bulmaca {
	soru: string;
	cevap: string;
	kaynaklar: KaynakKodu[];
}

/** Madde başını arar (büyük/küçük harf ve aksan duyarsız; çekimli biçim köke yönlenir). Yoksa null. */
export const sozlukAra = (kelime: string) => invoke<Girdi | null>('sozluk_ara', { kelime });

/** Ön eke göre madde başı önerir (varsayılan 8, en çok 50). */
export const sozlukOnerile = (onek: string, limit?: number) =>
	invoke<string[]>('sozluk_onerile', { onek, limit });

export const sozlukEsAnlamlilar = (kelime: string) =>
	invoke<Iliskili[]>('sozluk_es_anlamlilar', { kelime });

export const sozlukZitAnlamlilar = (kelime: string) =>
	invoke<Iliskili[]>('sozluk_zit_anlamlilar', { kelime });

/**
 * Deyim ve atasözlerinde (metin + anlam) tam metin araması; sorgudaki her sözcük ön ek
 * olarak aranır. `tip` verilmezse ikisi birden (varsayılan 50, en çok 200 sonuç).
 */
export const sozlukDeyimAra = (sorgu: string, tip?: SozTipi, limit?: number) =>
	invoke<Soz[]>('sozluk_deyim_ara', { sorgu, tip, limit });

export const sozlukRastgeleAtasozu = () => invoke<Soz | null>('sozluk_rastgele_atasozu');

/** Kaynaklar: ad, lisans, atıf ve kayıt sayıları ("Kaynaklar" ekranı). */
export const sozlukKaynaklar = () => invoke<KaynakKaydi[]>('sozluk_kaynaklar');

export const sozlukIstatistik = () => invoke<Istatistik>('sozluk_istatistik');

/** Kelime bilinen bir yazım yanlışıysa doğrusunu verir ("herkez" → "herkes"). */
export const sozlukYanlisYazim = (kelime: string) =>
	invoke<Duzeltme | null>('sozluk_yanlis_yazim', { kelime });

/** Yazım kılavuzu kaydı (yalnızca birebir, aksanlı yazım eşleşir). */
export const sozlukYazim = (kelime: string) => invoke<Yazim | null>('sozluk_yazim', { kelime });

/** Kişi ve yer adları (aksan duyarsız; birebir yazım önce). */
export const sozlukOzelAd = (kelime: string) => invoke<OzelAd[]>('sozluk_ozel_ad', { kelime });

/** Bulmaca sorularında ve yanıtlarında arama (varsayılan 20, en çok 100). */
export const sozlukBulmacaAra = (sorgu: string, limit?: number) =>
	invoke<Bulmaca[]>('sozluk_bulmaca_ara', { sorgu, limit });

/** Tüm etkisiz (stop) sözcükler, alfabetik. */
export const sozlukEtkisizKelimeler = () => invoke<string[]>('sozluk_etkisiz_kelimeler');

/** Metinde [bas, son) aralığı (JavaScript dizgi konumları) */
export interface Aralik {
	bas: number;
	son: number;
}

export interface CumleAlintisi {
	aralik: Aralik;
	/** Uzun cümlede kısaltılmış */
	metin: string;
	kelime: number;
}

export interface YakinTekrar {
	kok: string;
	tur: string;
	gecisler: { aralik: Aralik; metin: string }[];
}

/** Art arda aynı kelimeyle başlayan cümleler */
export interface AyniBaslangic {
	/** Küçük harfle */
	kelime: string;
	adet: number;
	/** İlk cümlenin başından son cümlenin sonuna */
	aralik: Aralik;
	/** Her cümlenin ilk kelimesi */
	gecisler: Aralik[];
}

/** Eşiği aşan sıklıkta kullanılan bağlaç ya da dolgu kelimesi */
export interface DolguKelime {
	kelime: string;
	adet: number;
	/** 1000 kelimede geçiş */
	binde: number;
	esik: number;
	gecisler: Aralik[];
}

export interface Uslup {
	olcum: BolumOlcumu;
	/** Tahminî okuma süresi (saniye) */
	okumaSuresi: number;
	zorCumleler: CumleAlintisi[];
	edilgenCumleler: CumleAlintisi[];
	/** Cümlelerin kelime sayıları, metindeki sırayla (ilk 300) */
	uzunluklar: number[];
	/** Beş cümleden az metinde null */
	ritim: 'tekdüze' | 'dengeli' | 'değişken' | null;
	/** Art arda aynı zamanla biten cümleler */
	ayniEkler: { zaman: string; adet: number; aralik: Aralik }[];
	/** Art arda en az üç cümle aynı kelimeyle başlıyorsa */
	ayniBaslangiclar: AyniBaslangic[];
	/** Eşiği aşan bağlaç/dolgu kelimeleri (ve, ki, bir, gibi…); 300 kelimeden kısa metinde boş */
	dolguKelimeler: DolguKelime[];
	/** 25 kelimeden yakın aralıkla yinelenen kökler */
	tekrarlar: YakinTekrar[];
}

/** Yazım tutarsızlığının türü */
export type TutarlilikTuru = 'sapka' | 'bitisik' | 'kesme' | 'buyuk-harf';

export interface YazimBicimi {
	/** Bu biçimin metinde en sık geçen yazılışı */
	yazilis: string;
	adet: number;
	/** Grubun en sık biçimi */
	baskin: boolean;
	gecisler: Aralik[];
}

/** Aynı kelimenin metindeki farklı yazılışları */
export interface YazimGrubu {
	tur: TutarlilikTuru;
	/** Biçimler ayrı kelimeler de olabilecekse açıklama */
	not: string | null;
	/** Çoktan aza */
	bicimler: YazimBicimi[];
}

export interface NadirKelime {
	kelime: string;
	tanim: string | null;
	gecisler: Aralik[];
}

/** Metinde geçen bir deyim, birleşik fiil ya da atasözü */
export interface BulunanSoz {
	soz: Soz;
	/** "yardım etmek" gibi yardımcı fiille kurulan sıradan sözler deyimden ayrılır */
	tur: 'deyim' | 'birlesik-fiil' | 'atasozu';
	gecisler: Aralik[];
	adet: number;
	/** Metindeki farklı yazılışları (ör. "göz attı"), en çok 5 */
	bicimler: string[];
}

export interface MetinIstatistigi {
	/** Boşlukla ayrılmış, en az bir harf ya da rakam içeren parçalar */
	kelime: number;
	/** Yalnızca harfler; rakam, boşluk ve noktalama sayılmaz */
	harf: number;
	/** Sözlükte tanımı olan farklı madde başları; etkisiz kelimeler (ve, bir, bu…) sayılmaz */
	kavram: number;
	/** Geçiş sayıları; farklı söz sayısı `sozler` listesinden çıkar */
	deyim: number;
	birlesikFiil: number;
	atasozu: number;
	/** Çok geçenden aza, eşitlikte metindeki sırayla */
	sozler: BulunanSoz[];
	/** Az bilinen kelimeler, en nadirden başlayarak (en çok 60) */
	nadir: NadirKelime[];
	/** Kavramların köken dağılımı; kökeni kayıtlı olmayanlar (çoğu Türkçe) hariç */
	kokenler: { dil: string; adet: number }[];
	uslup: Uslup;
	/** Yazım tutarsızlıkları: türe göre (şapka, bitişik, kesme, büyük harf), çoktan aza (en çok 60) */
	tutarlilik: YazimGrubu[];
}

/** Metnin kelime, harf, kavram, deyim ve atasözü sayıları (sözlük veritabanına göre). */
export const sozlukMetinIstatistigi = (metin: string) =>
	invoke<MetinIstatistigi>('sozluk_metin_istatistigi', { metin });
