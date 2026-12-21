import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { DEPO, expect, test } from './duzenek';

test.describe('Açılış', () => {
	test('ilk açılışta örnek metin ve indirme sorusu gelir', async ({ uyg }) => {
		// Boş veri diziniyle ilk açılış: örnek hikâye yüklenir, akıllı özellikler sorulur.
		await expect(uyg.editor).toContainText('Pembe İncili Kaftan');
		const soru = uyg.sayfa.getByRole('dialog', { name: 'Akıllı özellikleri indir' });
		await expect(soru).toBeVisible();
		await soru.getByRole('button', { name: 'Şimdi değil' }).click();
		await expect(soru).toBeHidden();
	});

	test('sürüm numarası paketle aynıdır', async ({ uyg }) => {
		const paket = JSON.parse(readFileSync(join(DEPO, 'package.json'), 'utf8'));
		await expect(uyg.sayfa.getByText(`Katip v${paket.version}`)).toBeVisible();
		const tauri = JSON.parse(readFileSync(join(DEPO, 'src-tauri', 'tauri.conf.json'), 'utf8'));
		expect(tauri.version).toBe(paket.version);
	});

	test('arka uç yanıt verir ve veri dizini testin dizinidir', async ({ uyg }) => {
		const sonuc = await uyg.komut<{ kok: string | null; bicimler: string[] }>('dil_kok_bicimleri', {
			metin: 'Evler eskiydi. Evimizin kapısı açıktı.',
			kelime: 'ev'
		});
		expect(sonuc.kok).toBe('ev');
		expect(sonuc.bicimler).toEqual(expect.arrayContaining(['evler', 'evimizin']));
		// Kullanıcının kendi ayarları ve modelleri kullanılmaz: boş dizinde model yoktur.
		expect(await uyg.komut<string[]>('get_installed_models')).toEqual([]);
	});

	test('klavyeyle yazılan metin editöre girer ve sayılır', async ({ uyg }) => {
		await uyg.icerik('<p></p>');
		await uyg.editor.click();
		await uyg.sayfa.keyboard.type('Bugün hava çok güzel.');
		expect(await uyg.metin()).toBe('Bugün hava çok güzel.');
		await expect(uyg.sayfa.getByText('4 kelime')).toBeVisible();
	});
});
