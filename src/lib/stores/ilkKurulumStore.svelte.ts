// İlk açılışta LLM'siz modellerin (ve Bilge için llama-server'ın) toplu indirilmesi.
// Seçim bir kez sorulur; indirme sırası localStorage'da tutulur, böylece uygulama
// kapatılıp açılırsa kalan modellerden devam edilir. İndirmeler sırayla, arka
// planda yürür; bu sırada editör kullanılabilir.
import { isTauri } from '@tauri-apps/api/core';
import {
	anlamDurumu,
	anlamIndir,
	baglamDurumu,
	baglamIndir,
	checkLlamaServer,
	dilbilgisiDurumu,
	dilbilgisiIndir,
	downloadLlamaServer,
	kucukModelDurumu,
	kucukModelIndir
} from '$lib/api';
import { DownloadTracker, type DownloadKind } from '$lib/components/settings/downloadTracker.svelte';
import { anlamStore } from './anlamStore.svelte';
import { baglamStore } from './baglamStore.svelte';
import { dilBilgisiStore } from './dilBilgisiStore.svelte';
import { duyguModeli, varlikModeli } from './kucukModelStore.svelte';
import { readStored, writeStored } from './storage';
import { errorText, toastStore } from './toastStore.svelte';

const SORULDU_ANAHTARI = 'katip-ilk-kurulum-soruldu';
const SIRA_ANAHTARI = 'katip-ilk-kurulum-sira';

export interface KurulumOgesi {
	tur: DownloadKind;
	ad: string;
	aciklama: string;
	/** Yaklaşık indirme boyutu (bayt) */
	boyut: number;
	kurulu: () => Promise<boolean>;
	indir: () => Promise<void>;
	/** İndirme bitince ilgili durumu yenile */
	yenile: () => Promise<void>;
}

/** Sıra önemlidir: Bilge'den önce llama-server iner. */
export const OGELER: KurulumOgesi[] = [
	{
		tur: 'dilbilgisi',
		ad: 'Dil bilgisi denetimi (GECTurk)',
		aciklama: '“de/da”, “ki”, “mi” ve birleşik kelimelerin yazımı',
		boyut: 440_256_301,
		kurulu: async () => (await dilbilgisiDurumu()).kurulu,
		indir: dilbilgisiIndir,
		yenile: () => dilBilgisiStore.yenile()
	},
	{
		tur: 'noktalama',
		ad: 'Noktalama önerisi',
		aciklama: 'Eksik virgül, nokta ve soru işareti',
		boyut: 440_191_469,
		kurulu: async () => (await kucukModelDurumu('noktalama')).kurulu,
		indir: () => kucukModelIndir('noktalama'),
		yenile: () => dilBilgisiStore.noktalamaYenile()
	},
	{
		tur: 'baglam',
		ad: 'Cümleye göre eş anlamlı (BERTurk)',
		aciklama: 'Eş anlamlıları cümleye en iyi oturandan başlayarak sıralar',
		boyut: 444_996_256,
		kurulu: async () => (await baglamDurumu()).kurulu,
		indir: baglamIndir,
		yenile: () => baglamStore.yenile()
	},
	{
		tur: 'varlik',
		ad: 'Kişi ve yer adları',
		aciklama: 'Ad dizini, benzer yazılan adlar, konuşmacılar',
		boyut: 440_156_076,
		kurulu: async () => (await kucukModelDurumu('varlik')).kurulu,
		indir: () => kucukModelIndir('varlik'),
		yenile: () => varlikModeli.yenile()
	},
	{
		tur: 'duygu',
		ad: 'Duygu akışı',
		aciklama: 'Kitap boyunca olumlu/olumsuz ton',
		boyut: 442_562_733,
		kurulu: async () => (await kucukModelDurumu('duygu')).kurulu,
		indir: () => kucukModelIndir('duygu'),
		yenile: () => duyguModeli.yenile()
	},
	{
		tur: 'llama',
		ad: 'llama-server',
		aciklama: 'Bilge’yi çalıştıran yardımcı program (sohbet modeli değildir)',
		boyut: 40_000_000,
		kurulu: async () => (await checkLlamaServer()).installed,
		indir: downloadLlamaServer,
		yenile: async () => {}
	},
	{
		tur: 'anlam',
		ad: 'Anlamsal arama (Bilge-embedding-1B)',
		aciklama: 'Anlama göre arama, benzeyen paragraflar ve sahneler',
		boyut: 831_922_496,
		kurulu: async () => (await anlamDurumu()).kurulu,
		indir: anlamIndir,
		yenile: () => anlamStore.yenile()
	}
];

const MESGUL = 'zaten devam ediyor';

class IlkKurulumStore {
	readonly masaustu = isTauri();
	/** Seçim penceresi açık mı */
	pencere = $state(false);
	/** İndirilmemiş öğeler (pencerede listelenir) */
	eksikler = $state<KurulumOgesi[]>([]);
	/** Kuyruktaki türler (sırayla) */
	sira = $state<DownloadKind[]>([]);
	/** Şu an inen öğe */
	simdiki = $state<KurulumOgesi | null>(null);
	yuzde = $state(0);
	toplam = $state(0);
	bitenler = $state(0);
	#calisiyor = false;
	#durdur = false;

	/** Uygulama açılışında bir kez çağrılır. */
	async acilis(): Promise<void> {
		if (!this.masaustu) return;
		const kayitli = readStored(SIRA_ANAHTARI);
		if (readStored(SORULDU_ANAHTARI) === '1') {
			const sira = kayitli ? (JSON.parse(kayitli) as DownloadKind[]) : [];
			if (sira.length > 0) void this.baslat(sira);
			return;
		}
		const eksikler: KurulumOgesi[] = [];
		for (const o of OGELER) {
			try {
				if (!(await o.kurulu())) eksikler.push(o);
			} catch {
				eksikler.push(o);
			}
		}
		if (eksikler.length === 0) {
			writeStored(SORULDU_ANAHTARI, '1');
			return;
		}
		this.eksikler = eksikler;
		this.pencere = true;
	}

	/** Pencere kapandı: seçilenler (boş olabilir) indirilir, bir daha sorulmaz. */
	sec(turler: DownloadKind[]) {
		writeStored(SORULDU_ANAHTARI, '1');
		this.pencere = false;
		if (turler.length > 0) void this.baslat(turler);
	}

	/** Kalan indirmeleri bırakır (sürmekte olan tamamlanır). */
	durdur() {
		this.#durdur = true;
		this.#kaydet([]);
	}

	#kaydet(sira: DownloadKind[]) {
		this.sira = sira;
		writeStored(SIRA_ANAHTARI, JSON.stringify(sira));
	}

	async baslat(turler: DownloadKind[]): Promise<void> {
		if (this.#calisiyor) return;
		this.#calisiyor = true;
		this.#durdur = false;
		const sirali = OGELER.filter((o) => turler.includes(o.tur));
		this.#kaydet(sirali.map((o) => o.tur));
		this.toplam = sirali.length;
		this.bitenler = 0;
		const hatalar: string[] = [];
		try {
			for (const o of sirali) {
				if (this.#durdur) break;
				this.simdiki = o;
				this.yuzde = 0;
				try {
					if (!(await o.kurulu())) await this.#indir(o);
					await o.yenile();
				} catch (e) {
					hatalar.push(`${o.ad}: ${errorText(e)}`);
				}
				this.bitenler++;
				if (!this.#durdur) this.#kaydet(this.sira.filter((t) => t !== o.tur));
			}
		} finally {
			this.simdiki = null;
			this.#calisiyor = false;
		}
		if (hatalar.length > 0) {
			toastStore.error(
				'Bazı modeller indirilemedi; Ayarlar › Model Merkezi’nden yeniden deneyin. ' +
					hatalar.join(' · ')
			);
		} else if (!this.#durdur) {
			toastStore.success('Modeller indirildi; akıllı özellikler kullanıma hazır.');
		}
	}

	/** Tek bir indirmeyi başlatır ve bitmesini (ya da hata vermesini) bekler. */
	#indir(o: KurulumOgesi): Promise<void> {
		return new Promise<void>((resolve, reject) => {
			let zamanlayici: ReturnType<typeof setInterval> | undefined;
			const bitir = (hata?: string) => {
				clearInterval(zamanlayici);
				izleyici.detach();
				if (hata === undefined) resolve();
				else reject(new Error(hata));
			};
			const izleyici = new DownloadTracker(o.tur, {
				onDone: () => bitir(),
				onError: (m) => bitir(m)
			});
			zamanlayici = setInterval(() => (this.yuzde = izleyici.percent), 500);
			void (async () => {
				await izleyici.attach();
				// Ayarlar'dan aynı model zaten iniyorsa onu bekle.
				if (izleyici.active) return;
				izleyici.begin('Başlatılıyor...');
				try {
					await o.indir();
					izleyici.started();
				} catch (e) {
					const m = errorText(e);
					if (m.includes(MESGUL)) izleyici.started();
					else izleyici.fail(m); // onError → bitir(m)
				}
			})();
		});
	}
}

export const ilkKurulumStore = new IlkKurulumStore();
