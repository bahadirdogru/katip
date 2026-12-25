import type { Hunspell } from 'hunspell-wasm';
import { readStored, writeStored } from '$lib/stores/storage';

let hunspell: Hunspell | null = null;
let initPromise: Promise<void> | null = null;

export const TURKISH_WORD_SOURCE = '[a-zA-ZçÇğĞıİöÖşŞüÜâÂîÎûÛ]+';

const USER_WORDS_KEY = 'katip-userDictionary';

function loadUserWords(): string[] {
	try {
		const parsed: unknown = JSON.parse(readStored(USER_WORDS_KEY) ?? '[]');
		return Array.isArray(parsed) ? parsed.filter((w): w is string => typeof w === 'string') : [];
	} catch {
		return [];
	}
}

/** hunspell-wasm ve sözlükleri tembel yükler (yalnızca tarayıcıda çağrılmalı). */
export async function initSpellChecker(): Promise<void> {
	if (hunspell) return;
	if (initPromise) return initPromise;

	initPromise = (async () => {
		try {
			const [{ createHunspellFromStrings }, aff, dic] = await Promise.all([
				import('hunspell-wasm'),
				fetch('/dictionaries/tr_TR.aff').then((r) => r.text()),
				fetch('/dictionaries/tr_TR.dic').then((r) => r.text())
			]);
			const instance = await createHunspellFromStrings(aff, dic);
			for (const word of loadUserWords()) instance.addWord(word);
			hunspell = instance;
		} catch (err) {
			console.error('Yazım denetleyicisi başlatılamadı:', err);
			initPromise = null;
			throw err;
		}
	})();

	return initPromise;
}

export function isReady(): boolean {
	return hunspell !== null;
}

export function getSuggestions(word: string, max = 5): string[] {
	if (!hunspell) return [];
	try {
		return hunspell.getSpellingSuggestions(word).slice(0, max);
	} catch {
		return [];
	}
}

/** Kelimeyi çalışan sözlüğe ekler ve sonraki oturumlar için saklar. */
export function addWord(word: string): void {
	if (!hunspell) return;
	hunspell.addWord(word);
	(kullaniciKelimeleri ??= new Set(loadUserWords())).add(word);
	const words = loadUserWords();
	if (!words.includes(word)) {
		words.push(word);
		writeStored(USER_WORDS_KEY, JSON.stringify(words));
	}
}

export interface SpellToken {
	word: string;
	from: number;
	to: number;
	/** Kesme işaretinden sonra gelen ek ("Foça’nın" içindeki "nın"); tek başına denetlenmez. */
	ek?: boolean;
}

const HARF = new RegExp(TURKISH_WORD_SOURCE.replace('+', ''));
const KESME = "'’ʼ‘";
// Yazım kararını arka uç verir (çözümleyici ve sözlük tabloları; `dil_yazim_denetle`):
// "hikâye", "TDK", "Bozcaada" doğrudur, "buyuk" yanlıştır. Kararı henüz gelmemiş kelime
// sıraya alınır ve o ana dek işaretlenmez. Arka uç yoksa (tarayıcıda geliştirme) hunspell
// sözlüğü tek başına karar verir; hunspell ayrıca önerileri üretir.
const kararlar = new Map<string, boolean>();
const sorulacak = new Set<string>();
let arkaUcYok = false;
let kullaniciKelimeleri: Set<string> | null = null;

/**
 * Kelime kullanıcının sözlüğünde mi? Küçük harfle eklenen kelimenin cümle başındaki ve
 * tümü büyük harfli yazımı da sayılır.
 */
export function kullanicininKelimesi(word: string): boolean {
	kullaniciKelimeleri ??= new Set(loadUserWords());
	return kullaniciKelimeleri.has(word) || kullaniciKelimeleri.has(word.toLocaleLowerCase('tr-TR'));
}

/** Kelime yanlış yazılmış diye işaretlensin mi? */
export function yanlisMi(word: string): boolean {
	if (word.length < 2) return false;
	if (kullanicininKelimesi(word)) return false;
	if (arkaUcYok) return hunspell !== null && !hunspell.testSpelling(word);
	const karar = kararlar.get(word);
	if (karar === undefined) {
		sorulacak.add(word);
		return false;
	}
	return !karar;
}

/**
 * Sıradaki kelimelerin kararını arka uçtan ister (çağrı başına en çok `sinir` kelime; kalanı
 * sonraki çağrıya kalır). Yeni karar geldiyse `true` döner: işaretler yeniden hesaplanmalıdır.
 * Arka uca ulaşılamazsa bundan sonra hunspell sözlüğü kullanılır.
 */
export async function kararlariSor(
	sor: (kelimeler: string[]) => Promise<boolean[]>,
	sinir: number
): Promise<boolean> {
	if (arkaUcYok || sorulacak.size === 0) return false;
	const kelimeler = [...sorulacak].slice(0, sinir);
	for (const k of kelimeler) sorulacak.delete(k);
	try {
		const yanit = await sor(kelimeler);
		kelimeler.forEach((k, i) => kararlar.set(k, yanit[i] === true));
	} catch {
		arkaUcYok = true;
	}
	return true;
}

export function tokenize(text: string): SpellToken[] {
	const tokens: SpellToken[] = [];
	for (const match of text.matchAll(new RegExp(TURKISH_WORD_SOURCE, 'g'))) {
		const i = match.index;
		const ek = i >= 2 && KESME.includes(text[i - 1]) && HARF.test(text[i - 2]);
		tokens.push({
			word: match[0],
			from: i,
			to: i + match[0].length,
			...(ek ? { ek } : {})
		});
	}
	return tokens;
}
