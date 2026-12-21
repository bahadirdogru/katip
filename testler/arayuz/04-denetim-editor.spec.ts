import { expect, mdHtml, metinOku, test, type Uygulama } from './duzenek';

/** Editör sekmesindeki düğme (aynı düğmenin gizli bir kopyası Düzeltmeler sekmesinde durur). */
function noktalamayiDenetle(uyg: Uygulama) {
	return uyg.sayfa.getByRole('button', { name: 'Noktalamayı denetle' }).locator('visible=true');
}

test.describe('Noktalama denetimi', () => {
	test('kurallar modelsiz çalışır; öneriler onaylanınca dipnot ve biçim korunur', async ({
		uyg
	}) => {
		await uyg.icerik(
			'<p>Ali <strong>eve</strong> geldi<span data-dipnot role="doc-footnote" class="dipnot">Bkz. s. 5</span>. Sonra yattı ; uyudu.</p>' +
				'<p>Veli de geldi<br>ve gitti.. Sonra döndü.</p>'
		);
		await uyg.sekme('Dil', 'Editör');
		await noktalamayiDenetle(uyg).click();
		await expect(uyg.sayfa.getByText('2 noktalama, 0 dil bilgisi önerisi')).toBeVisible();
		await uyg.sekme('Düzeltmeler');
		await uyg.sayfa.getByRole('button', { name: 'Tümünü Onayla' }).click();
		expect(await uyg.metin()).toBe(
			'Ali eve geldi. Sonra yattı; uyudu.\nVeli de geldi\nve gitti… Sonra döndü.'
		);
		const html = await uyg.html();
		expect(html).toContain('<strong>eve</strong>');
		expect(html).toContain('Bkz. s. 5');
		expect(html).toContain('<br>');
	});

	test('reddedilen öneri aynı oturumda yeniden çıkmaz', async ({ uyg }) => {
		await uyg.icerik('<p>Eve geldi , oturdu.</p><p>Kitabını; masaya koydu.</p>');
		await uyg.sekme('Dil', 'Editör');
		await noktalamayiDenetle(uyg).click();
		await expect(uyg.sayfa.getByText('2 noktalama, 0 dil bilgisi önerisi')).toBeVisible();
		await uyg.sekme('Düzeltmeler');
		await uyg.sayfa.getByRole('button', { name: 'Tümünü Reddet' }).click();
		await uyg.sekme('Dil', 'Editör');
		await noktalamayiDenetle(uyg).click();
		await expect(uyg.sayfa.getByText('Noktalama denetimi bitti; öneri yok.')).toBeVisible();
		expect(await uyg.metin()).toBe('Eve geldi , oturdu.\nKitabını; masaya koydu.');
	});

	test('örnek dosyadaki yanlışlar arayüzden de yakalanır', async ({ uyg }) => {
		// Arka uç testinin kullandığı dosyanın işaretsiz ilk satırları paragraf olarak yüklenir.
		const satirlar = metinOku('noktalama-yanlis.txt')
			.split('\n')
			.filter((s) => s && !/^(#|\? |v )/.test(s))
			.slice(0, 12);
		await uyg.icerik(mdHtml(satirlar.join('\n')));
		const bulgular = await uyg.komut<unknown[][]>('noktalama_kurallari', {
			metinler: satirlar,
			virgul: false
		});
		expect(bulgular.every((b) => b.length > 0)).toBe(true);
		const beklenen = bulgular.reduce((t, b) => t + b.length, 0);
		await uyg.sekme('Dil', 'Editör');
		await noktalamayiDenetle(uyg).click();
		// Arayüz, kuralların bulduğu her yeri öneriye çevirir. Sayı arka uçla aynıdır; yalnızca
		// önceki testte reddedilen iki öneri oturum boyunca yeniden sorulmadığı için eksik olabilir.
		const ozet = uyg.sayfa.getByText(/\d+ noktalama, 0 dil bilgisi önerisi/);
		await expect(ozet).toBeVisible();
		const gorunen = Number((await ozet.innerText()).match(/\d+/)![0]);
		expect(gorunen).toBeGreaterThanOrEqual(beklenen - 2);
		expect(gorunen).toBeLessThanOrEqual(beklenen);
		await uyg.sekme('Düzeltmeler');
		await uyg.sayfa.getByRole('button', { name: 'Tümünü Onayla' }).click();
		// Onaylanan metinde aynı kurallar artık daha az yer bulur.
		const sonra = await uyg.komut<unknown[][]>('noktalama_kurallari', {
			metinler: (await uyg.metin()).split('\n'),
			virgul: false
		});
		expect(sonra.reduce((t, b) => t + b.length, 0)).toBeLessThan(beklenen);
	});
});

test.describe('Editör sekmesi', () => {
	test('devrik cümle, kip geçişi ve yarım kalanlar listelenir; tıklanınca metinde seçilir', async ({
		uyg
	}) => {
		await uyg.icerik(mdHtml(metinOku('editoryal.md')));
		await uyg.sekme('Dil', 'Editör');
		const panel = uyg.sayfa.getByRole('tabpanel', { name: 'Editör' });
		await expect(panel.getByText('Devrik cümleler 11')).toBeVisible({ timeout: 30_000 });
		await expect(panel).toContainText('Tırnak kapanmamış');
		await expect(panel).toContainText('Bir cümlede hem geçmiş hem şimdiki zaman');
		// Kişi/yer modeli kurulu değilse (varsayılan çalıştırma) kişi özellikleri için açıklama gösterilir.
		const model = await uyg.komut<{ kurulu: boolean }>('kucuk_model_durumu', { tur: 'varlik' });
		if (!model.kurulu) await expect(panel).toContainText('kişi/yer modeli gerekir');

		await panel
			.getByRole('button', { name: /Geldi Ali eve\./ })
			.first()
			.click();
		expect(await uyg.secim()).toBe('Geldi Ali eve.');
		await panel
			.getByRole('button', { name: /Camdan bakıyor\./ })
			.first()
			.click();
		expect(await uyg.secim()).toBe('Camdan bakıyor.');
	});

	test('hedef okur değişince yabancı kelimeler ve uzun cümleler yeniden hesaplanır', async ({
		uyg
	}) => {
		await uyg.icerik(mdHtml(metinOku('seviye.md')));
		await uyg.sekme('Dil', 'Editör');
		const panel = uyg.sayfa.getByRole('tabpanel', { name: 'Editör' });
		await panel.getByRole('combobox').first().selectOption('cocuk');
		await expect(panel).toContainText('sulhperver', { timeout: 30_000 });
		await expect(panel).toContainText('esvap');
		await expect(panel.getByText(/Uzun cümleler\s*1/)).toBeVisible();
	});

	test('arayüzün aldığı rapor arka uç testinin anlık görüntüsüyle aynıdır', async ({ uyg }) => {
		// Aynı metin, aynı komut: arayüzden çağrılınca da testler/beklenen ile tutmalı.
		const md = metinOku('tutarlilik.md');
		const bolumler: { baslik: string; metin: string }[] = [];
		for (const s of md
			.split('\n')
			.map((x) => x.trim())
			.filter(Boolean)) {
			if (s.startsWith('# ')) bolumler.push({ baslik: s.slice(2), metin: '' });
			else {
				const b = bolumler[bolumler.length - 1];
				b.metin += (b.metin ? '\n' : '') + s;
			}
		}
		const beklenti = JSON.parse(metinOku('tutarlilik.beklenti.json'));
		const rapor = await uyg.komut<{
			ozellikler: { kisi: string; ozellik: string; celiski: boolean }[];
		}>('dil_editor_degerlendir', { bolumler, kisiler: beklenti.kisiler, okur: beklenti.okur });
		for (const o of beklenti.ozellikler) {
			const bulunan = rapor.ozellikler.find((x) => x.kisi === o.kisi && x.ozellik === o.ozellik);
			expect(bulunan?.celiski, `${o.kisi} / ${o.ozellik}`).toBe(o.celiski);
		}
	});
});
