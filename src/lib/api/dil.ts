// LLM'siz dil özellikleri — biçimbilim (kök, ek, çekim, hece, deasciify).
// Rust tarafı: src-tauri/src/dil/ (akana-core üzerine). Sözlük komutları ayrı dosyada: sozluk.ts
import { invoke } from './kopru';

/** Sözcük türü, Türkçe etiketle: "Ad", "Fiil", "Sıfat", "Zarf", "Zamir", "Sayı", "Edat", "Bağlaç", "Ünlem", "Özel ad" ... */
export type SozcukTuru = string;

export interface EkBilgisi {
	/** Ekin yüzey biçimi (ör. "lar", "ımız", "dan"); kök parçası için boş olabilir */
	bicim: string;
	/** Çözümleyici etiketi (ör. "A3pl", "P1pl", "Abl") */
	etiket: string;
	/** Türkçe açıklama (ör. "çoğul", "1. çoğul iyelik", "ayrılma hâli"); bilinmeyen etiket için etiketin kendisi */
	aciklama: string;
}

export interface KelimeCozumu {
	/** Sözlük biçimi: adlar yalın ("kitap"), fiiller mastar ("gitmek"), özel adlar büyük harfle */
	kok: string;
	tur: SozcukTuru;
	/** Kökten sonraki ekler, sırayla (salt tür etiketi ve örtük 3. tekil gibi yüzeyde karşılığı olmayanlar hariç) */
	ekler: EkBilgisi[];
	/** Okunur gösterim: "kitap + lar + ımız + dan" */
	gosterim: string;
	/** 0..1 arası göreli olasılık; yalnızca sıralama içindir */
	puan: number;
}

export interface KelimeAnalizi {
	kelime: string;
	/** false ise sözlükte çözümleme bulunamadı; cozumler boştur */
	bilinen: boolean;
	/** En olası çözüm başta; aynı (kök, tür, ekler) yinelenmez */
	cozumler: KelimeCozumu[];
	/** Bilinmeyen kelime için ek budayarak tahmin edilen kök (yoksa null) */
	tahminiKok: string | null;
	heceler: string[];
}

export interface CekimSatiri {
	/** Satır başlığı: "Yalın", "Belirtme (-i)", "ben", "sen" ... */
	etiket: string;
	/** Sütun sırasıyla biçimler; üretilemeyen hücre boş string */
	hucreler: string[];
}

export interface CekimBolumu {
	/** "Hâl ekleri", "İyelik ekleri", "Şimdiki zaman (-yor)", "Geniş zaman" ... */
	baslik: string;
	/** "Tekil", "Çoğul" ya da "Olumlu", "Olumsuz" ... */
	sutunlar: string[];
	satirlar: CekimSatiri[];
}

export interface CekimTablosu {
	kok: string;
	tur: SozcukTuru;
	bolumler: CekimBolumu[];
}

/** Tek kelimeyi çözümler (çekimli biçim verilebilir). */
export const dilCozumle = (kelime: string) => invoke<KelimeAnalizi>('dil_cozumle', { kelime });

/**
 * Kelimenin köküne göre çekim tablosu üretir. Çekimli biçim verilirse önce kökü bulunur.
 * `tur` verilirse ("Ad" | "Fiil") o türdeki çözüm seçilir. Ad/sıfat: hâl × tekil/çoğul ve iyelik;
 * fiil: zamanlar/kipler × kişi × olumlu/olumsuz. Çekilemeyen kelimede hata (string) döner.
 */
export const dilCekimle = (kelime: string, tur?: string) =>
	invoke<CekimTablosu>('dil_cekimle', { kelime, tur });

export const dilHecele = (kelime: string) => invoke<string[]>('dil_hecele', { kelime });

/** Bir çağrıda sorulabilecek en çok kelime (arka uçtaki sınırla aynı). */
export const YAZIM_SORGU_SINIRI = 2000;

/** Yazım denetimi: kelimelerden hangileri doğru yazılmış (çözümleyici ve sözlük tabloları). */
export const dilYazimDenetle = (kelimeler: string[]) =>
	invoke<boolean[]>('dil_yazim_denetle', { kelimeler });

/** Yanlış yazılmış kelime için arka ucun önerisi ("farkettim" → "fark ettim"); yoksa `null`. */
export const dilYazimOnerisi = (kelime: string) =>
	invoke<string | null>('dil_yazim_onerisi', { kelime });

/** ASCII yazılmış Türkçe metni Türkçe karakterlere çevirir (öneri niteliğindedir). */
export const dilDeasciify = (metin: string) => invoke<string>('dil_deasciify', { metin });

export interface KokSayimi {
	kok: string;
	tur: SozcukTuru;
	adet: number;
	/** Metinde bu köke bağlanan farklı yüzey biçimleri */
	bicimler: string[];
}

/**
 * Metindeki kelimeleri en olası köklerine indirger ve kök sıklığını döner (çoktan aza).
 * Etkisiz kelimeler dâhildir; süzme arayüzde yapılır. Tekrar eden sözcükleri bulmak içindir.
 */
export const dilKokSayimi = (metin: string, limit?: number) =>
	invoke<KokSayimi[]>('dil_kok_sayimi', { metin, limit });

export interface Okunabilirlik {
	/** Ateşman puanı, 0–100; büyük olan kolaydır */
	puan: number;
	duzey: 'çok kolay' | 'kolay' | 'orta' | 'zor' | 'çok zor';
}

/** Bir bölümün ya da metnin karşılaştırılabilir ölçüleri */
export interface BolumOlcumu {
	kelime: number;
	cumle: number;
	/** Cümle başına kelime */
	ortalamaCumle: number;
	okunabilirlik: Okunabilirlik | null;
	/** 100 kelimelik pencerelerde farklı kök yüzdesi; 100 kelimeden kısa metinde null */
	cesitlilik: number | null;
	/** Yüklemi edilgen cümlelerin yüzdesi */
	edilgen: number | null;
}

/** Bölümlerin ölçüleri, verilen sırayla. */
export const dilBolumOlcumleri = (metinler: string[]) =>
	invoke<BolumOlcumu[]>('dil_bolum_olcumleri', { metinler });

/**
 * `yeniler`i `kelime`nin ekleriyle çekimler ("güzeldi" + "hoş" → "hoştu").
 * `kok` kelimenin sözlük biçimidir. Üretilemeyen biçim null döner.
 */
export const dilUyarla = (kelime: string, kok: string, yeniler: string[]) =>
	invoke<(string | null)[]>('dil_uyarla', { kelime, kok, yeniler });

/** Hedef okur: 6–8 yaş, 9–11 yaş, 12–14 yaş, yetişkin */
export type Okur = 'ilk-okuma' | 'cocuk' | 'genc' | 'yetiskin';

/** Metinde [bas, son) aralığı (bölüm metninde JavaScript dizgi konumları) */
interface EditorAraligi {
	bas: number;
	son: number;
}

export interface EditorYeri {
	aralik: EditorAraligi;
	/** Uzunsa kısaltılmış alıntı */
	metin: string;
}

export interface EditorIsareti extends EditorYeri {
	neden: string;
}

export interface EditorBolumu {
	baslik: string;
	olcum: BolumOlcumu;
	/** Konuşma dışındaki cümleler */
	anlatiCumlesi: number;
	/** Kelimelerin yüzde kaçı konuşmada */
	diyalog: number;
	devrikOrani: number | null;
	/** Gerçek sayı; `devrik` listesi kırpılmış olabilir */
	devrikSayisi: number;
	devrik: EditorYeri[];
	/** Anlatının baskın zamanı; belirsizse null */
	zaman: string | null;
	zamanOrani: number | null;
	anlatici: 'birinci' | 'üçüncü' | null;
	kip: EditorIsareti[];
	yarim: EditorIsareti[];
	zamanIfadeleri: EditorYeri[];
	uzunCumleSayisi: number;
	/** Hedef okur için uzun cümleler */
	uzunCumleler: EditorYeri[];
}

export interface YabanciKelime {
	kelime: string;
	neden: 'eskimiş' | 'argo' | 'halk ağzı' | 'alan terimi' | 'az kullanılan';
	tanim: string | null;
	/** Daha bilinen karşılıklar */
	yerine: string[];
	/** [bölüm sırası, bölümdeki yeri] */
	gecisler: [number, EditorAraligi][];
}

export interface UslupSapmasi {
	bolum: number;
	olcu: string;
	deger: string;
	/** Öteki bölümlerdeki olağan değer */
	olagan: string;
}

export interface KisiOzelligi {
	kisi: string;
	ozellik: 'göz rengi' | 'saç rengi' | 'yaş' | 'boy';
	celiski: boolean;
	gecisler: { bolum: number; deger: string; aralik: EditorAraligi; metin: string }[];
}

export interface EditorRaporu {
	bolumler: EditorBolumu[];
	ozellikler: KisiOzelligi[];
	kelimeler: YabanciKelime[];
	sapmalar: UslupSapmasi[];
}

/**
 * Bölümleri editör gözüyle değerlendirir (kural ve ölçümle; model gerekmez).
 * `kisiler`: ad dizinindeki kişi adları; boşsa kişi özellikleri aranmaz.
 */
export const editorDegerlendir = (
	bolumler: { baslik: string; metin: string }[],
	kisiler: string[],
	okur: Okur
) => invoke<EditorRaporu>('dil_editor_degerlendir', { bolumler, kisiler, okur });

/**
 * `kelime`nin (yalın ya da çekimli) kökünü paylaşan, metinde geçen bütün biçimler.
 * `kok`: sözlük biçimi; kelime tanınmıyorsa null.
 */
export const dilKokBicimleri = (metin: string, kelime: string) =>
	invoke<{ kok: string | null; bicimler: string[] }>('dil_kok_bicimleri', { metin, kelime });
