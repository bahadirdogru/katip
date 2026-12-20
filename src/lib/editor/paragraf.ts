// Paragraf düzeyindeki çözümlemeler (ad dizini, duygu akışı) için yardımcılar:
// belgeden paragrafları konumlarıyla toplama, gezinme sırası, kayan ortalama.
// Paragraf metni belge konumlarıyla bire bir eşleşir: metindeki i. karakter `pos + i`'dedir.
import type { Node as PMNode } from '@tiptap/pm/model';

export interface Paragraf {
	metin: string;
	/** Paragraf içeriğinin belgedeki başlangıcı */
	pos: number;
	kelime: number;
}

/** Harf içeren boşlukla ayrılmış parça sayısı. */
export function kelimeSayisi(metin: string): number {
	let n = 0;
	for (const k of metin.split(/\s+/)) if (/\p{L}/u.test(k)) n++;
	return n;
}

/** Satır içi düğümler (görsel, satır sonu) bir karakter yer tutar; konumlar kaymaz. */
function yaprakMetni(dugum: PMNode): string {
	return dugum.type.name === 'hardBreak' ? '\n' : '￼';
}

/** En az `enAzKelime` kelimesi olan metin bloklarını belge sırasıyla toplar. */
export function paragraflariTopla(doc: PMNode, enAzKelime = 1): Paragraf[] {
	const liste: Paragraf[] = [];
	doc.descendants((dugum, pos) => {
		if (!dugum.isTextblock) return true;
		const metin = dugum.textBetween(0, dugum.content.size, undefined, yaprakMetni);
		const kelime = kelimeSayisi(metin);
		if (kelime >= enAzKelime) liste.push({ metin, pos: pos + 1, kelime });
		return false;
	});
	return liste;
}

/** Eski paragrafın yeni listedeki karşılığı: önce aynı sırada, yoksa aynı metinli ilk paragraf. */
export function paragrafiBul(eski: Paragraf, indeks: number, yeniler: Paragraf[]): Paragraf | null {
	if (yeniler[indeks]?.metin === eski.metin) return yeniler[indeks];
	return yeniler.find((p) => p.metin === eski.metin) ?? null;
}

export interface Gezinme {
	anahtar: string;
	sira: number;
}

/** Aynı ögeye tıkladıkça sıradaki geçiş; başka ögeye geçince baştan. */
export function siradakiGecis(onceki: Gezinme | null, anahtar: string, toplam: number): Gezinme {
	const sira = onceki?.anahtar === anahtar ? (onceki.sira + 1) % toplam : 0;
	return { anahtar, sira };
}

/**
 * Ağırlıklı, ortalanmış kayan ortalama: her nokta için [i - yarı, i + yarı] penceresindeki
 * değerlerin ağırlıklı ortalaması (uçlarda pencere daralır).
 */
export function kayanOrtalama(degerler: number[], agirliklar: number[], yariPencere: number): number[] {
	const n = degerler.length;
	// Önek toplamlarıyla O(n).
	const toplam = [0];
	const agirlik = [0];
	for (let i = 0; i < n; i++) {
		const w = Math.max(0, agirliklar[i] ?? 1);
		toplam.push(toplam[i] + degerler[i] * w);
		agirlik.push(agirlik[i] + w);
	}
	const sonuc: number[] = [];
	for (let i = 0; i < n; i++) {
		const bas = Math.max(0, i - yariPencere);
		const son = Math.min(n, i + yariPencere + 1);
		const w = agirlik[son] - agirlik[bas];
		sonuc.push(w > 0 ? (toplam[son] - toplam[bas]) / w : degerler[i]);
	}
	return sonuc;
}

/** Duygu akışının yarı penceresi: toplam paragrafın ~%5'i, en az 5 paragraflık pencere. */
export function duyguYariPenceresi(paragrafSayisi: number): number {
	const pencere = Math.max(5, Math.round(paragrafSayisi * 0.05));
	return Math.floor(pencere / 2);
}

/** Sıralı dizide `x`'e en yakın ögenin sırası (boş dizide -1). */
export function enYakin(xler: number[], x: number): number {
	if (xler.length === 0) return -1;
	let alt = 0;
	let ust = xler.length - 1;
	while (alt < ust) {
		const orta = (alt + ust) >> 1;
		if (xler[orta] < x) alt = orta + 1;
		else ust = orta;
	}
	if (alt > 0 && x - xler[alt - 1] <= xler[alt] - x) return alt - 1;
	return alt;
}
