// Modele bağlı özellikler. Varsayılan çalıştırmada (boş veri dizini) atlanır; modellerin
// kurulu olduğu bir dizinle denemek için: KATIP_E2E_VERI=<dizin> npm run test:arayuz
import { expect, mdHtml, metinOku, test } from './duzenek';

type Durum = { kurulu: boolean };

test.describe('Modele bağlı özellikler', () => {
	test.skip(!process.env.KATIP_E2E_VERI, 'KATIP_E2E_VERI verilmedi; modeller kurulu değil.');

	test('dil bilgisi modeli -de/-da ve yazım hatalarını bulur', async ({ uyg }) => {
		const durum = await uyg.komut<Durum>('dilbilgisi_durumu');
		test.skip(!durum.kurulu, 'Dil bilgisi modeli kurulu değil.');
		const bulgular = await uyg.komut<{ asil: string; oneri: string }[][]>('dilbilgisi_denetle', {
			metinler: ['Bende seninle geleceğim.', 'Herkez toplantıya geldi.', 'Hava bugün çok güzel.'],
			ayriDe: true
		});
		expect(bulgular[0].length + bulgular[1].length).toBeGreaterThan(0);
		expect(bulgular[2]).toEqual([]);
	});

	test('kişi/yer modeli kuruluysa Editör sekmesi kişi özelliklerindeki çelişkiyi gösterir', async ({
		uyg
	}) => {
		const durum = await uyg.komut<Durum>('kucuk_model_durumu', { tur: 'varlik' }).catch(() => null);
		test.skip(!durum?.kurulu, 'Kişi/yer modeli kurulu değil.');
		await uyg.icerik(mdHtml(metinOku('tutarlilik.md')));
		await uyg.sekme('Dil', 'Editör');
		const panel = uyg.sayfa.getByRole('tabpanel', { name: 'Editör' });
		await expect(panel).toContainText('çelişiyor', { timeout: 120_000 });
		await expect(panel).toContainText('Ayşe');
	});
});
