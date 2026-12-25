#!/usr/bin/env node
// Sürüm denetimi: yayımlamadan önce Katip'in kendini baştan sona sınadığı tek komut.
//
//   npm run surum-denetimi                  hepsi (derleme ve arayüz testleri dâhil)
//   npm run surum-denetimi -- --hizli       derleme ve arayüz testleri olmadan
//   npm run surum-denetimi -- --derleme-yok var olan derlemeyle arayüz testleri
//   npm run surum-denetimi -- --yaz         anlık görüntüleri (testler/beklenen) yeniden yazar
//   npm run surum-denetimi -- --dondur      hepsi; geçerse bu sürümün karnesini saklar (testler/olcum/surumler)
//
// `--yaz` karneyi yeniden yazmaz: ölçülerdeki değişiklik ayrıca okunup `npm run olcum -- --yaz`
// ile onaylanır (testler/olcum/README.md).
//
// Adımlar sırayla çalışır; biri başarısız olsa da ötekiler denenir ve sonunda özet basılır.
import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const DEPO = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const secenek = new Set(process.argv.slice(2));
const bilinen = ['--hizli', '--derleme-yok', '--yaz', '--dondur'];
for (const s of secenek) {
	if (!bilinen.includes(s)) {
		console.error(`Bilinmeyen seçenek: ${s}\nGeçerli seçenekler: ${bilinen.join(', ')}`);
		process.exit(2);
	}
}
const hizli = secenek.has('--hizli');
const derlemeYok = secenek.has('--derleme-yok');
const ortam = { ...process.env };
if (secenek.has('--yaz')) ortam.KATIP_BEKLENEN_YAZ = '1';

const oku = (yol) => readFileSync(join(DEPO, yol), 'utf8');

/** Sürüm numarasının geçtiği her yerde aynı olduğunu denetler. */
function surumNumaralari() {
	const surum = JSON.parse(oku('package.json')).version;
	const sorunlar = [];
	const esit = (ad, deger) => {
		if (deger !== surum) sorunlar.push(`${ad}: ${deger ?? '(bulunamadı)'} (beklenen ${surum})`);
	};
	const kilit = JSON.parse(oku('package-lock.json'));
	esit('package-lock.json', kilit.version);
	esit('package-lock.json (kök paket)', kilit.packages?.['']?.version);
	esit('src-tauri/tauri.conf.json', JSON.parse(oku('src-tauri/tauri.conf.json')).version);
	esit('src-tauri/Cargo.toml', oku('src-tauri/Cargo.toml').match(/^version = "([^"]+)"/m)?.[1]);
	esit(
		'src-tauri/Cargo.lock',
		oku('src-tauri/Cargo.lock').match(/name = "katip"\r?\nversion = "([^"]+)"/)?.[1]
	);
	esit(
		'src/lib/components/AppFooter.svelte',
		oku('src/lib/components/AppFooter.svelte').match(/Katip v(\d+\.\d+\.\d+)/)?.[1]
	);
	if (!existsSync(join(DEPO, 'docs', `SURUM_${surum}.md`))) {
		sorunlar.push(`docs/SURUM_${surum}.md yok (sürüm notları)`);
	}
	// Site, paketler yayımlandıktan sonra güncellenir; bu yüzden yalnızca hatırlatılır.
	const site = oku('docs/_config.yml').match(/^version: "([^"]+)"/m)?.[1];
	if (site !== surum) {
		console.log(
			`Not: sitedeki sürüm ${site}; paketler yayımlanınca docs/_config.yml güncellenecek.`
		);
	}
	if (!oku('docs/surumler.md').includes(surum)) {
		console.log(`Not: docs/surumler.md içinde ${surum} henüz yok.`);
	}
	if (sorunlar.length > 0) {
		console.error(`Sürüm numarası ${surum} her yerde aynı değil:\n  ` + sorunlar.join('\n  '));
		return false;
	}
	console.log(`Sürüm ${surum}: paket, uygulama ve sürüm notları tutarlı.`);
	return true;
}

function calistir(komut, argumanlar, dizin = DEPO) {
	console.log(`\n$ ${komut} ${argumanlar.join(' ')}`);
	// Windows'ta npm ve npx .cmd dosyalarıdır; kabuk üzerinden çağrılır.
	const s = spawnSync(komut, argumanlar, {
		cwd: dizin,
		env: ortam,
		stdio: 'inherit',
		shell: process.platform === 'win32'
	});
	return s.status === 0;
}

const TAURI = join(DEPO, 'src-tauri');

// Testlerin yazdığı ölçüm dosyaları her denetimde baştan üretilir: eski bir çalıştırmanın
// sayısı karneye karışmasın. Model ölçümü (model-*.json) ayrı çalıştırılır, ona dokunulmaz.
const OLCUM_CIKTISI = join(TAURI, 'target', 'e2e', 'olcum');
if (existsSync(OLCUM_CIKTISI)) {
	for (const ad of readdirSync(OLCUM_CIKTISI)) {
		if (ad.endsWith('.json') && !ad.startsWith('model-')) rmSync(join(OLCUM_CIKTISI, ad));
	}
}
const tamOlcum = !hizli && process.platform === 'win32';
if (secenek.has('--dondur') && !tamOlcum) {
	console.error('--dondur tam denetim ister (Windows; --hizli olmadan).');
	process.exit(2);
}
const adimlar = [
	{ ad: 'Sürüm numaraları', is: surumNumaralari },
	{ ad: 'Arayüz tür denetimi (svelte-check)', is: () => calistir('npm', ['run', 'check']) },
	{ ad: 'Rust biçimi (cargo fmt)', is: () => calistir('cargo', ['fmt', '--check'], TAURI) },
	{
		ad: 'Rust uyarıları (clippy)',
		is: () =>
			calistir('cargo', ['clippy', '--release', '--all-targets', '--', '-D', 'warnings'], TAURI)
	},
	{
		ad: 'Arka uç testleri (birim + örnek metinler)',
		is: () => calistir('cargo', ['test', '--release'], TAURI)
	},
	{
		ad: 'Kitaplık testleri (crates)',
		is: () =>
			calistir('cargo', ['test', '--release'], join(DEPO, 'crates', 'katip-sozluk')) &&
			calistir('cargo', ['test', '--release'], join(DEPO, 'crates', 'katip-dilbilgisi'))
	},
	{
		ad: 'Uygulama derlemesi',
		atla: hizli ? '--hizli' : derlemeYok ? '--derleme-yok' : null,
		is: () => calistir('npm', ['run', 'test:derle'])
	},
	{
		ad: 'Arayüz testleri (gerçek uygulama)',
		atla: hizli ? '--hizli' : process.platform !== 'win32' ? 'yalnızca Windows’ta çalışır' : null,
		gerekli: 'Uygulama derlemesi',
		is: () => calistir('npm', ['run', 'test:arayuz'])
	}
];

// `--yaz`: dışa aktarma görüntüleri arayüzün yazdığı bloklardan (bicimli.bloklar.json) üretilir.
// Bloklar arayüz testinde yeniden yazıldığı için arka uç görüntüleri ondan sonra bir kez daha yazılır.
if (secenek.has('--yaz') && !hizli && process.platform === 'win32') {
	adimlar.push({
		ad: 'Anlık görüntüleri tamamla (arka uç)',
		gerekli: 'Arayüz testleri (gerçek uygulama)',
		is: () => calistir('cargo', ['test', '--release', '--test', 'ornek_metinler'], TAURI)
	});
}

// Karne en sonda çıkar: testlerin yazdığı sayılar hedeflerle karşılaştırılır (testler/olcum).
adimlar.push({
	ad: 'Ölçüm ve hedefler (karne)',
	is: () =>
		calistir('node', [
			'tools/olcum.mjs',
			...(tamOlcum ? ['--tam'] : []),
			...(secenek.has('--dondur') ? ['--dondur'] : [])
		])
});

const sonuclar = [];
for (const adim of adimlar) {
	const onceki = sonuclar.find((s) => s.ad === adim.gerekli);
	if (adim.atla) {
		sonuclar.push({ ad: adim.ad, durum: 'atlandı', not: adim.atla });
		continue;
	}
	if (onceki?.durum === 'BAŞARISIZ') {
		sonuclar.push({ ad: adim.ad, durum: 'atlandı', not: `${adim.gerekli} başarısız` });
		continue;
	}
	console.log(`\n━━ ${adim.ad} ━━`);
	const bas = Date.now();
	let tamam = false;
	try {
		tamam = adim.is();
	} catch (e) {
		console.error(e);
	}
	sonuclar.push({
		ad: adim.ad,
		durum: tamam ? 'geçti' : 'BAŞARISIZ',
		not: `${Math.round((Date.now() - bas) / 1000)} sn`
	});
}

console.log('\n━━ Özet ━━');
const genislik = Math.max(...sonuclar.map((s) => s.ad.length));
for (const s of sonuclar) {
	console.log(`  ${s.ad.padEnd(genislik)}  ${s.durum.padEnd(9)}  ${s.not}`);
}
const basarisiz = sonuclar.filter((s) => s.durum === 'BAŞARISIZ');
const atlanan = sonuclar.filter((s) => s.durum === 'atlandı');
if (basarisiz.length > 0) {
	console.log(`\n${basarisiz.length} adım başarısız. Sürüm çıkarmayın.`);
	process.exit(1);
}
console.log(
	atlanan.length > 0
		? `\nÇalışan adımlar geçti; ${atlanan.length} adım atlandı (tam denetim için seçeneksiz çalıştırın).`
		: '\nHepsi geçti.'
);
