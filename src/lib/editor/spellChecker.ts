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

export function testSpelling(word: string): boolean {
	if (!hunspell) return true;
	if (word.length < 2) return true;
	if (/^\d+$/.test(word)) return true;
	return hunspell.testSpelling(word);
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
const BUYUK_HARF = /^[A-ZÇĞİÖŞÜÂÎÛ]/;

// Büyük harfle başlayıp yazım sözlüğünde bulunmayan kelimeler arka uca sorulur: bilinen
// özel adlar ("Zeynep", "Bozcaada") işaretlenmez. Yanıt gelene dek kelime işaretlenmez.
const ozelAdlar = new Map<string, boolean>();
const sorulacak = new Set<string>();

/**
 * Yazımı sözlükte bulunmayan kelime işaretlensin mi? Büyük harfle başlayan kelime için
 * özel ad yanıtı henüz yoksa kelime sıraya alınır ve şimdilik işaretlenmez.
 */
export function isaretlenmeli(word: string): boolean {
	if (!BUYUK_HARF.test(word)) return true;
	const bilinen = ozelAdlar.get(word);
	if (bilinen === undefined) {
		sorulacak.add(word);
		return false;
	}
	return !bilinen;
}

/**
 * Sıradaki kelimeleri arka uca sorar. Yeni yanıt geldiyse `true` döner (işaretler yeniden
 * hesaplanmalıdır). Sorgu başarısız olursa kelimeler özel ad sayılmaz.
 */
export async function ozelAdlariSor(
	sor: (kelimeler: string[]) => Promise<boolean[]>
): Promise<boolean> {
	if (sorulacak.size === 0) return false;
	const kelimeler = [...sorulacak];
	sorulacak.clear();
	let yanit: boolean[] = [];
	try {
		yanit = await sor(kelimeler);
	} catch {
		// arka uç yok ya da sözlük açılamadı
	}
	kelimeler.forEach((k, i) => ozelAdlar.set(k, yanit[i] === true));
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
