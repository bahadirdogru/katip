// Dil panelinin editör üzerindeki işlemleri: kelime değiştirme, metne ekleme, kopyalama.
import type { Editor } from '@tiptap/core';
import {
	araligiDegistir,
	buyukHarfiKoru,
	imlecHedefi,
	kelimeAnahtari,
	type KelimeHedefi
} from '$lib/editor/kelime';
import { dilStore } from '$lib/stores/dilStore.svelte';
import { toastStore } from '$lib/stores/toastStore.svelte';

export function izlemeAnahtari(hedef: KelimeHedefi | null): string {
	return hedef ? `${hedef.from}:${hedef.to}:${hedef.metin}` : '';
}

/** İmleç izlemenin, editörün şu anki hedefi için yeniden arama yapmasını önler. */
export function izlemeyiEsitle(editor: Editor) {
	dilStore.sonIzlenen = izlemeAnahtari(imlecHedefi(editor.state));
}

/**
 * İmleç altındaki kelimeyi (ya da seçimi) `yeni` ile tek geri alma adımında değiştirir.
 * `beklenen` verilirse yalnızca hedef o kelimeyse değiştirir (yazım düzeltmesi).
 */
export function hedefiDegistir(
	editor: Editor,
	yeni: string,
	secenekler: { beklenen?: string; cekimli?: boolean } = {}
): boolean {
	const hedef = imlecHedefi(editor.state);
	if (!hedef) {
		toastStore.warning('İmleç bir kelimenin üzerinde değil. Önce metinde değiştirilecek kelimeye tıklayın.');
		return false;
	}
	if (secenekler.beklenen && kelimeAnahtari(hedef.metin) !== kelimeAnahtari(secenekler.beklenen)) {
		toastStore.warning(`İmleç «${secenekler.beklenen}» kelimesinin üzerinde değil.`);
		return false;
	}
	const metin = buyukHarfiKoru(hedef.metin, yeni);
	if (!araligiDegistir(editor, hedef.from, hedef.to, metin)) return false;
	// Panel, bakılan kelimede kalsın: yeni kelime için kendiliğinden arama yapılmasın.
	izlemeyiEsitle(editor);
	const ipucu = secenekler.cekimli ? ' Ekleri kendiniz uyarlayın.' : '';
	toastStore.success(`«${hedef.metin}» → «${metin}» (geri almak için Ctrl+Z).${ipucu}`);
	return true;
}

/** Metni imlecin bulunduğu yere ekler (seçim varsa yerine yazar). */
export function metneEkle(editor: Editor, metin: string) {
	editor
		.chain()
		.focus()
		.command(({ tr, dispatch }) => {
			if (dispatch) tr.insertText(metin);
			return true;
		})
		.run();
	toastStore.success('Metne eklendi.');
}

/** Eşzamanlı kopyalama: tıklama içinde çalışır ve izin istemi çıkarmaz. */
function secerekKopyala(metin: string): boolean {
	const onceki = document.activeElement;
	const alan = document.createElement('textarea');
	alan.value = metin;
	alan.setAttribute('readonly', '');
	alan.setAttribute('aria-hidden', 'true');
	alan.style.cssText = 'position:fixed;top:0;left:0;opacity:0;pointer-events:none;';
	document.body.appendChild(alan);
	alan.select();
	let oldu = false;
	try {
		oldu = document.execCommand('copy');
	} catch {
		oldu = false;
	}
	alan.remove();
	if (onceki instanceof HTMLElement) onceki.focus({ preventScroll: true });
	return oldu;
}

export async function kopyala(metin: string) {
	if (secerekKopyala(metin)) {
		toastStore.show('Kopyalandı', 'success', 1500);
		return;
	}
	try {
		await navigator.clipboard.writeText(metin);
		toastStore.show('Kopyalandı', 'success', 1500);
	} catch {
		toastStore.warning('Panoya kopyalanamadı.');
	}
}
