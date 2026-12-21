// Arayüzden Rust'a ve işletim sistemi pencerelerine giden çağrıların tek geçiş noktası.
//
// Tauri kendi `invoke` işlevini değiştirilemez yapar. Arayüz testleri (testler/arayuz)
// gerçek uygulamayı sürerken dosya seçme ve onay pencerelerini yanıtlayabilsin, yapılan
// çağrıları görebilsin diye çağrılar buradan geçer. Test, `window.__katipTest` nesnesini
// kurar; nesne yoksa (her zamanki kullanım) çağrılar olduğu gibi Tauri'ye gider.
import { invoke as tauriInvoke, type InvokeArgs, type InvokeOptions } from '@tauri-apps/api/core';
import * as pencere from '@tauri-apps/plugin-dialog';

export interface TestKancasi {
	/** Her Rust çağrısından önce haber verilir. */
	cagri?: (cmd: string, args: unknown) => void;
	/** Dosya açma/kaydetme penceresi yerine dönecek yol (null: vazgeçildi). */
	dosya?: (tur: 'ac' | 'kaydet', secenekler: unknown) => string | null;
	/** Onay penceresi yerine dönecek yanıt. */
	onay?: (soru: string) => boolean;
	/** Bilgi penceresi yerine çağrılır. */
	bilgi?: (ileti: string) => void;
}

/** Arayüz testi sürüyorsa testin kurduğu nesne, yoksa `undefined`. */
export function testKancasi(): TestKancasi | undefined {
	return (globalThis as { __katipTest?: TestKancasi }).__katipTest;
}

export function invoke<T>(cmd: string, args?: InvokeArgs, options?: InvokeOptions): Promise<T> {
	testKancasi()?.cagri?.(cmd, args);
	return tauriInvoke<T>(cmd, args, options);
}

export const save: typeof pencere.save = async (secenekler) => {
	const k = testKancasi()?.dosya;
	return k ? k('kaydet', secenekler) : pencere.save(secenekler);
};

export const open = (async (secenekler?: pencere.OpenDialogOptions) => {
	const k = testKancasi()?.dosya;
	return k ? k('ac', secenekler) : pencere.open(secenekler);
}) as typeof pencere.open;

export const confirm: typeof pencere.confirm = async (soru, secenekler) => {
	const k = testKancasi()?.onay;
	return k ? k(soru) : pencere.confirm(soru, secenekler);
};

export const message: typeof pencere.message = async (ileti, secenekler) => {
	const k = testKancasi()?.bilgi;
	if (k) return k(ileti) as never;
	return pencere.message(ileti, secenekler);
};
