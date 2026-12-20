// Anlamsal araçların (arama, benzeyenler, tekrarlar, bölüm benzerliği) ortak parçaları:
// belgeden paragraf toplama ve paragrafları parça parça, durdurulabilir biçimde dizinleme.
import type { Node as PMNode } from '@tiptap/pm/model';
import { anlamDizinle } from '$lib/api';

/** Bundan kısa paragraflar ("— Evet.") işlenmez: her şeye yakın çıkarlar. */
export const EN_AZ_KELIME = 4;
/** Bir dizinleme çağrısında gönderilen paragraf sayısı (ilerleme bu adımlarla güncellenir). */
const PARTI = 16;
const OZET = 180;

export interface Paragraf {
	metin: string;
	/** Paragraf içeriğinin belgedeki [from, to) aralığı */
	from: number;
	to: number;
}

export interface Ilerleme {
	yapilan: number;
	toplam: number;
	/** Önbellekte olmadığı için yeni işlenen paragraf sayısı */
	yeni: number;
}

export function anlamParagraflari(doc: PMNode): Paragraf[] {
	const liste: Paragraf[] = [];
	doc.descendants((node, pos) => {
		if (!node.isTextblock) return true;
		const metin = node.textContent.trim();
		if (metin.split(/\s+/).filter((k) => /\p{L}/u.test(k)).length >= EN_AZ_KELIME) {
			liste.push({ metin, from: pos + 1, to: pos + 1 + node.content.size });
		}
		return false;
	});
	return liste;
}

/**
 * Paragrafları parça parça dizinler; önbellektekiler anında geçer. `durduruldu` true dönerse
 * yarıda bırakır ve false döndürür.
 */
export async function parcaParcaDizinle(
	metinler: string[],
	ilerle: (i: Ilerleme) => void,
	durduruldu: () => boolean
): Promise<boolean> {
	let yeni = 0;
	ilerle({ yapilan: 0, toplam: metinler.length, yeni });
	for (let i = 0; i < metinler.length; i += PARTI) {
		if (durduruldu()) return false;
		yeni += await anlamDizinle(metinler.slice(i, i + PARTI));
		ilerle({ yapilan: Math.min(i + PARTI, metinler.length), toplam: metinler.length, yeni });
	}
	return !durduruldu();
}

/** Metin değiştiyse paragrafı metninden yeniden bulur. */
export function paragrafiBul(doc: PMNode, eskiBelge: PMNode | null, p: Paragraf): Paragraf | undefined {
	if (eskiBelge && doc.eq(eskiBelge)) return p;
	return anlamParagraflari(doc).find((q) => q.metin === p.metin);
}

export function ozet(metin: string, uzunluk = OZET): string {
	return metin.length > uzunluk ? metin.slice(0, uzunluk) + '…' : metin;
}
