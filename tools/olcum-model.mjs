#!/usr/bin/env node
// Model ölçümü: indirilen (LLM olmayan) modelleri etiketli örneklerden geçirir ve sonucu
// testler/olcum/model-karnesi.json dosyasına yazar (ayrıntı: testler/olcum/README.md).
//
//   npm run olcum:model -- C:\modellerin\kopyasi
//
// Dizin, Katip'in veri dizininin bir kopyasıdır (dilbilgisi/, noktalama/, varlik/, duygu/,
// baglam/, anlam/, llama-server/). Kendi veri dizininizi vermeyin: anlam modeli klasörüne
// önbellek yazar. Modeller depoda olmadığı için bu ölçüm GitHub'da çalışmaz; sürüm kapısı
// kaydın bugünkü kodla, modelle ve kümeyle yapılmış olduğuna bakar.
import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync, rmSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const DEPO = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const dizin = process.argv[2] ?? process.env.KATIP_OLCUM_VERI;
if (!dizin) {
	console.error('Kullanım: npm run olcum:model -- <modellerin bulunduğu veri dizininin kopyası>');
	process.exit(2);
}
const veri = resolve(dizin);
const gerekli = ['dilbilgisi', 'noktalama', 'varlik', 'duygu', 'baglam', 'anlam', 'llama-server'];
const eksik = gerekli.filter((k) => !existsSync(join(veri, k)));
if (eksik.length > 0) {
	console.error(`${veri} içinde şu klasörler yok: ${eksik.join(', ')}`);
	process.exit(2);
}

// Eski ölçüm dosyaları silinir: yarım kalan bir çalıştırma eski sayıyı karneye taşımasın.
const cikti = join(DEPO, 'src-tauri', 'target', 'e2e', 'olcum');
if (existsSync(cikti)) {
	for (const ad of readdirSync(cikti)) {
		if (ad.startsWith('model-') && ad.endsWith('.json')) rmSync(join(cikti, ad));
	}
}

// Anlam modelinin vektör önbelleği de silinir: önceki modelin vektörleri yeni ölçüme karışmasın.
rmSync(join(veri, 'anlam', 'vektorler.bin'), { force: true });

const calistir = (komut, argumanlar, cwd) =>
	spawnSync(komut, argumanlar, {
		cwd,
		env: { ...process.env, KATIP_OLCUM_VERI: veri },
		stdio: 'inherit',
		shell: process.platform === 'win32'
	}).status === 0;

// Modeller sırayla yüklenir (her biri ~450 MB bellek ister); çıktı görünsün diye yakalanmaz.
const tamam = calistir(
	'cargo',
	['test', '--release', '--test', 'model_olcumu', '--', '--test-threads=1', '--nocapture'],
	join(DEPO, 'src-tauri')
);
if (!tamam) {
	console.error('\nModel ölçümü tamamlanamadı; karne yazılmadı.');
	process.exit(1);
}
if (!calistir('node', ['tools/olcum.mjs', '--model-kaydet'], DEPO)) process.exit(1);
console.log(
	'\nTutmayan örnekler: src-tauri/target/e2e/olcum/ayrinti/\nSayıları hedeflerle karşılaştırmak için: npm run olcum'
);
