import { expect, test } from './duzenek';

test.describe('Dipnot ve yabancı söz', () => {
	test('Ctrl+Alt+F dipnot ekler, metni listede yazılır, numaralar sıralıdır', async ({ uyg }) => {
		await uyg.icerik('<p>Birinci cümle. İkinci cümle.</p>');
		await uyg.sec('cümle');
		await uyg.sayfa.keyboard.press('ArrowRight');
		await uyg.sayfa.keyboard.press('Control+Alt+f');
		const ilk = uyg.sayfa.getByLabel('1. dipnotun metni');
		await expect(ilk).toBeFocused();
		await ilk.fill('İlk dipnot');
		await expect(uyg.sayfa.locator('.ProseMirror sup.dipnot')).toHaveCount(1);

		// Araç çubuğundan ikinci dipnot, ilkinden önceye: numaralar yeniden sıralanır.
		await uyg.sec('Birinci');
		await uyg.sayfa.keyboard.press('ArrowRight');
		await uyg.sayfa.keyboard.press('Control+Alt+f');
		await expect(uyg.sayfa.getByLabel('1. dipnotun metni')).toBeFocused();
		await uyg.sayfa.getByLabel('1. dipnotun metni').fill('Öndeki dipnot');
		await expect(uyg.sayfa.getByLabel('2. dipnotun metni')).toHaveValue('İlk dipnot');

		const html = await uyg.html();
		expect(html).toContain('role="doc-footnote"');
		expect(html.indexOf('Öndeki dipnot')).toBeLessThan(html.indexOf('İlk dipnot'));
		// Dipnot metni gövde metnine karışmaz, kelime sayısını değiştirmez.
		expect(await uyg.metin()).toBe('Birinci cümle. İkinci cümle.');
		await expect(uyg.sayfa.getByText('4 kelime')).toBeVisible();

		await uyg.sayfa.getByLabel('1. dipnotu sil').click({ force: true });
		await expect(uyg.sayfa.locator('.ProseMirror sup.dipnot')).toHaveCount(1);
		await expect(uyg.sayfa.getByLabel('1. dipnotun metni')).toHaveValue('İlk dipnot');
	});

	test('yabancı söz diliyle işaretlenir, kaydedilen HTML’de dil kodu durur', async ({ uyg }) => {
		await uyg.icerik('<p>Yazar status quo sözünü severdi.</p>');
		await uyg.sec('status quo');
		await uyg.sayfa.getByRole('button', { name: 'Yabancı dildeki söz' }).click();
		await uyg.sayfa.getByRole('menuitemcheckbox', { name: /Latince/ }).click();
		await expect(uyg.sayfa.locator('.ProseMirror span.yabanci')).toHaveText('status quo');
		expect(await uyg.html()).toContain('<span lang="la" class="yabanci">status quo</span>');
		await expect(uyg.sayfa.getByRole('menu')).toHaveCount(0);

		await uyg.sec('status quo');
		await uyg.sayfa.getByRole('button', { name: 'Yabancı dildeki söz' }).click();
		await uyg.sayfa.getByRole('menuitem', { name: 'İşareti kaldır' }).click();
		await expect(uyg.sayfa.locator('.ProseMirror span.yabanci')).toHaveCount(0);
	});

	test('yazım denetimi yabancı söze bakmaz, yanlış Türkçe kelimeyi işaretler', async ({ uyg }) => {
		await uyg.icerik(
			'<p>Bugün hava çok güzeel. Yazar <span lang="en" class="yabanci">deadline</span> dedi.</p>'
		);
		const hata = uyg.sayfa.locator('.ProseMirror .spell-error');
		await expect(hata).toHaveText(['güzeel'], { timeout: 30_000 });
	});

	test('Word’den yapıştırılan dil etiketi bütün metni yabancı yapmaz', async ({ uyg }) => {
		await uyg.icerik('<p>Önce.</p>');
		await uyg.sayfa.evaluate(() => {
			const ed = (document.querySelector('.ProseMirror') as unknown as { editor: any }).editor;
			ed.commands.insertContent('<p><span lang="EN-US">Türkçe bir cümle yapıştırıldı.</span></p>');
		});
		expect(await uyg.metin()).toContain('Türkçe bir cümle yapıştırıldı.');
		await expect(uyg.sayfa.locator('.ProseMirror span.yabanci')).toHaveCount(0);
	});
});
