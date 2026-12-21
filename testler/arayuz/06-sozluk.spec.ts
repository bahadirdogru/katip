import { expect, test } from './duzenek';

test.describe('Sözlük ve yazım', () => {
	test('F7 imleçteki kelimeyi Dil panelinde açar; sözlük anlamı gelir', async ({ uyg }) => {
		await uyg.icerik('<p>Masadaki kitap eskiydi.</p>');
		await uyg.sec('kitap');
		await uyg.sayfa.keyboard.press('F7');
		const panel = uyg.sayfa.getByRole('tabpanel', { name: 'Kelime' });
		await expect(panel).toContainText('kitap', { timeout: 30_000 });
		// Çevrimdışı sözlükten gelen tanım (veri/sozluk.db uygulamayla birlikte gelir).
		await expect(panel).toContainText(/basılı|yapıt|eser/i);
	});

	test('yanlış yazılan kelimeye sağ tıklayınca doğru öneri çıkar ve uygulanır', async ({ uyg }) => {
		await uyg.icerik('<p>Bugün hava çok güzeel.</p>');
		const hata = uyg.sayfa.locator('.ProseMirror .spell-error');
		await expect(hata).toHaveText(['güzeel'], { timeout: 30_000 });
		await hata.click({ button: 'right' });
		const menu = uyg.sayfa.getByRole('menu', { name: /Yazım önerileri: güzeel/ });
		await expect(menu).toBeVisible();
		await menu
			.getByRole('menuitem', { name: /^güzel/ })
			.first()
			.click();
		expect(await uyg.metin()).toBe('Bugün hava çok güzel.');
		await expect(hata).toHaveCount(0);
	});

	test('çekimli kelimenin kökü ve ekleri çözümlenir', async ({ uyg }) => {
		const c = await uyg.komut<{ biçimler?: unknown; bicimler: string[]; kok: string | null }>(
			'dil_kok_bicimleri',
			{ metin: 'Kitaplarımızdan biri kayıptı.', kelime: 'kitap' }
		);
		expect(c.kok).toBe('kitap');
		expect(c.bicimler).toContain('kitaplarımızdan');
	});
});
