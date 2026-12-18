// LLM'siz dil bilgisi denetimi — indirilebilir küçük model (GECTurk).
// Rust tarafı: src-tauri/src/dilbilgisi.rs ve crates/katip-dilbilgisi
import { invoke } from '@tauri-apps/api/core';
import type { DownloadProgress } from './types';

export interface DilBilgisiDurumu {
	kurulu: boolean;
	/** Model dosyasının boyutu (bayt) */
	boyut: number;
}

export interface DilBilgisiBulgusu {
	/** Metindeki [bas, son) aralığı (JavaScript dizini) */
	bas: number;
	son: number;
	asil: string;
	oneri: string;
	/** Kuralın kısa açıklaması */
	aciklama: string;
}

export const dilbilgisiDurumu = () => invoke<DilBilgisiDurumu>('dilbilgisi_durumu');

/** Modeli arka planda indirir; ilerleme `download-progress` olayıyla ('dilbilgisi') gelir. */
export const dilbilgisiIndir = () => invoke<void>('dilbilgisi_indir');

export const dilbilgisiIndirmeDurumu = () =>
	invoke<DownloadProgress>('dilbilgisi_indirme_durumu');

export const dilbilgisiSil = () => invoke<void>('dilbilgisi_sil');

/**
 * Metinleri (paragrafları) denetler; bulgular metinlerle aynı sıradadır.
 * `ayriDe`, ayrı yazılmış bulunma ekini de ("sen de kalmış" → "sende") önerir;
 * doğru yazılmış "de/da"yı da işaretleyebildiği için isteğe bağlıdır.
 */
export const dilbilgisiDenetle = (metinler: string[], ayriDe: boolean) =>
	invoke<DilBilgisiBulgusu[][]>('dilbilgisi_denetle', { metinler, ayriDe });

// ---------------------------------------------------------------------------
// Eş anlamlıları cümleye göre sıralama — indirilebilir BERTurk modeli.
// ---------------------------------------------------------------------------

/** Cümleye göre sıralanmış eş anlamlı. */
export interface SiraliAday {
	/** Sözlükteki biçimi */
	kelime: string;
	/** Hedefin ekleriyle çekimlenmiş biçimi (hedef çekimliyse ve üretilebildiyse) */
	bicim: string | null;
	/** Büyük olan daha uygun; puanlanamadıysa null */
	puan: number | null;
}

export const baglamDurumu = () => invoke<DilBilgisiDurumu>('baglam_durumu');

/** Modeli arka planda indirir; ilerleme `download-progress` olayıyla ('baglam') gelir. */
export const baglamIndir = () => invoke<void>('baglam_indir');

export const baglamIndirmeDurumu = () => invoke<DownloadProgress>('baglam_indirme_durumu');

export const baglamSil = () => invoke<void>('baglam_sil');

/**
 * `adaylar`ı, metinde `once` + `kelime` + `sonra` sırasıyla duran hedefin yerine
 * ne kadar oturduklarına göre sıralar (bağlam hedefin cümlesiyle sınırlanır).
 * `kok` verilirse adaylar hedefin ekleriyle çekimlenerek puanlanır.
 */
export const baglamSirala = (
	once: string,
	sonra: string,
	kelime: string,
	kok: string | null,
	adaylar: string[]
) => invoke<SiraliAday[]>('baglam_sirala', { once, sonra, kelime, kok, adaylar });
