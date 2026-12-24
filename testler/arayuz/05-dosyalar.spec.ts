import { existsSync, readFileSync, statSync } from 'node:fs';
import { anlik, beklenenOku, expect, metinOku, test, YAZ } from './duzenek';

const BICIMLI = () => metinOku('bicimli.html').trim();

test.describe('Dosyalar', () => {
	test('dışa aktarma: arayüzün ürettiği bloklar sözleşmeyle aynıdır; Word, InDesign ve metin yazılır', async ({
		uyg
	}) => {
		await uyg.icerik(BICIMLI());
		for (const uzanti of ['docx', 'icml', 'txt']) {
			const yol = uyg.ciktiYolu(`bicimli.${uzanti}`);
			await uyg.cagrilariSil();
			await uyg.dosyaYollari(yol);
			await uyg.dosyaMenusu(/Dışa aktar/);
			await expect(uyg.sayfa.getByText(`“bicimli.${uzanti}” dışa aktarıldı.`)).toBeVisible();
			expect(statSync(yol).size).toBeGreaterThan(50);

			const [cagri] = await uyg.cagrilar('belge_disa_aktar');
			expect(cagri?.args?.yol).toBe(yol);
			if (uzanti === 'docx') {
				// Arka uç testi (ornek_metinler.rs) dosyaları bu bloklardan üretir.
				anlik('bicimli.bloklar.json', JSON.stringify(cagri.args!.bloklar, null, 2) + '\n');
				expect(readFileSync(yol).subarray(0, 2).toString()).toBe('PK');
			}
		}
		if (!YAZ) {
			// InDesign dosyası hecelemeden etkilenmez: arka ucun anlık görüntüsüyle birebir aynı olmalı.
			expect(readFileSync(uyg.ciktiYolu('bicimli.icml'), 'utf8').replace(/\r\n/g, '\n')).toBe(
				beklenenOku('bicimli.icml')
			);
		}
		const duz = readFileSync(uyg.ciktiYolu('bicimli.txt'), 'utf8');
		expect(duz).toContain('status quo');
		expect(duz).toContain('[1] Bkz. “Divan”, s. 5 & 6');
	});

	test('dosya penceresinde vazgeçilirse hiçbir şey yazılmaz', async ({ uyg }) => {
		await uyg.icerik(BICIMLI());
		await uyg.cagrilariSil();
		await uyg.dosyaYollari(null);
		await uyg.dosyaMenusu(/Dışa aktar/);
		await uyg.sayfa.waitForTimeout(500);
		expect(await uyg.cagrilar('belge_disa_aktar')).toHaveLength(0);
	});

	test('.kitap: farklı kaydet, değiştir, Ctrl+S, yeniden aç; içerik aynen döner', async ({
		uyg
	}) => {
		await uyg.icerik(BICIMLI());
		const ilkHtml = await uyg.html();
		const yol = uyg.ciktiYolu('deneme.kitap');
		await uyg.dosyaYollari(yol);
		await uyg.dosyaMenusu(/Farklı kaydet/);
		await expect(uyg.sayfa.getByText('deneme.kitap').first()).toBeVisible();
		expect(existsSync(yol)).toBe(true);
		const ilkBoyut = statSync(yol).size;

		// Değiştir ve Ctrl+S: dosya penceresi açılmadan aynı dosyaya yazılır.
		await uyg.editor.click();
		await uyg.sayfa.keyboard.press('Control+End');
		await uyg.sayfa.keyboard.type(' Eklenen cümle.');
		await uyg.cagrilariSil();
		await uyg.sayfa.keyboard.press('Control+s');
		await expect.poll(() => statSync(yol).size).not.toBe(ilkBoyut);
		expect(await uyg.cagrilar('pencere:kaydet')).toHaveLength(0);
		const kayitliHtml = await uyg.html();
		expect(kayitliHtml).toContain('Eklenen cümle.');
		expect(kayitliHtml).not.toBe(ilkHtml);

		// Başka içerik yükle, sonra dosyayı aç.
		await uyg.icerik('<p>Başka bir belge.</p>');
		await uyg.onay(true);
		await uyg.dosyaYollari(yol);
		await uyg.dosyaMenusu(/^Aç/);
		await expect(uyg.editor).toContainText('Eklenen cümle.');
		expect(await uyg.html()).toBe(kayitliHtml);
		await expect(uyg.sayfa.locator('.ProseMirror sup.dipnot')).toHaveCount(1);
		await expect(uyg.sayfa.locator('.ProseMirror span.yabanci')).toHaveCount(2);
	});

	test('Word’e aktarılan belge içe aktarılınca metin geri gelir', async ({ uyg }) => {
		await uyg.icerik(BICIMLI());
		const yol = uyg.ciktiYolu('geri.docx');
		await uyg.dosyaYollari(yol);
		await uyg.dosyaMenusu(/Dışa aktar/);
		await expect(uyg.sayfa.getByText('“geri.docx” dışa aktarıldı.')).toBeVisible();

		await uyg.icerik('<p>Boş.</p>');
		await uyg.onay(true);
		await uyg.dosyaYollari(yol);
		await uyg.dosyaMenusu(/İçe aktar/);
		await expect(uyg.editor).toContainText('Söz uçar, yazı kalır.');
		const metin = (await uyg.metin()).replace(/\u00AD/g, '');
		for (const parca of [
			'Biçim Denemesi',
			'Kitaplarımızdan biri kalın',
			'status quo',
			'Alt Başlık',
			'İkinci madde'
		]) {
			expect(metin).toContain(parca);
		}
	});

	for (const uzanti of ['docx', 'icml'] as const) {
		test(`${uzanti}: dışa aktarılan belge içe alınınca biçim de geri gelir`, async ({ uyg }) => {
			await uyg.icerik(BICIMLI());
			const yol = uyg.ciktiYolu(`bicim.${uzanti}`);
			await uyg.dosyaYollari(yol);
			await uyg.dosyaMenusu(/Dışa aktar/);
			await expect(uyg.sayfa.getByText(`“bicim.${uzanti}” dışa aktarıldı.`)).toBeVisible();

			await uyg.icerik('<p>Boş.</p>');
			await uyg.onay(true);
			await uyg.dosyaYollari(yol);
			await uyg.dosyaMenusu(/İçe aktar/);
			await expect(uyg.editor).toContainText('Söz uçar, yazı kalır.');
			const govde = uyg.sayfa.locator('.ProseMirror');
			await expect(govde.locator('sup.dipnot')).toHaveCount(1);
			await expect(govde.locator('span.yabanci')).toHaveCount(2);
			await expect(govde.locator('blockquote')).toHaveCount(1);
			await expect(govde.locator('h1')).toHaveCount(1);
			await expect(govde.locator('sub')).toHaveCount(1);
			await expect(govde.locator('sup:not(.dipnot)')).toHaveCount(1);
			await expect(govde.locator('[style*="text-align: right"]')).toHaveCount(1);
			await expect(govde.locator('[style*="text-align: justify"]')).toHaveCount(1);
		});
	}

	test('düz metin: dışa aktarılan belge içe alınınca metin geri gelir', async ({ uyg }) => {
		await uyg.icerik(BICIMLI());
		const yol = uyg.ciktiYolu('duz.txt');
		await uyg.dosyaYollari(yol);
		await uyg.dosyaMenusu(/Dışa aktar/);
		await expect(uyg.sayfa.getByText('“duz.txt” dışa aktarıldı.')).toBeVisible();

		await uyg.icerik('<p>Boş.</p>');
		await uyg.onay(true);
		await uyg.dosyaYollari(yol);
		await uyg.dosyaMenusu(/İçe aktar/);
		await expect(uyg.editor).toContainText('Söz uçar, yazı kalır.');
		const metin = await uyg.metin();
		expect(metin).not.toContain('\u00AD');
		for (const parca of ['Biçim Denemesi', 'status quo', 'Alt Başlık', 'İkinci madde']) {
			expect(metin).toContain(parca);
		}
	});

	test('Örnek metin menüden yeniden açılır', async ({ uyg }) => {
		await uyg.icerik('<p>Geçici.</p>');
		await uyg.onay(true);
		await uyg.dosyaMenusu('Örnek metin');
		await expect(uyg.editor).toContainText('Pembe İncili Kaftan');
	});
});
