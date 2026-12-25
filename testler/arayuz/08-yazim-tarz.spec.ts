// Yazım denetiminin özel adlar ve kesmeli eklerle davranışı; tarz kuralı kartının onayı.
import { expect, test } from './duzenek';

test.describe('Yazım denetimi ve tarz kuralları', () => {
	test('bilinen özel adlar ve kesmeden sonraki ekler işaretlenmez; yanlış yazım işaretlenir', async ({
		uyg
	}) => {
		await uyg.icerik(
			"<p>Zeynep ile Mehmet, Bozcaada’nın ve Foça’nın kıyılarını gezdi. Herkez Cunda'nın adını sordu.</p>"
		);
		const hata = uyg.sayfa.locator('.ProseMirror .spell-error');
		await expect(hata).toHaveText(['Herkez'], { timeout: 30_000 });
		// Özel ad yanıtı sonradan gelir; işaretler yerleştikten sonra da aynı kalmalı.
		await uyg.sayfa.waitForTimeout(1500);
		await expect(hata).toHaveText(['Herkez']);
	});

	test('düzeltme işaretli kelimeler ve kısaltmalar işaretlenmez; derlemden gelen yanlışlar işaretlenir', async ({
		uyg
	}) => {
		await uyg.icerik(
			'<p>Rüzgârda uçan kâğıt hâlâ orada; TDK ve TBMM vb. kurumlar çevrimiçi. Buyuk komsu konuşdu, birgün farkettim.</p>'
		);
		const hata = uyg.sayfa.locator('.ProseMirror .spell-error');
		await expect(hata).toHaveText(['Buyuk', 'komsu', 'konuşdu', 'birgün', 'farkettim'], {
			timeout: 30_000
		});
	});

	test('yazım kararı ve önerisi arka uçtan gelir', async ({ uyg }) => {
		const karar = await uyg.komut<boolean[]>('dil_yazim_denetle', {
			kelimeler: ['Zeynep', 'Foça', 'hikâye', 'TDK', 'Herkez', 'Yalnış', 'buyuk', 'farkettim']
		});
		expect(karar).toEqual([true, true, true, true, false, false, false, false]);
		expect(await uyg.komut<string | null>('dil_yazim_onerisi', { kelime: 'farkettim' })).toBe(
			'fark ettim'
		);
		expect(await uyg.komut<string | null>('dil_yazim_onerisi', { kelime: 'cicek' })).toBe('çiçek');
		expect(await uyg.komut<string | null>('dil_yazim_onerisi', { kelime: 'kitap' })).toBeNull();
	});

	test('tarz kuralı onaylanınca yalnızca kuralın bulduğu söz değişir', async ({ uyg }) => {
		await uyg.icerik(
			'<p>Neve benzeri bir ad. Sepette elma, armut <strong>Ve Benzeri</strong> meyveler vardı.</p>'
		);
		// Önceki testlerden kalan kartlar toplu onaya karışmasın.
		await uyg.sekme('Düzeltmeler');
		const reddet = uyg.sayfa.getByRole('button', { name: 'Tümünü Reddet' });
		if (await reddet.isVisible()) await reddet.click();
		await uyg.sekme('Özet');
		await uyg.sayfa.getByRole('button', { name: 'Tarz Denetimi' }).click();
		await uyg.sekme('Düzeltmeler');
		const panel = uyg.sayfa.getByRole('tabpanel', { name: /Düzeltmeler/ });
		await expect(panel).toContainText('vb. kısaltması', { timeout: 30_000 });
		await expect(panel).toContainText('Tarz kuralı');
		await panel.getByRole('button', { name: 'Tümünü Onayla' }).click();
		expect(await uyg.metin()).toBe('Neve benzeri bir ad. Sepette elma, armut vb. meyveler vardı.');
	});
});
