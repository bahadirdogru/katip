#!/usr/bin/env node
// Ölçüm ve hedefler: Katip'in kalite karnesi ve sürüm kapısı (ayrıntı: testler/olcum/README.md).
//
//   npm run olcum                  ölçümleri toplar, hedeflerle ve kayıtlı karneyle karşılaştırır
//   npm run olcum -- --tam         arayüz katmanı da ölçülmüş olmalı (derleme + arayüz testlerinden sonra)
//   npm run olcum -- --yaz         kayıtlı karneyi (testler/olcum/karne.json) yeniden yazar
//   npm run olcum -- --dondur      bu sürümün karnesini testler/olcum/surumler/<sürüm>.json olarak saklar
//   npm run olcum -- --model-kaydet  model ölçümünün çıktısını testler/olcum/model-karnesi.json'a yazar
//                                    (elle çağrılmaz; `npm run olcum:model` çağırır)
//
// Sayıların kaynağı:
//   - src-tauri/target/e2e/olcum/*.json   arka uç ve arayüz testlerinin bu çalıştırmada yazdıkları
//   - depo                                test sayıları, özellik haritası, model kataloğu, yazım kümesi
//   - testler/olcum/model-karnesi.json    indirilen modellerin son ölçümü (modeller CI'da yoktur)
//   - testler/model-olcumu/               sohbet modellerinin (GGUF) ölçümü
//
// Kapı kuralları (biri bozulursa çıkış kodu 1):
//   1. Her ölçü alt sınırını (hedefler.json: sinir) tutar.
//   2. Kesin ölçüler kayıtlı karneyle aynıdır; değiştiyse fark okunup --yaz ile onaylanır.
//   3. Hiçbir ölçü son yayımlanan sürümün gerisine düşmez (gerekçeli izin dışında).
//   4. Her Tauri komutu ve kullanım belgesindeki her özellik başlığı özellik haritasındadır.
//   5. Katalogdaki her model ölçülmüştür ve ölçüm bugünkü kodla, modelle ve kümeyle yapılmıştır.
//   6. Bu sürümün karnesi saklanmıştır (testler/olcum/surumler/<sürüm>.json).
import { createHash } from 'node:crypto';
import {
	appendFileSync,
	createReadStream,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	statSync,
	writeFileSync
} from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const DEPO = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const OLCUM = join(DEPO, 'testler', 'olcum');
const CIKTI = join(DEPO, 'src-tauri', 'target', 'e2e', 'olcum');

const secenek = new Set(process.argv.slice(2));
const bilinen = ['--tam', '--yaz', '--dondur', '--model-kaydet'];
for (const s of secenek) {
	if (!bilinen.includes(s)) {
		console.error(`Bilinmeyen seçenek: ${s}\nGeçerli seçenekler: ${bilinen.join(', ')}`);
		process.exit(2);
	}
}

const yol = (...p) => join(DEPO, ...p);
/** Dosyayı okur; satır sonları işletim sisteminden bağımsız olsun diye `\n` yapılır. */
const oku = (...p) => readFileSync(yol(...p), 'utf8').replace(/\r\n/g, '\n');
const okuJson = (...p) => JSON.parse(oku(...p));
const ozet = (metin) => createHash('sha256').update(metin).digest('hex');
const yuvarla = (x) => Math.round(x * 10000) / 10000;

/** Klasördeki (alt klasörleriyle) uygun dosyalar; derleme çıktıları (target) gezilmez. */
function dosyalar(dizin, uygun) {
	const sonuc = [];
	const gez = (d) => {
		if (!existsSync(d)) return;
		for (const g of readdirSync(d, { withFileTypes: true })) {
			if (g.isDirectory()) {
				if (g.name !== 'target' && g.name !== 'node_modules') gez(join(d, g.name));
			} else if (uygun(g.name)) {
				sonuc.push(join(d, g.name));
			}
		}
	};
	gez(yol(dizin));
	return sonuc.sort();
}

const SURUM = okuJson('package.json').version;
const hedefler = okuJson('testler', 'olcum', 'hedefler.json');

/** Kapıyı kapatan sorunlar; her biri okunur bir cümledir. */
const sorunlar = [];
/** Kapıyı kapatmayan uyarılar. */
const notlar = [];
/** Ham sayılar: anahtar → sayı. */
const ham = {};

// ---------------------------------------------------------------------------------------------
// Model ölçümü: indirilen modellerin kimliği (kod, model dosyası, ölçüm kümesi)
// ---------------------------------------------------------------------------------------------

/** Her modelin sürüme sabit dosya özeti kaynakta durur; model değişirse özet de değişir. */
const MODELLER = {
	dilbilgisi: {
		ad: 'Dil bilgisi denetimi (GECTurk)',
		sabit: 'crates/katip-dilbilgisi/src/lib.rs',
		kume: 'dilbilgisi.json'
	},
	noktalama: {
		ad: 'Noktalama önerisi',
		sabit: 'crates/katip-dilbilgisi/src/noktalama.rs',
		kume: '../../../ornekler/pembe-incili-kaftan.md'
	},
	varlik: {
		ad: 'Kişiler ve yerler',
		sabit: 'crates/katip-dilbilgisi/src/varlik.rs',
		kume: 'varlik-duygu.json'
	},
	duygu: {
		ad: 'Duygu akışı',
		sabit: 'crates/katip-dilbilgisi/src/duygu.rs',
		kume: 'varlik-duygu.json'
	},
	baglam: {
		ad: 'Cümleye göre sıralama (BERTurk)',
		sabit: 'crates/katip-dilbilgisi/src/baglam.rs',
		kume: 'baglam-anlam.json'
	},
	anlam: {
		ad: 'Anlamsal arama (Bilge)',
		sabit: 'src-tauri/src/anlam.rs',
		kume: 'baglam-anlam.json'
	}
};

/** Modelleri çalıştıran kod: bunlardan biri değişirse ölçüm yeniden yapılır. */
function modelKoduOzeti() {
	const liste = [
		...dosyalar('crates/katip-dilbilgisi/src', (ad) => ad.endsWith('.rs')),
		yol('src-tauri/src/dilbilgisi.rs'),
		yol('src-tauri/src/cozumleme.rs'),
		yol('src-tauri/src/anlam.rs'),
		yol('src-tauri/tests/model_olcumu.rs'),
		// Modelin girdisini ve hesabını belirleyenler: kelime dağarcığı ve kitaplık sürümleri.
		yol('crates/katip-dilbilgisi/veri/vocab.txt'),
		yol('crates/katip-dilbilgisi/Cargo.toml')
	];
	return ozet(liste.map((d) => readFileSync(d, 'utf8').replace(/\r\n/g, '\n')).join('\n'));
}

function modelKimligi(tur) {
	const m = MODELLER[tur];
	const e = oku(m.sabit).match(/\bad:\s*"([^"]+)",[\s\S]*?sha256:\s*"([0-9a-f]{64})"/);
	if (!e) throw new Error(`${m.sabit} içinde model dosyasının adı ve özeti (sha256) bulunamadı`);
	return { dosya: e[1], model: e[2], kume: ozet(oku('testler', 'olcum', 'veri', m.kume)) };
}

/** Büyük dosyanın özeti (model dosyaları yüzlerce MB'tır; belleğe alınmaz). */
function dosyaOzeti(dosya) {
	return new Promise((tamam, hata) => {
		const h = createHash('sha256');
		createReadStream(dosya)
			.on('data', (v) => h.update(v))
			.on('end', () => tamam(h.digest('hex')))
			.on('error', hata);
	});
}

async function modelKaydet() {
	// Ölçülen dosya, kodun indirdiği dosya olmalı: kopyada eski bir model durursa sayılar yeni
	// modelin adına yazılmasın.
	const veri = process.env.KATIP_OLCUM_VERI;
	if (!veri) {
		console.error('--model-kaydet elle çağrılmaz; "npm run olcum:model -- <dizin>" kullanın.');
		process.exit(2);
	}
	for (const tur of Object.keys(MODELLER)) {
		const k = modelKimligi(tur);
		const dosya = join(resolve(veri), tur, k.dosya);
		const bulunan = existsSync(dosya) ? await dosyaOzeti(dosya) : null;
		if (bulunan !== k.model) {
			console.error(
				`${MODELLER[tur].ad}: ${dosya} ${bulunan ? 'kodun beklediği model dosyası değil (özet tutmuyor)' : 'yok'}. Karne yazılmadı.`
			);
			process.exit(1);
		}
	}
	const eksik = [];
	const modeller = {};
	for (const tur of Object.keys(MODELLER)) {
		const dosya = join(CIKTI, `model-${tur}.json`);
		if (!existsSync(dosya)) {
			eksik.push(tur);
			continue;
		}
		const { model, kume } = modelKimligi(tur);
		modeller[tur] = { model, kume, sayilar: JSON.parse(readFileSync(dosya, 'utf8')) };
	}
	if (eksik.length > 0) {
		console.error(
			`Model ölçümü eksik: ${eksik.join(', ')}. Karne yazılmadı.\n` +
				'Modellerin hepsi verilen dizinde kurulu mu? (npm run olcum:model -- <dizin>)'
		);
		process.exit(1);
	}
	const karne = {
		aciklama:
			'İndirilen (LLM olmayan) modellerin son ölçümü. `npm run olcum:model -- <dizin>` yazar; elle düzenlenmez. Kod, model dosyası ya da ölçüm kümesi değişirse sürüm kapısı yeniden ölçüm ister.',
		surum: SURUM,
		tarih: new Date().toISOString().slice(0, 10),
		kod: modelKoduOzeti(),
		modeller
	};
	writeFileSync(join(OLCUM, 'model-karnesi.json'), JSON.stringify(karne, null, '\t') + '\n');
	console.log('Yazıldı: testler/olcum/model-karnesi.json');
}

function modelKatmani() {
	if (!existsSync(join(OLCUM, 'model-karnesi.json'))) {
		sorunlar.push(
			'Model ölçümü hiç yapılmamış: testler/olcum/model-karnesi.json yok (npm run olcum:model -- <dizin>).'
		);
		return;
	}
	const karne = okuJson('testler', 'olcum', 'model-karnesi.json');
	const yeniden = (neden) =>
		sorunlar.push(`${neden} Modelleri yeniden ölçün: npm run olcum:model -- <modellerin kopyası>`);
	if (karne.kod !== modelKoduOzeti()) {
		yeniden(`Modelleri çalıştıran kod son ölçümden (${karne.tarih}, ${karne.surum}) beri değişti.`);
	}
	for (const [tur, m] of Object.entries(MODELLER)) {
		const kayit = karne.modeller?.[tur];
		if (!kayit) {
			yeniden(`${m.ad}: ölçüm kaydı yok.`);
			continue;
		}
		const simdi = modelKimligi(tur);
		if (kayit.model !== simdi.model) yeniden(`${m.ad}: model dosyası değişti (yeni model).`);
		if (kayit.kume !== simdi.kume) yeniden(`${m.ad}: ölçüm kümesi değişti.`);
		Object.assign(ham, kayit.sayilar);
	}
	ham['model.olcum_tarihi'] = karne.tarih;
}

// ---------------------------------------------------------------------------------------------
// Depodan sayılanlar: testler, özellik haritası
// ---------------------------------------------------------------------------------------------

function testSayilari() {
	const rust = [
		...dosyalar('src-tauri/src', (ad) => ad.endsWith('.rs')),
		...dosyalar('src-tauri/tests', (ad) => ad.endsWith('.rs')),
		...dosyalar('crates', (ad) => ad.endsWith('.rs'))
	];
	let arka = 0;
	for (const d of rust) {
		arka += (readFileSync(d, 'utf8').match(/^\s*#\[(tokio::)?test\b/gm) ?? []).length;
	}
	ham['test.arkauc'] = arka;
	let arayuz = 0;
	for (const d of dosyalar('testler/arayuz', (ad) => ad.endsWith('.spec.ts'))) {
		arayuz += (readFileSync(d, 'utf8').match(/^\s*test\(/gm) ?? []).length;
	}
	ham['test.arayuz'] = arayuz;
	const say = (ad) =>
		oku('testler', 'metinler', ad)
			.split('\n')
			.filter((s) => s.trim() && !s.startsWith('#')).length;
	ham['test.ornek_cumle'] = say('noktalama-yanlis.txt') + say('noktalama-dogru.txt');
}

function komutlar() {
	const kaynak = oku('src-tauri', 'src', 'commands.rs');
	const blok = kaynak.match(/katip_commands!\[([\s\S]*?)\];/)?.[1];
	if (!blok) throw new Error('commands.rs içinde katip_commands![…] listesi bulunamadı');
	return blok
		.split('\n')
		.map((s) =>
			s
				.replace(/\/\/.*$/, '')
				.trim()
				.replace(/,$/, '')
		)
		.filter((s) => /^[a-z_0-9]+$/.test(s));
}

/** Gösterilen test dosyada gerçekten var mı: Rust'ta `fn ad(`, arayüzde tırnak içinde başlık. */
function testVar(dosya, ad) {
	const kaynak = oku(dosya);
	const kacir = ad.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
	if (dosya.endsWith('.rs')) return new RegExp(`\\bfn\\s+${kacir}\\s*\\(`).test(kaynak);
	return ["'", '"', '`'].some((t) => kaynak.includes(t + ad + t));
}

function ozellikHaritasi() {
	const harita = okuJson('testler', 'olcum', 'ozellikler.json');
	const ozellikler = harita.ozellikler;
	const kayitli = komutlar();
	const gecen = new Map();
	const DUZEYLER = ['arayuz', 'arkauc', 'modelli', 'yok'];
	const kimlikler = new Set();
	for (const o of ozellikler) {
		const ad = `Özellik haritası (${o.kimlik})`;
		if (kimlikler.has(o.kimlik)) sorunlar.push(`${ad}: kimlik iki kez geçiyor.`);
		kimlikler.add(o.kimlik);
		if (!DUZEYLER.includes(o.duzey)) sorunlar.push(`${ad}: bilinmeyen düzey "${o.duzey}".`);
		for (const k of o.komutlar ?? []) {
			if (!kayitli.includes(k)) sorunlar.push(`${ad}: "${k}" diye bir komut yok.`);
			gecen.set(k, (gecen.get(k) ?? 0) + 1);
		}
		const testler = o.testler ?? [];
		for (const t of testler) {
			if (!existsSync(yol(t.dosya))) {
				sorunlar.push(`${ad}: test dosyası yok: ${t.dosya}`);
			} else if (!testVar(t.dosya, t.ad)) {
				sorunlar.push(`${ad}: ${t.dosya} içinde "${t.ad}" diye bir test yok.`);
			}
		}
		const arayuzde = testler.some((t) => t.dosya.startsWith('testler/arayuz/'));
		if (o.duzey === 'arayuz' && !arayuzde) {
			sorunlar.push(`${ad}: düzey "arayuz" ama arayüz testi gösterilmemiş.`);
		}
		if ((o.duzey === 'arayuz' || o.duzey === 'arkauc') && testler.length === 0) {
			sorunlar.push(`${ad}: düzey "${o.duzey}" ama test gösterilmemiş.`);
		}
		if (o.duzey === 'yok' && testler.length > 0) {
			sorunlar.push(`${ad}: test gösterilmiş ama düzey "yok".`);
		}
		if ((o.duzey === 'yok' || o.duzey === 'modelli') && !o.bosluk?.trim()) {
			sorunlar.push(`${ad}: testi olmayan özelliğin "bosluk" alanı boş bırakılamaz.`);
		}
	}
	for (const k of kayitli) {
		const n = gecen.get(k) ?? 0;
		if (n === 0) {
			sorunlar.push(
				`Yeni komut "${k}" özellik haritasında yok: testler/olcum/ozellikler.json içinde bir özelliğe ekleyin ve testini gösterin.`
			);
		} else if (n > 1) {
			sorunlar.push(`Komut "${k}" özellik haritasında ${n} özellikte geçiyor (bir kez geçmeli).`);
		}
	}
	// Kullanım belgesindeki her özellik başlığı haritada olmalı: belgelenen özellik testsiz kalmasın.
	const basliklar = oku('docs', 'kullanim.md')
		.split('\n')
		.filter((s) => /^#{2,3} /.test(s))
		.map((s) => s.replace(/^#+ /, '').trim());
	const belgeler = new Set(ozellikler.flatMap((o) => o.belgeler ?? (o.belge ? [o.belge] : [])));
	const disi = new Set(harita.ozellikOlmayanBasliklar ?? []);
	for (const b of basliklar) {
		if (!belgeler.has(b) && !disi.has(b)) {
			sorunlar.push(
				`Kullanım belgesindeki "${b}" başlığı özellik haritasında yok (testler/olcum/ozellikler.json).`
			);
		}
	}
	for (const b of [...belgeler, ...disi]) {
		if (!basliklar.includes(b)) {
			sorunlar.push(`Özellik haritasındaki "${b}" başlığı docs/kullanim.md içinde yok.`);
		}
	}
	const say = (d) => ozellikler.filter((o) => o.duzey === d).length;
	ham['ozellik.sayi'] = ozellikler.length;
	ham['ozellik.arayuz'] = say('arayuz');
	ham['ozellik.arkauc'] = say('arkauc');
	ham['ozellik.modelli'] = say('modelli');
	ham['ozellik.testsiz'] = say('yok');
	ham['ozellik.testli'] = say('arayuz') + say('arkauc');
	ham['komut.sayi'] = kayitli.length;
	const duzey = new Map(ozellikler.flatMap((o) => (o.komutlar ?? []).map((k) => [k, o.duzey])));
	ham['komut.testli'] = kayitli.filter((k) => ['arayuz', 'arkauc'].includes(duzey.get(k))).length;
}

// ---------------------------------------------------------------------------------------------
// Yazım denetimi: sözlük (hunspell) kelime kümesinden geçirilir
// ---------------------------------------------------------------------------------------------

async function yazimOlc() {
	const kume = okuJson('testler', 'olcum', 'veri', 'yazim.json');
	const { createHunspellFromStrings } = await import('hunspell-wasm');
	const h = await createHunspellFromStrings(
		readFileSync(yol('static', 'dictionaries', 'tr_TR.aff'), 'utf8'),
		readFileSync(yol('static', 'dictionaries', 'tr_TR.dic'), 'utf8')
	);
	// Uygulamadaki `testSpelling` ile aynı kural (src/lib/editor/spellChecker.ts).
	// Kelime, uygulamadaki gibi harf dizilerine bölünür ("vb." → "vb"); hepsi sözlükte olmalı.
	const HARFLER = /[a-zA-ZçÇğĞıİöÖşŞüÜâÂîÎûÛ]+/g;
	const dogruMu = (kelime) =>
		(kelime.match(HARFLER) ?? []).every(
			(k) => k.length < 2 || /^\d+$/.test(k) || h.testSpelling(k)
		);
	const ayrinti = [];
	// Yanlış kelimeler: tek kelimelik olanlar sözlükte bulunmamalı.
	const yanlis = kume.yanlis.filter((o) => !/\s/.test(o.yanlis));
	let isaretlenen = 0;
	let oneride = 0;
	let onerilebilir = 0;
	for (const o of yanlis) {
		if (dogruMu(o.yanlis)) {
			ayrinti.push(`KAÇAK (yanlış kelime kabul edildi) [${o.tur}] ${o.yanlis} → ${o.dogru}`);
			continue;
		}
		isaretlenen++;
		if (/\s/.test(o.dogru)) continue; // iki kelimelik doğru biçim öneri listesinde aranmaz
		onerilebilir++;
		const oneriler = h.getSpellingSuggestions(o.yanlis).slice(0, 5);
		if (oneriler.includes(o.dogru)) oneride++;
		else
			ayrinti.push(`ÖNERİ YOK [${o.tur}] ${o.yanlis} → ${o.dogru} (çıkan: ${oneriler.join(', ')})`);
	}
	// Doğru kelimeler: özel adlar sözlüğe değil arka uca sorulur; burada ölçülmez (arayüz ölçer).
	// Kısaltmalar da öyle: büyük harfli bilinmeyen kelime uygulamada önce arka uca sorulur.
	const dogru = kume.dogru.filter((o) => o.tur !== 'ozel-ad' && o.tur !== 'kisaltma');
	let kabul = 0;
	for (const o of dogru) {
		if (dogruMu(o.kelime)) kabul++;
		else ayrinti.push(`YANLIŞ ALARM (doğru kelime işaretlendi) [${o.tur}] ${o.kelime}`);
	}
	ham['yazim.yanlis'] = yanlis.length;
	ham['yazim.yanlis_isaretlenen'] = isaretlenen;
	ham['yazim.onerilebilir'] = onerilebilir;
	ham['yazim.oneride_dogru'] = oneride;
	ham['yazim.dogru'] = dogru.length;
	ham['yazim.dogru_kabul'] = kabul;
	mkdirSync(join(CIKTI, 'ayrinti'), { recursive: true });
	writeFileSync(join(CIKTI, 'ayrinti', 'yazim.txt'), ayrinti.join('\n') + '\n');
}

// ---------------------------------------------------------------------------------------------
// Sohbet modelleri (GGUF): katalogdaki her model ölçülmüş ve eşikleri tutuyor olmalı
// ---------------------------------------------------------------------------------------------

function sohbetModelleri() {
	const kaynak = oku('src-tauri', 'src', 'llm', 'models.rs');
	const katalog = [...kaynak.matchAll(/ModelInfo\s*\{([\s\S]*?)\n {4}\}/g)]
		.map((m) => m[1])
		.map((g) => ({
			ad: g.match(/\bname:\s*"([^"]+)"/)?.[1],
			aile: g.match(/family_id:\s*(?:Some\()?"([^"]+)"/)?.[1],
			url: g.match(/\burl:\s*"([^"]+)"/)?.[1],
			bayt: Number(g.match(/size_bytes:\s*([\d_]+)/)?.[1]?.replaceAll('_', ''))
		}));
	// Ayrıştırma bir girdiyi kaçırırsa ölçülmemiş model sessizce geçmesin: sayı, dizinin
	// bildirilen boyuyla aynı olmalı ve her girdinin adresi ile boyutu okunabilmeli.
	const bildirilen = Number(kaynak.match(/MODEL_CATALOG:\s*\[ModelInfo;\s*(\d+)\]/)?.[1]);
	if (katalog.length === 0 || katalog.length !== bildirilen) {
		throw new Error(
			`models.rs içindeki katalog okunamadı: ${bildirilen} girdi bildirilmiş, ${katalog.length} girdi bulundu`
		);
	}
	for (const m of katalog) {
		if (!m.ad || !m.url || !Number.isFinite(m.bayt)) {
			throw new Error(
				`models.rs içindeki bir katalog girdisinin adı, adresi ya da boyutu okunamadı`
			);
		}
	}
	const betik = oku('testler', 'model-olcumu', 'olc.py');
	const puan = okuJson('testler', 'model-olcumu', 'puan.json');
	const hakem = okuJson('testler', 'model-olcumu', 'hakem.json');
	const kayit = okuJson('testler', 'model-olcumu', 'kayit.json');
	const kipEkleri = oku('src-tauri', 'src', 'llm', 'client.rs').match(
		/fn mode_prompt[\s\S]*?\n}/
	)?.[0];
	if (!kipEkleri) throw new Error('client.rs içinde mode_prompt işlevi bulunamadı');
	const istem = ozet(kaynakIstem(oku('src-tauri', 'src', 'config.rs')) + '\n' + kipEkleri);
	if (kayit.istem !== istem) {
		sorunlar.push(
			'Yapay zekâ düzeltme istemi (DEFAULT_SYSTEM_PROMPT ya da kip ekleri) son model ölçümünden beri değişti. Katalogdaki modelleri yeniden ölçün (testler/model-olcumu/README.md) ve kayit.json içindeki özeti güncelleyin.'
		);
	}
	ham['llm.katalog'] = katalog.length;
	let gecen = 0;
	for (const m of katalog) {
		const ad = `Sohbet modeli ${m.ad}`;
		// Ölçüm betiğindeki kayıt aynı dosyayı göstermeli: aynı adres, aynı boyut.
		// Betik adresleri `HF + '…'` biçiminde yazar; alan adından sonrası aranır.
		const adresSonu = m.url.replace('https://huggingface.co/', '');
		const satir = betik.split('\n').find((s) => s.includes(`'${adresSonu}'`));
		if (!satir || !satir.includes(String(m.bayt))) {
			sorunlar.push(
				`${ad}: katalogdaki dosya (${m.url}, ${m.bayt} bayt) ölçülmemiş. Önce ölçün: testler/model-olcumu/README.md.`
			);
			continue;
		}
		const olcumAdi = satir.match(/\(\s*['"]([^'"]+)['"]/)?.[1];
		const p = puan[olcumAdi];
		if (!p) {
			sorunlar.push(`${ad}: testler/model-olcumu/puan.json içinde "${olcumAdi}" kaydı yok.`);
			continue;
		}
		const kullanilamaz = (bakis) =>
			hakem.hakemler.find((h) => h.bakis === bakis)?.modeller.find((x) => x.model === olcumAdi)
				?.kullanilamaz_ornek_sayisi;
		let tamam = true;
		for (const k of hedefler.sohbetModeli.kurallar) {
			const deger = k.hakem ? kullanilamaz(k.hakem) : k.payda ? p[k.pay] / p[k.payda] : p[k.deger];
			ham[`llm.${olcumAdi}.${k.kimlik}`] = deger;
			if (typeof deger !== 'number' || Number.isNaN(deger)) {
				sorunlar.push(`${ad}: "${k.ad}" ölçülmemiş.`);
				tamam = false;
			} else if (k.yon === 'dusuk' ? deger > k.sinir : deger < k.sinir) {
				sorunlar.push(
					`${ad}: ${k.ad} ${bicimle(deger, k.bicim)}; sınır ${k.yon === 'dusuk' ? 'en çok' : 'en az'} ${bicimle(k.sinir, k.bicim)}. Bu model katalogda duramaz.`
				);
				tamam = false;
			}
		}
		if (tamam) gecen++;
	}
	ham['llm.katalog_gecen'] = gecen;
}

/** `DEFAULT_SYSTEM_PROMPT` sabitinin metni (tanımın başından sonraki `";`a kadar). */
function kaynakIstem(kaynak) {
	const bas = kaynak.indexOf('DEFAULT_SYSTEM_PROMPT');
	if (bas < 0) throw new Error('config.rs içinde DEFAULT_SYSTEM_PROMPT bulunamadı');
	const son = kaynak.indexOf('";', bas);
	if (son < 0) throw new Error('config.rs içinde DEFAULT_SYSTEM_PROMPT sabitinin sonu bulunamadı');
	return kaynak.slice(bas, son);
}

// ---------------------------------------------------------------------------------------------
// Bu çalıştırmada testlerin yazdığı sayılar; arayüz testlerinin sonucu
// ---------------------------------------------------------------------------------------------

function calistirmaSayilari() {
	if (!existsSync(CIKTI)) return;
	// Arayüz testleri model dizinle (KATIP_E2E_VERI) çalıştıysa sayıları karneye girmez: atlanan
	// test sayısı ve yazım ölçümü modelsiz çalıştırmadan farklı çıkar, GitHub'daki sayıyı tutmaz.
	const acilis = join(CIKTI, 'arayuz-acilis.json');
	const modelli =
		existsSync(acilis) && JSON.parse(readFileSync(acilis, 'utf8'))['arayuz.modelli'] === 1;
	if (modelli) {
		notlar.push(
			'Arayüz testleri model dizinle (KATIP_E2E_VERI) çalışmış; arayüz ölçüleri karneye alınmadı.'
		);
	}
	for (const ad of readdirSync(CIKTI)) {
		// model-*.json dosyaları yalnızca --model-kaydet ile karneye geçer.
		if (!ad.endsWith('.json') || ad.startsWith('model-') || ad === 'arayuz-testleri.json') continue;
		if (modelli && ad.startsWith('arayuz-')) continue;
		Object.assign(ham, JSON.parse(readFileSync(join(CIKTI, ad), 'utf8')));
	}
	delete ham['arayuz.modelli'];
	const rapor = join(CIKTI, 'arayuz-testleri.json');
	if (existsSync(rapor) && !modelli) {
		const s = JSON.parse(readFileSync(rapor, 'utf8')).stats;
		ham['arayuz.gecen'] = s.expected;
		ham['arayuz.atlanan'] = s.skipped;
		ham['arayuz.basarisiz'] = s.unexpected + s.flaky;
		ham['sure.arayuz_testleri_sn'] = Math.round(s.duration / 1000);
		const exe = yol('src-tauri', 'target', 'release', 'katip-e2e.exe');
		if (existsSync(exe)) ham['boyut.uygulama_mb'] = yuvarla(statSync(exe).size / 1048576);
	}
}

// ---------------------------------------------------------------------------------------------
// Karne
// ---------------------------------------------------------------------------------------------

function bicimle(deger, bicim) {
	if (typeof deger !== 'number') return String(deger ?? '—');
	const tr = (x, n) => x.toLocaleString('tr-TR', { maximumFractionDigits: n });
	if (bicim === 'oran') return `%${tr(deger * 100, 1)}`;
	if (bicim === 'ms') return `${tr(deger, 0)} ms`;
	if (bicim === 'sn') return `${tr(deger, 0)} sn`;
	if (bicim === 'mb') return `${tr(deger, 1)} MB`;
	return tr(deger, 2);
}

/** Tanıma göre ölçünün değerini hesaplar; kaynağı yoksa `null`. */
function hesapla(t) {
	if (t.payda) {
		const [pay, payda] = [ham[t.pay], ham[t.payda]];
		if (typeof pay !== 'number' || typeof payda !== 'number') return null;
		if (payda === 0) return null;
		return { deger: yuvarla(pay / payda), pay, payda };
	}
	const deger = ham[t.deger];
	return typeof deger === 'number' ? { deger: yuvarla(deger) } : null;
}

const kotuMu = (t, deger, esik) => (t.yon === 'dusuk' ? deger > esik : deger < esik);

/** Son yayımlanan sürümün karnesi (bu sürüm dondurulmuşsa o; yoksa ondan önceki en yenisi). */
function oncekiSurum() {
	const dizin = join(OLCUM, 'surumler');
	if (!existsSync(dizin)) return null;
	const parca = (s) => s.split('.').map(Number);
	const kucukEsit = (a, b) => {
		const [x, y] = [parca(a), parca(b)];
		for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] < y[i];
		return true;
	};
	const surumler = readdirSync(dizin)
		.filter((ad) => /^\d+\.\d+\.\d+\.json$/.test(ad))
		.map((ad) => ad.slice(0, -5))
		.filter((s) => kucukEsit(s, SURUM))
		.sort((a, b) => (kucukEsit(a, b) ? -1 : 1));
	const son = surumler.at(-1);
	return son
		? { surum: son, ...JSON.parse(readFileSync(join(dizin, `${son}.json`), 'utf8')) }
		: null;
}

async function main() {
	if (secenek.has('--model-kaydet')) {
		await modelKaydet();
		return;
	}
	testSayilari();
	ozellikHaritasi();
	await yazimOlc();
	sohbetModelleri();
	modelKatmani();
	calistirmaSayilari();

	// Dondurulan karne eksiksiz olmalı: --dondur arayüz katmanını da ister.
	const tam = secenek.has('--tam') || secenek.has('--dondur');
	const yaz = secenek.has('--yaz');
	const kayitYolu = join(OLCUM, 'karne.json');
	const kayitli = existsSync(kayitYolu) ? JSON.parse(readFileSync(kayitYolu, 'utf8')) : null;
	const onceki = oncekiSurum();
	const satirlar = [];
	const yeni = {};

	for (const t of hedefler.olcumler) {
		const h = hesapla(t);
		const satir = { t, h, durum: 'tamam', not: '' };
		satirlar.push(satir);
		if (!h) {
			const zorunlu = t.katman !== 'arayuz' || tam;
			satir.durum = zorunlu ? 'ÖLÇÜLMEDİ' : 'ölçülmedi';
			if (zorunlu) {
				sorunlar.push(
					`${t.ad}: ölçülmedi (${t.katman === 'arayuz' ? 'arayüz testleri çalışmadı' : 'testler bu sayıyı yazmadı'}).`
				);
			}
			// Bu çalıştırmada ölçülmeyen ölçünün kayıtlı değeri karnede kalır.
			if (kayitli?.olcumler?.[t.kimlik]) yeni[t.kimlik] = kayitli.olcumler[t.kimlik];
			continue;
		}
		const kesin = t.kesin !== false;
		if (kesin) yeni[t.kimlik] = h;
		// 1. Alt sınır.
		if (typeof t.sinir === 'number' && kotuMu(t, h.deger, t.sinir)) {
			satir.durum = 'SINIRIN ALTINDA';
			sorunlar.push(
				`${t.ad}: ${bicimle(h.deger, t.bicim)}; sınır ${t.yon === 'dusuk' ? 'en çok' : 'en az'} ${bicimle(t.sinir, t.bicim)}.`
			);
		}
		// 2. Kayıtlı karneyle aynı mı?
		const eski = kayitli?.olcumler?.[t.kimlik];
		if (
			kesin &&
			!yaz &&
			(!eski || eski.deger !== h.deger || eski.pay !== h.pay || eski.payda !== h.payda)
		) {
			satir.not = eski
				? `kayıtlı: ${bicimle(eski.deger, t.bicim)}${eski.payda ? ` (${eski.pay}/${eski.payda})` : ''}`
				: 'kayıtlı değer yok';
			if (satir.durum === 'tamam') satir.durum = 'DEĞİŞTİ';
			sorunlar.push(
				`${t.ad}: ${satir.not}, şimdi ${bicimle(h.deger, t.bicim)}${h.payda ? ` (${h.pay}/${h.payda})` : ''}. Değişiklik isteniyorsa "npm run olcum -- --yaz" ile karneyi güncelleyin.`
			);
		}
		// 2b. Kayıtlı değerden kötüyse --yaz ile de onaylanmaz: gerekçesi yazılmalıdır.
		const izinli = t.gerilemeIzni?.surum === SURUM && !!t.gerilemeIzni.gerekce?.trim();
		if (kesin && eski && kotuMu(t, h.deger, eski.deger) && !izinli) {
			satir.durum = 'GERİLEDİ';
			sorunlar.push(
				`${t.ad}: kayıtlı karnedeki ${bicimle(eski.deger, t.bicim)} değerinden ${bicimle(h.deger, t.bicim)} değerine geriledi. Gerileme bilerek yapıldıysa hedefler.json içinde bu ölçüye "gerilemeIzni": {"surum": "${SURUM}", "gerekce": "…"} yazın; --yaz gerekçesiz gerilemeyi kaydetmez.`
			);
		}
		// 3. Son sürümün gerisine düşmek.
		const son = onceki?.olcumler?.[t.kimlik];
		if (kesin && son && kotuMu(t, h.deger, son.deger)) {
			const izin = t.gerilemeIzni;
			if (izin?.surum === SURUM && izin.gerekce?.trim()) {
				notlar.push(
					`${t.ad}: ${onceki.surum} sürümündeki ${bicimle(son.deger, t.bicim)} değerinden ${bicimle(h.deger, t.bicim)} değerine geriledi (izinli: ${izin.gerekce})`
				);
			} else {
				satir.durum = 'GERİLEDİ';
				sorunlar.push(
					`${t.ad}: ${onceki.surum} sürümünde ${bicimle(son.deger, t.bicim)} idi, şimdi ${bicimle(h.deger, t.bicim)}. Gerileme bilerek yapıldıysa hedefler.json içinde bu ölçüye "gerilemeIzni": {"surum": "${SURUM}", "gerekce": "…"} yazın.`
				);
			}
		}
		if (satir.durum === 'tamam' && typeof t.hedef === 'number' && !kotuMu(t, h.deger, t.hedef)) {
			satir.durum = 'hedefte';
		}
	}

	// Buraya kadar çıkan sorunlar karnenin yazılmasını da engeller: eksik ya da sınırın altındaki
	// bir ölçüm onaylanmış sayılmasın.
	const engel = sorunlar.length;

	// Bu sürümün dondurulmuş karnesi: sürüm numarası değiştiyse yenisi istenir.
	const dondurulmus = join(OLCUM, 'surumler', `${SURUM}.json`);
	if (!secenek.has('--dondur') && !existsSync(dondurulmus)) {
		sorunlar.push(
			`Bu sürümün (${SURUM}) karnesi saklanmamış: öteki adımlar geçiyorsa "npm run surum-denetimi -- --dondur" ile (ya da tam denetimin hemen ardından "npm run olcum -- --dondur" ile) testler/olcum/surumler/${SURUM}.json dosyasını yazıp commit edin.`
		);
	}

	// Tablo.
	const tablo = [['Alan', 'Ölçü', 'Değer', 'Sınır', 'Hedef', 'Durum']];
	for (const { t, h, durum, not } of satirlar) {
		tablo.push([
			t.alan,
			t.ad,
			h ? bicimle(h.deger, t.bicim) + (h.payda ? ` (${h.pay}/${h.payda})` : '') : '—',
			typeof t.sinir === 'number'
				? (t.yon === 'dusuk' ? '≤ ' : '≥ ') + bicimle(t.sinir, t.bicim)
				: '',
			typeof t.hedef === 'number' ? bicimle(t.hedef, t.bicim) : '',
			durum + (not ? ` (${not})` : '')
		]);
	}
	const en = tablo[0].map((_, i) => Math.max(...tablo.map((s) => s[i].length)));
	console.log(`\nKatip ${SURUM} karnesi${onceki ? ` (karşılaştırma: ${onceki.surum})` : ''}\n`);
	for (const s of tablo) console.log('  ' + s.map((h, i) => h.padEnd(en[i])).join('  '));

	// Rapor dosyası (GitHub özetine de yazılır).
	const md = [
		`## Katip ${SURUM} karnesi`,
		'',
		`| ${tablo[0].join(' | ')} |`,
		`|${tablo[0].map(() => '---').join('|')}|`,
		...tablo.slice(1).map((s) => `| ${s.join(' | ')} |`),
		'',
		sorunlar.length > 0
			? `**${sorunlar.length} sorun:**\n\n${sorunlar.map((s) => `- ${s}`).join('\n')}`
			: 'Kapı açık: bütün ölçüler sınırların içinde.',
		''
	].join('\n');
	mkdirSync(CIKTI, { recursive: true });
	writeFileSync(join(CIKTI, 'karne.md'), md);
	if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, md);

	const karne = {
		aciklama:
			'Kayıtlı karne: kesin ölçülerin son onaylanan değerleri. `npm run olcum -- --yaz` yazar; elle düzenlenmez. Tanımlar ve sınırlar: hedefler.json.',
		surum: SURUM,
		olcumler: yeni
	};
	if (yaz && engel > 0) {
		console.error('\nSorunlar varken karne yazılmaz; önce aşağıdakiler giderilmeli.');
	} else if (yaz) {
		writeFileSync(kayitYolu, JSON.stringify(karne, null, '\t') + '\n');
		// Okunur biçimi: kayıtlı değerler, sınırlar ve hedefler tek tabloda.
		const satir = (t) => {
			const k = yeni[t.kimlik];
			const sinir =
				typeof t.sinir === 'number'
					? (t.yon === 'dusuk' ? '≤ ' : '≥ ') + bicimle(t.sinir, t.bicim)
					: '';
			const deger = k
				? bicimle(k.deger, t.bicim) + (k.payda ? ` (${k.pay}/${k.payda})` : '')
				: t.kesin === false
					? 'bilgisayara göre değişir'
					: '—';
			const hedef = typeof t.hedef === 'number' ? bicimle(t.hedef, t.bicim) : '';
			return `| ${t.ad} | ${deger} | ${sinir} | ${hedef} |`;
		};
		const alanlar = [...new Set(hedefler.olcumler.map((t) => t.alan))];
		const okunur = [
			`# Katip karnesi (${SURUM})`,
			'',
			'Bu dosyayı `npm run olcum -- --yaz` yazar; elle düzenlenmez. Ölçülerin anlamı, sınırların nasıl konduğu ve kapı kuralları: [README.md](README.md).',
			'',
			...alanlar.flatMap((alan) => [
				`## ${alan}`,
				'',
				'| Ölçü | Değer | Sınır | Hedef |',
				'|---|---|---|---|',
				...hedefler.olcumler.filter((t) => t.alan === alan).map(satir),
				''
			])
		].join('\n');
		writeFileSync(join(OLCUM, 'KARNE.md'), okunur);
		console.log('\nYazıldı: testler/olcum/karne.json ve KARNE.md (git diff ile gözden geçirin).');
	}
	if (secenek.has('--dondur')) {
		if (sorunlar.length > 0) {
			console.error('\nSorunlar varken karne dondurulmaz.');
		} else {
			mkdirSync(dirname(dondurulmus), { recursive: true });
			const tumu = Object.fromEntries(satirlar.filter((s) => s.h).map((s) => [s.t.kimlik, s.h]));
			writeFileSync(
				dondurulmus,
				JSON.stringify(
					{ surum: SURUM, tarih: new Date().toISOString().slice(0, 10), olcumler: tumu },
					null,
					'\t'
				) + '\n'
			);
			console.log(`Yazıldı: testler/olcum/surumler/${SURUM}.json`);
		}
	}

	for (const n of notlar) console.log(`\nNot: ${n}`);
	if (sorunlar.length > 0) {
		console.error(`\n${sorunlar.length} sorun:\n  - ${sorunlar.join('\n  - ')}`);
		console.error('\nKapı kapalı. Sürüm çıkarmayın.');
		process.exit(1);
	}
	console.log('\nKapı açık: bütün ölçüler sınırların içinde.');
}

main().catch((e) => {
	console.error(e);
	process.exit(1);
});
