// Uygulama güncellemesi: açılışta (kapatılmadıysa) ve istek üzerine GitHub sürümlerinden
// denetlenir. Paket imzası Rust tarafında açık anahtarla doğrulanır; kurulum onaysız başlamaz.
import { isTauri } from '@tauri-apps/api/core';
import { getVersion } from '@tauri-apps/api/app';
import { confirm, testKancasi } from '$lib/api/kopru';
import { relaunch } from '@tauri-apps/plugin-process';
import { check, type Update } from '@tauri-apps/plugin-updater';
import { toast } from 'svelte-sonner';
import { fileStore } from './fileStore.svelte';
import { readStored, writeStored } from './storage';
import { errorText } from './toastStore.svelte';

const OTOMATIK_ANAHTARI = 'katip-guncelleme-acilista';
/** Açılıştan sonra bu kadar beklenir: ilk açılış işleri (sözlük, model durumu) önce bitsin. */
const ACILIS_GECIKMESI_MS = 5000;

/** Eklentinin İngilizce hatalarını kullanıcıya gösterilecek cümleye çevirir. */
function hataMetni(e: unknown): string {
	const m = errorText(e);
	if (/signature/i.test(m)) return 'İndirilen paketin imzası doğrulanamadı; kurulmadı.';
	if (/404|not found|Could not fetch a valid release JSON/i.test(m))
		return 'Sürüm bilgisi bulunamadı (son sürüm güncelleyiciyi desteklemiyor olabilir).';
	if (/error sending request|dns|connect|timed out|network/i.test(m))
		return 'Sunucuya bağlanılamadı; internet bağlantınızı denetleyin.';
	return m;
}

export type GuncellemeDurumu = 'bos' | 'denetleniyor' | 'guncel' | 'var' | 'indiriliyor' | 'hata';

class GuncellemeStore {
	readonly masaustu = isTauri();
	/** Açılışta denetlensin mi (varsayılan: evet) */
	acilista = $state(readStored(OTOMATIK_ANAHTARI) !== '0');
	durum = $state<GuncellemeDurumu>('bos');
	surum = $state('');
	/** Yeni sürümün numarası */
	yeni = $state('');
	/** 0–100 */
	ilerleme = $state(0);
	hata = $state('');
	#guncelleme: Update | null = null;

	setAcilista(v: boolean) {
		this.acilista = v;
		writeStored(OTOMATIK_ANAHTARI, v ? '1' : '0');
	}

	/** Açılışta bir kez, kısa bir gecikmeyle sessizce denetler. */
	acilistaDenetle() {
		if (!this.masaustu) return;
		void getVersion().then((v) => (this.surum = v));
		if (!this.acilista) return;
		setTimeout(() => void this.denetle(true), ACILIS_GECIKMESI_MS);
	}

	/** `sessiz`: güncel olduğunda ya da bağlantı yokken bildirim gösterilmez. */
	async denetle(sessiz = false): Promise<void> {
		if (!this.masaustu || this.durum === 'denetleniyor' || this.durum === 'indiriliyor') return;
		this.durum = 'denetleniyor';
		this.hata = '';
		try {
			const g = await check();
			if (!g) {
				this.durum = 'guncel';
				if (!sessiz) toast.success('Katip güncel.');
				return;
			}
			this.#guncelleme = g;
			this.yeni = g.version;
			this.durum = 'var';
			toast.info(`Katip ${g.version} yayımlandı.`, {
				description: `Kullandığınız sürüm ${g.currentVersion}. Güncelleme indirilip kurulur, Katip yeniden açılır.`,
				duration: Number.POSITIVE_INFINITY,
				action: { label: 'Güncelle', onClick: () => void this.kur() },
				cancel: { label: 'Sonra', onClick: () => {} }
			});
		} catch (e) {
			this.durum = 'hata';
			this.hata = hataMetni(e);
			if (!sessiz) toast.error('Güncelleme denetlenemedi: ' + this.hata);
		}
	}

	async kur(): Promise<void> {
		const g = this.#guncelleme;
		if (!g || this.durum === 'indiriliyor') return;
		if (fileStore.dirty) {
			const devam = await confirm(
				'Kaydedilmemiş değişiklikler var. Güncelleme sırasında Katip kapanır ve bu değişiklikler kaybolur. Yine de güncellensin mi?',
				{ title: 'Katip', kind: 'warning', okLabel: 'Güncelle', cancelLabel: 'Vazgeç' }
			);
			if (!devam) return;
		}
		this.durum = 'indiriliyor';
		this.ilerleme = 0;
		const bildirim = toast.loading(`Katip ${g.version} indiriliyor…`, { duration: Number.POSITIVE_INFINITY });
		let toplam = 0;
		let inen = 0;
		try {
			await g.downloadAndInstall((olay) => {
				if (olay.event === 'Started') toplam = olay.data.contentLength ?? 0;
				else if (olay.event === 'Progress') {
					inen += olay.data.chunkLength;
					if (toplam > 0) {
						const yuzde = Math.min(100, Math.round((inen / toplam) * 100));
						if (yuzde !== this.ilerleme) {
							this.ilerleme = yuzde;
							toast.loading(`Katip ${g.version} indiriliyor… %${yuzde}`, { id: bildirim });
						}
					}
				} else if (olay.event === 'Finished') {
					toast.loading('Kuruluyor…', { id: bildirim });
				}
			});
			// Windows'ta kurucu uygulamayı kendisi kapatır; diğer sistemlerde yeniden başlatılır.
			await relaunch();
		} catch (e) {
			this.durum = 'hata';
			this.hata = hataMetni(e);
			toast.error('Güncelleme kurulamadı: ' + this.hata, { id: bildirim, duration: 8000 });
		}
	}
}

export const guncellemeStore = new GuncellemeStore();
