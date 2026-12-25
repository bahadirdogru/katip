// Gerçek pencerede ölçüm: yazım denetimi uygulamanın bütün süzgeçleriyle (sözlük, kesmeden
// sonraki ek, özel ad sorgusu) örnek cümlelerden geçirilir. Bu dosya eşik koymaz; sayıları
// yazar, karşılaştırmayı `tools/olcum.mjs` yapar (testler/olcum/hedefler.json).
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { DEPO, expect, olcumYaz, test } from './duzenek';

type Kume = {
	dogru: { kelime: string; tur: string }[];
	cumleler: { metin: string; isaretlenmeli: string[] }[];
};

const kume: Kume = JSON.parse(
	readFileSync(join(DEPO, 'testler', 'olcum', 'veri', 'yazim.json'), 'utf8')
);
const kacir = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

test.describe('Ölçüm', () => {
	test('yazım denetimi örnek cümlelerde ve özel adlarda ölçülür', async ({ uyg }) => {
		test.setTimeout(180_000);
		const ozelAdlar = kume.dogru.filter((o) => o.tur === 'ozel-ad').map((o) => o.kelime);
		const kisaltmalar = kume.dogru.filter((o) => o.tur === 'kisaltma').map((o) => o.kelime);
		// Her cümle bir paragraf; özel adlar ve kısaltmalar sonda, her biri kendi paragrafında.
		const paragraflar = [
			...kume.cumleler.map((c) => c.metin),
			...ozelAdlar.map((a) => `${a} geldi.`),
			...kisaltmalar.map((k) => `Burada ${k} yazıyor.`)
		];
		await uyg.icerik(paragraflar.map((p) => `<p>${kacir(p)}</p>`).join(''));

		const isaretliler = () =>
			uyg.sayfa.$$eval('.ProseMirror > p', (ps) =>
				ps.map((p) => [...p.querySelectorAll('.spell-error')].map((e) => e.textContent ?? ''))
			);
		// Sözlük yüklenir, ardından yazım kararları arka uçtan gelir: işaretler üç saniye değişmeyene dek beklenir.
		await expect(uyg.sayfa.locator('.ProseMirror .spell-error').first()).toBeVisible({
			timeout: 60_000
		});
		let onceki = '';
		let ayni = 0;
		let sonuc: string[][] = [];
		for (let i = 0; i < 60 && ayni < 3; i++) {
			await uyg.sayfa.waitForTimeout(1000);
			sonuc = await isaretliler();
			const simdi = JSON.stringify(sonuc);
			ayni = simdi === onceki ? ayni + 1 : 0;
			onceki = simdi;
		}
		expect(ayni, 'yazım işaretleri durulmadı').toBe(3);
		expect(sonuc.length).toBe(paragraflar.length);

		const ayrinti: string[] = [];
		let beklenen = 0;
		let bulunan = 0;
		let fazladan = 0;
		let temizCumle = 0;
		kume.cumleler.forEach((c, i) => {
			const cikan = [...sonuc[i]];
			beklenen += c.isaretlenmeli.length;
			const kacak: string[] = [];
			for (const k of c.isaretlenmeli) {
				const yer = cikan.indexOf(k);
				if (yer >= 0) {
					bulunan++;
					cikan.splice(yer, 1);
				} else {
					kacak.push(k);
				}
			}
			fazladan += cikan.length;
			if (cikan.length === 0) temizCumle++;
			if (kacak.length > 0) ayrinti.push(`KAÇAK ${kacak.join(', ')}\n    ${c.metin}`);
			if (cikan.length > 0) ayrinti.push(`YANLIŞ ALARM ${cikan.join(', ')}\n    ${c.metin}`);
		});
		let ozelAdKabul = 0;
		ozelAdlar.forEach((ad, i) => {
			const cikan = sonuc[kume.cumleler.length + i];
			if (cikan.length === 0) ozelAdKabul++;
			else ayrinti.push(`ÖZEL AD İŞARETLENDİ ${ad}`);
		});
		let kisaltmaKabul = 0;
		kisaltmalar.forEach((k, i) => {
			const cikan = sonuc[kume.cumleler.length + ozelAdlar.length + i];
			if (cikan.length === 0) kisaltmaKabul++;
			else ayrinti.push(`KISALTMA İŞARETLENDİ ${k}`);
		});
		olcumYaz(
			'arayuz-yazim',
			{
				'yazim.cumle.ornek': kume.cumleler.length,
				'yazim.cumle.alarmsiz': temizCumle,
				'yazim.cumle.isaretlenmeli': beklenen,
				'yazim.cumle.isaretlenen': bulunan,
				'yazim.cumle.fazladan': fazladan,
				'yazim.ozel_ad': ozelAdlar.length,
				'yazim.ozel_ad_kabul': ozelAdKabul,
				'yazim.kisaltma': kisaltmalar.length,
				'yazim.kisaltma_kabul': kisaltmaKabul
			},
			ayrinti.join('\n') + '\n'
		);
	});
});
