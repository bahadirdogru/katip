import { expect, test, type Uygulama } from './duzenek';

const EV =
	'<h1>Ev</h1><p>Evler eskiydi. Evimizin kapısı açıktı, eve girdik. Bu evde kimse yoktu' +
	'<span data-dipnot role="doc-footnote" class="dipnot">Bkz. s. 5</span>. Evlerden biri yanmıştı.</p>' +
	'<p>Evet, dedi Ali. Ada ıssızdı; ISSIZ bir koydu. 12.05 ve 3.14 yazıyordu.</p>';

function cubuk(uyg: Uygulama) {
	const kok = uyg.sayfa.getByRole('search', { name: 'Bul ve değiştir' });
	return {
		kok,
		bul: kok.getByLabel('Aranacak metin'),
		yerine: kok.getByLabel('Yerine konacak metin'),
		tur: kok.getByLabel('Arama türü'),
		sayac: kok.getByRole('status'),
		degistir: kok.getByRole('button', { name: 'Değiştir', exact: true }),
		tumunu: kok.getByRole('button', { name: 'Tümünü', exact: true })
	};
}

test.describe('Bul ve değiştir', () => {
	test.beforeEach(async ({ uyg }) => {
		await uyg.icerik(EV);
		// Çubuk seçeneklerini oturum boyunca hatırlar; her test aynı yerden başlasın.
		await uyg.sayfa.keyboard.press('Control+h');
		const c = cubuk(uyg);
		await c.tur.selectOption('duz');
		for (const ad of ['Aa', 'tam kelime', 'seçimde']) await c.kok.getByLabel(ad).uncheck();
		await c.bul.fill('');
		await c.yerine.fill('');
		await c.bul.press('Escape');
		await expect(c.kok).toBeHidden();
		await expect(uyg.editor).toBeFocused();
	});

	test('Ctrl+F çubuğu açar, eşleşmeler sayılır ve vurgulanır, Esc kapatır', async ({ uyg }) => {
		await uyg.sayfa.keyboard.press('Control+f');
		const c = cubuk(uyg);
		await expect(c.bul).toBeFocused();
		const vurgu = uyg.sayfa.locator('.ProseMirror .arama-eslesme, .ProseMirror .arama-gecerli');
		await c.bul.fill('kimse');
		await expect(c.sayac).toHaveText('1 / 1');
		await expect(vurgu).toHaveText(['kimse']);
		// Sorgu değişince arama, bulunulan yere en yakın eşleşmeden sürer.
		await c.bul.fill('ev');
		await expect(c.sayac).toHaveText(/^\d \/ 7$/);
		await expect(vurgu).toHaveCount(7);
		await c.bul.fill('bulunmayansöz');
		await expect(c.sayac).toHaveText('yok');
		await c.bul.press('Escape');
		await expect(c.kok).toBeHidden();
		await expect(
			uyg.sayfa.locator('.ProseMirror .arama-eslesme, .ProseMirror .arama-gecerli')
		).toHaveCount(0);
	});

	test('Türkçe büyük-küçük harf: ıssız, ISSIZ ile de eşleşir', async ({ uyg }) => {
		await uyg.sayfa.keyboard.press('Control+f');
		const c = cubuk(uyg);
		await c.bul.fill('ıssız');
		await expect(c.sayac).toHaveText('1 / 2');
		await c.kok.getByLabel('Aa').check();
		await expect(c.sayac).toHaveText('1 / 1');
	});

	test('tam kelime: "ev" yalnızca kendisiyle eşleşir', async ({ uyg }) => {
		await uyg.sayfa.keyboard.press('Control+f');
		const c = cubuk(uyg);
		await c.bul.fill('ev');
		await expect(c.sayac).toHaveText('1 / 7');
		await c.kok.getByLabel('tam kelime').check();
		await expect(c.sayac).toHaveText('1 / 1');
	});

	test('çekimleriyle: ev → konut ekleri korur, dipnot kalır, tek adımda geri alınır', async ({
		uyg
	}) => {
		await uyg.sayfa.keyboard.press('Control+h');
		const c = cubuk(uyg);
		await c.tur.selectOption('kok');
		await c.bul.fill('ev');
		await expect(c.sayac).toHaveText('1 / 6');
		await expect(c.kok).toContainText('evimizin');
		await c.yerine.fill('konut');
		// Çekimler hazırlanana kadar değiştirme kapalıdır.
		await expect(c.tumunu).toBeEnabled();
		await c.tumunu.click();
		expect(await uyg.metin()).toBe(
			'Konut\nKonutlar eskiydi. Konutumuzun kapısı açıktı, konuta girdik. Bu konutta kimse yoktu. Konutlardan biri yanmıştı.\nEvet, dedi Ali. Ada ıssızdı; ISSIZ bir koydu. 12.05 ve 3.14 yazıyordu.'
		);
		expect(await uyg.html()).toContain('Bkz. s. 5');
		await uyg.sayfa.evaluate(() =>
			(document.querySelector('.ProseMirror') as unknown as { editor: any }).editor.commands.undo()
		);
		expect(await uyg.metin()).toContain('Evimizin kapısı açıktı, eve girdik.');
	});

	test('çekimli arama belge değişmedikçe yeniden çalışmaz', async ({ uyg }) => {
		await uyg.sayfa.keyboard.press('Control+f');
		const c = cubuk(uyg);
		await c.tur.selectOption('kok');
		await c.bul.fill('ev');
		await expect(c.sayac).toHaveText('1 / 6');
		await uyg.cagrilariSil();
		await uyg.sayfa.waitForTimeout(2000);
		expect(await uyg.cagrilar('dil_kok_bicimleri')).toHaveLength(0);
	});

	test('Değiştir sıradaki eşleşmeye geçer (ev → evcik aynı yeri yinelemez)', async ({ uyg }) => {
		await uyg.sayfa.keyboard.press('Control+h');
		const c = cubuk(uyg);
		await c.bul.fill('ev');
		await c.yerine.fill('evcik');
		await expect(c.sayac).toHaveText('1 / 7');
		await c.degistir.click();
		await c.degistir.click();
		await c.degistir.click();
		expect((await uyg.metin()).startsWith('evcik\nevcikler eskiydi. evcikimizin kapısı')).toBe(
			true
		);
	});

	test('düzenli ifade: gruplarla değiştirir, geçersiz ifade eşleşme vermez', async ({ uyg }) => {
		await uyg.sayfa.keyboard.press('Control+h');
		const c = cubuk(uyg);
		await c.tur.selectOption('regex');
		await c.bul.fill('(\\d+)\\.(\\d+)');
		await expect(c.sayac).toHaveText('1 / 2');
		await c.yerine.fill('$2,$1');
		await c.tumunu.click();
		expect(await uyg.metin()).toContain('05,12 ve 14,3 yazıyordu.');
		await c.bul.fill('(');
		await expect(c.sayac).toHaveText('—');
	});

	test('düzenli ifade dipnotun üstünden eşleşmez (dipnot silinmez)', async ({ uyg }) => {
		await uyg.sayfa.keyboard.press('Control+h');
		const c = cubuk(uyg);
		await c.tur.selectOption('regex');
		await c.bul.fill('yoktu.\\.');
		await expect(c.sayac).toHaveText('yok');
		expect(await uyg.html()).toContain('data-dipnot');
	});

	test('seçimde: yalnızca seçili bölümde arar ve değiştirir', async ({ uyg }) => {
		await uyg.sec('Evimizin kapısı açıktı, eve girdik.');
		await uyg.sayfa.keyboard.press('Control+h');
		const c = cubuk(uyg);
		await c.bul.fill('ev');
		await c.kok.getByLabel('seçimde').check();
		await expect(c.sayac).toHaveText('1 / 2');
		await c.yerine.fill('köy');
		await c.tumunu.click();
		expect(await uyg.metin()).toContain(
			'Evler eskiydi. köyimizin kapısı açıktı, köye girdik. Bu evde'
		);
	});
});
