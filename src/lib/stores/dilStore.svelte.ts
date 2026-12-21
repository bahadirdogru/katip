// Dil panelinin (sözlük + biçimbilim) paylaşılan durumu. Panel kapatılıp açıldığında
// son bakılan kelime ve geçmiş korunur; editör (sağ tık, kısayol) buradan arama ister.
import { isTauri } from '@tauri-apps/api/core';
import {
	dilCozumle,
	sozlukAra,
	sozlukDeyimAra,
	sozlukEtkisizKelimeler,
	sozlukKaynaklar,
	sozlukOzelAd,
	sozlukYanlisYazim,
	type Duzeltme,
	type Girdi,
	type KaynakKaydi,
	type KelimeAnalizi,
	type OzelAd,
	type Soz
} from '$lib/api';
import { kelimeAnahtari } from '$lib/editor/kelime';
import { readStored, writeStored } from './storage';
import { errorText } from './toastStore.svelte';

export type DilSekmesi = 'kelime' | 'deyimler' | 'metin' | 'editor' | 'kaynaklar';

/** Dil panelini açan kısayol (sekme ipucunda gösterilir). */
export const DIL_KISAYOLU = 'F7';

export interface KelimeSonucu {
	/** Kullanıcının baktığı metin (editördeki ya da yazdığı biçimiyle) */
	sorgu: string;
	/** Gösterilen madde: birebir eşleşme, yoksa kökün maddesi */
	madde: Girdi | null;
	/** Madde kök üzerinden bulunduysa (çekimli biçim) kökün kendisi */
	kok: string | null;
	/** Aynı biçimin başka olası kökleri ("gelir" → gelmek, gelir) */
	digerKokler: string[];
	analiz: KelimeAnalizi | null;
	duzeltme: Duzeltme | null;
	ozelAdlar: OzelAd[];
	/** Çok sözcüklü sorguda metni tutan deyim/atasözleri */
	sozler: Soz[];
	cokSozcuklu: boolean;
}

const IZLE_ANAHTARI = 'katip-dil-imleciIzle';
const GECMIS_SINIRI = 50;
const EN_COK_KOK = 3;
const SOZ_SINIRI = 30;
/** Köklerle yapılan (daha gevşek) deyim aramasında gösterilecek en çok sonuç */
const KOK_SOZ_SINIRI = 10;

function bosSonuc(sorgu: string, cokSozcuklu: boolean): KelimeSonucu {
	return {
		sorgu,
		madde: null,
		kok: null,
		digerKokler: [],
		analiz: null,
		duzeltme: null,
		ozelAdlar: [],
		sozler: [],
		cokSozcuklu
	};
}

/** Hata fırlatan çağrıyı null'a indirger (ikincil bilgiler ana sonucu düşürmesin). */
async function yoksa<T>(is: Promise<T>): Promise<T | null> {
	try {
		return await is;
	} catch {
		return null;
	}
}

class DilStore {
	/** Masaüstü uygulamasında mıyız? Tarayıcıda (npm run dev) komutlar çalışmaz. */
	readonly masaustu = isTauri();

	sekme = $state<DilSekmesi>('kelime');
	imleciIzle = $state(readStored(IZLE_ANAHTARI) !== '0');

	/** Arama kutusundaki metin */
	girilen = $state('');
	sonuc = $state.raw<KelimeSonucu | null>(null);
	yukleniyor = $state(false);
	/** Sözlük kullanılamıyorsa (ör. veritabanı yok) gösterilecek ileti */
	hata = $state<string | null>(null);

	private gecmis = $state<string[]>([]);
	private konum = $state(-1);
	private istekNo = 0;
	/** Arama kutusuna odaklanma isteği (kısayolla boş açılışta); "Kelime" sekmesi tüketir */
	odakIstegi = $state(false);
	/** İmleç izleme: en son işlenen hedefin anahtarı (aynı yerde yeniden arama yapılmaz) */
	sonIzlenen = '';

	kaynaklar = $state.raw<KaynakKaydi[] | null>(null);
	private kaynakIstegi: Promise<void> | null = null;
	private etkisizIstegi: Promise<Set<string>> | null = null;

	get geriVar(): boolean {
		return this.konum > 0;
	}

	get ileriVar(): boolean {
		return this.konum >= 0 && this.konum < this.gecmis.length - 1;
	}

	imleciIzleAyarla(deger: boolean) {
		this.imleciIzle = deger;
		this.sonIzlenen = '';
		writeStored(IZLE_ANAHTARI, deger ? '1' : '0');
	}

	/**
	 * Kelimeye (ya da 2–4 sözcüklü söze) bakar. `gecmiseEkle: false` imleç izleme içindir:
	 * geçmişi kirletmez. Eski yanıtlar yok sayılır; yenisi gelene dek önceki içerik kalır.
	 */
	async ara(metin: string, secenekler: { gecmiseEkle?: boolean; cokSozcuklu?: boolean } = {}) {
		const sorgu = metin.trim().replace(/\s+/g, ' ');
		if (!sorgu || !this.masaustu) return;
		const cokSozcuklu = secenekler.cokSozcuklu ?? sorgu.includes(' ');
		this.girilen = sorgu;

		if (secenekler.gecmiseEkle !== false) this.gecmiseEkle(sorgu);

		const no = ++this.istekNo;
		this.yukleniyor = true;
		try {
			const sonuc = cokSozcuklu ? await this.sozeBak(sorgu) : await this.kelimeyeBak(sorgu);
			if (no !== this.istekNo) return;
			this.sonuc = sonuc;
			this.hata = null;
		} catch (e) {
			if (no !== this.istekNo) return;
			this.hata = errorText(e);
		} finally {
			if (no === this.istekNo) this.yukleniyor = false;
		}
	}

	private gecmiseEkle(sorgu: string) {
		if (this.gecmis[this.konum] !== undefined && kelimeAnahtari(this.gecmis[this.konum]) === kelimeAnahtari(sorgu)) {
			return;
		}
		const yeni = [...this.gecmis.slice(0, this.konum + 1), sorgu].slice(-GECMIS_SINIRI);
		this.gecmis = yeni;
		this.konum = yeni.length - 1;
	}

	geri() {
		if (!this.geriVar) return;
		this.konum--;
		void this.ara(this.gecmis[this.konum], { gecmiseEkle: false });
	}

	ileri() {
		if (!this.ileriVar) return;
		this.konum++;
		void this.ara(this.gecmis[this.konum], { gecmiseEkle: false });
	}

	private async kelimeyeBak(sorgu: string): Promise<KelimeSonucu> {
		// Sözlük ve biçimbilim birlikte; sözlük hatası (ör. veritabanı yok) yukarı taşınır.
		const [girdi, analiz, duzeltme, ozelAdlar] = await Promise.all([
			sozlukAra(sorgu),
			yoksa(dilCozumle(sorgu)),
			yoksa(sozlukYanlisYazim(sorgu)),
			yoksa(sozlukOzelAd(sorgu))
		]);
		const sonuc: KelimeSonucu = {
			...bosSonuc(sorgu, false),
			madde: girdi,
			analiz,
			duzeltme,
			ozelAdlar: ozelAdlar ?? []
		};
		// Sözlükte yalnızca sıklık/yazım listesinden gelen, tanımsız çekimli biçimler de
		// satır olarak bulunur ("gözlerini"); bunlar da köke yönlendirilir.
		const zayif = !girdi || girdi.eslesme === 'cekim' || girdi.turler.length === 0;
		if (!zayif) return sonuc;

		// Bulunamadı, tanımsız ya da çekimli biçimden eşleşti: çözümleyicinin köklerine de bak.
		const sorguAnahtari = kelimeAnahtari(sorgu);
		const kokler: string[] = [];
		for (const cozum of analiz?.cozumler ?? []) {
			const anahtar = kelimeAnahtari(cozum.kok);
			if (anahtar === sorguAnahtari || kokler.some((k) => kelimeAnahtari(k) === anahtar)) continue;
			kokler.push(cozum.kok);
			if (kokler.length >= EN_COK_KOK) break;
		}
		const girdiler = await Promise.all(kokler.map((k) => yoksa(sozlukAra(k))));
		const bulunan = girdiler.filter(
			(g): g is Girdi => g !== null && g.eslesme !== 'cekim' && g.turler.length > 0
		);

		if (bulunan.length > 0) {
			sonuc.madde = bulunan[0];
			sonuc.kok = bulunan[0].kelime;
			sonuc.digerKokler = bulunan.slice(1).map((g) => g.kelime);
			// Sözlüğün kendi çekim eşleşmesi başka bir köke gidiyorsa onu da öner.
			if (girdi?.eslesme === 'cekim' && !bulunan.some((g) => g.kelime === girdi.kelime)) {
				sonuc.digerKokler.push(girdi.kelime);
			}
		} else if (girdi?.eslesme === 'cekim') {
			sonuc.kok = girdi.kelime;
		}
		return sonuc;
	}

	private async sozeBak(sorgu: string): Promise<KelimeSonucu> {
		const [girdi, sozler] = await Promise.all([
			sozlukAra(sorgu),
			yoksa(sozlukDeyimAra(sorgu, undefined, SOZ_SINIRI))
		]);
		const sonuc: KelimeSonucu = { ...bosSonuc(sorgu, true), madde: girdi, sozler: sozler ?? [] };
		if (girdi || sonuc.sozler.length > 0) return sonuc;

		// Metindeki söz çekimlidir ("gözden düştü"): sözcükleri köklerine indirip yeniden ara
		// ("göz düş" → "gözden düşmek"). Arama ön eke göre yapıldığından gövde yeterlidir.
		const analizler = await Promise.all(sorgu.split(' ').map((s) => yoksa(dilCozumle(s))));
		const govdeler = analizler.map((a, i) => {
			const cozum = a?.cozumler[0];
			if (!cozum) return sorgu.split(' ')[i];
			return cozum.tur === 'Fiil' ? cozum.kok.replace(/m[ae]k$/, '') : cozum.kok;
		});
		const kokSorgusu = govdeler.join(' ');
		if (kelimeAnahtari(kokSorgusu) !== kelimeAnahtari(sorgu)) {
			sonuc.sozler = (await yoksa(sozlukDeyimAra(kokSorgusu, undefined, KOK_SOZ_SINIRI))) ?? [];
		}
		return sonuc;
	}

	/** Kaynak adlarını (kod → ad) bir kez yükler; ipuçlarında kullanılır. */
	kaynaklariYukle(): Promise<void> {
		if (!this.masaustu) return Promise.resolve();
		this.kaynakIstegi ??= sozlukKaynaklar()
			.then((k) => {
				this.kaynaklar = k;
			})
			.catch(() => {
				this.kaynakIstegi = null;
			});
		return this.kaynakIstegi;
	}

	kaynakAdi(kod: string): string {
		return this.kaynaklar?.find((k) => k.kod === kod)?.ad ?? kod;
	}

	/** Etkisiz (stop) sözcükler; bir kez yüklenir. */
	etkisizKelimeler(): Promise<Set<string>> {
		this.etkisizIstegi ??= sozlukEtkisizKelimeler()
			.then((liste) => new Set(liste))
			.catch((e: unknown) => {
				this.etkisizIstegi = null;
				throw e;
			});
		return this.etkisizIstegi;
	}
}

export const dilStore = new DilStore();
