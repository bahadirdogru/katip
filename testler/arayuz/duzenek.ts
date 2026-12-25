// Uçtan uca arayüz testlerinin düzeneği: derlenmiş Katip'i boş bir veri diziniyle açar ve
// penceresine (WebView2) hata ayıklama kapısından bağlanır. Gerçek uygulama, gerçek Rust
// komutları çalışır; yalnızca işletim sisteminin dosya seçme pencereleri yerine testin
// verdiği yol döner.
//
// Yalnızca Windows'ta çalışır: WebView2 Chromium tabanlıdır ve bu kapıyı açar. Linux ve
// macOS'teki WebKit açmaz; orada arka uç testleri (`npm run test:arka`) çalışır.
import { test as temel, expect, chromium, type Browser, type Page } from '@playwright/test';
import { execSync, spawn, type ChildProcess } from 'node:child_process';
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync
} from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const BURASI = dirname(fileURLToPath(import.meta.url));
export const DEPO = resolve(BURASI, '..', '..');
export const METINLER = join(DEPO, 'testler', 'metinler');
export const BEKLENEN = join(DEPO, 'testler', 'beklenen');
/** Anlık görüntüler yeniden yazılsın mı (arka uç testiyle aynı değişken) */
export const YAZ = !!process.env.KATIP_BEKLENEN_YAZ && process.env.KATIP_BEKLENEN_YAZ !== '0';

/** Ölçülen sayıların yazıldığı klasör; `tools/olcum.mjs` buradan toplar. */
export const OLCUM_CIKTISI = join(DEPO, 'src-tauri', 'target', 'e2e', 'olcum');

/** Ölçülen sayıları `<ad>.json` olarak yazar (anahtar → sayı). Eşikler hedefler.json'dadır. */
export function olcumYaz(ad: string, sayilar: Record<string, number>, ayrinti?: string): void {
	mkdirSync(join(OLCUM_CIKTISI, 'ayrinti'), { recursive: true });
	writeFileSync(join(OLCUM_CIKTISI, `${ad}.json`), JSON.stringify(sayilar, null, '\t') + '\n');
	if (ayrinti !== undefined) writeFileSync(join(OLCUM_CIKTISI, 'ayrinti', `${ad}.txt`), ayrinti);
}

export function metinOku(ad: string): string {
	return readFileSync(join(METINLER, ad), 'utf8').replace(/\r\n/g, '\n');
}

export function beklenenOku(ad: string): string {
	return readFileSync(join(BEKLENEN, ad), 'utf8').replace(/\r\n/g, '\n');
}

/** `# Başlık` ve boş satırla ayrılmış paragraflardan oluşan örnek metni HTML'e çevirir. */
export function mdHtml(md: string): string {
	const kacir = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
	return md
		.split('\n')
		.map((s) => s.trim())
		.filter((s) => s !== '')
		.map((s) => (s.startsWith('# ') ? `<h1>${kacir(s.slice(2))}</h1>` : `<p>${kacir(s)}</p>`))
		.join('');
}

function uygulamaYolu(): string {
	const verilen = process.env.KATIP_E2E_EXE;
	if (verilen) return resolve(verilen);
	// `npm run test:derle` derlemeyi bu adla kopyalar (cargo test katip.exe'yi değiştirir).
	return join(DEPO, 'src-tauri', 'target', 'release', 'katip-e2e.exe');
}

function bosKapi(): Promise<number> {
	return new Promise((tamam, hata) => {
		const s = createServer();
		s.once('error', hata);
		s.listen(0, '127.0.0.1', () => {
			const adres = s.address();
			const kapi = typeof adres === 'object' && adres ? adres.port : 0;
			s.close(() => tamam(kapi));
		});
	});
}

/**
 * WebView2'nin hata ayıklama adresini bekler. Kapı önce istenen numarada, sonra WebView2'nin
 * kendi yazdığı `DevToolsActivePort` dosyasındaki numarada; IPv4 ve IPv6 adreslerinde denenir.
 */
async function kapiyiBekle(
	kapi: number,
	surec: ChildProcess,
	sureMs: number,
	webDizini: string
): Promise<string> {
	const son = Date.now() + sureMs;
	for (;;) {
		if (surec.exitCode !== null) {
			throw new Error(`Katip açılmadan kapandı (çıkış kodu ${surec.exitCode}).`);
		}
		const kapilar = new Set(kapi > 0 ? [kapi] : []);
		try {
			const yazilan = readFileSync(join(webDizini, 'EBWebView', 'DevToolsActivePort'), 'utf8');
			const n = Number(yazilan.split('\n')[0]);
			if (n > 0) kapilar.add(n);
		} catch {
			// dosya henüz yok
		}
		for (const k of kapilar) {
			for (const adres of ['127.0.0.1', '[::1]', 'localhost']) {
				try {
					const y = await fetch(`http://${adres}:${k}/json/version`, {
						signal: AbortSignal.timeout(2000)
					});
					if (y.ok) return `http://${adres}:${k}`;
				} catch {
					// henüz açılmadı
				}
			}
		}
		if (Date.now() > son) throw new Error('Katip penceresine bağlanılamadı (süre doldu).');
		await new Promise((r) => setTimeout(r, 250));
	}
}

/**
 * Sayfada çalışır: uygulamanın test kancasını (src/lib/api/kopru.ts) kurar. Rust çağrıları
 * kaydedilir; dosya ve onay pencereleri açılmaz, yanıtlarını test verir.
 */
function araciKur() {
	const w = window as unknown as { __katipTest?: unknown; __e2e?: unknown };
	if (w.__katipTest) return;
	const d = { yollar: [] as (string | null)[], onay: true, cagrilar: [] as unknown[] };
	w.__e2e = d;
	const kaydet = (cmd: string, args: unknown) => {
		let kopya: unknown = null;
		try {
			kopya = JSON.parse(JSON.stringify(args ?? null));
		} catch {
			// aktarılamayan değer (kanal vb.)
		}
		d.cagrilar.push({ cmd, args: kopya });
		if (d.cagrilar.length > 400) d.cagrilar.splice(0, 100);
	};
	w.__katipTest = {
		cagri: kaydet,
		dosya: (tur: 'ac' | 'kaydet', secenekler: unknown) => {
			kaydet(tur === 'ac' ? 'pencere:ac' : 'pencere:kaydet', secenekler);
			return d.yollar.length > 0 ? (d.yollar.shift() ?? null) : null;
		},
		onay: (soru: string) => {
			kaydet('pencere:onay', { soru });
			return d.onay;
		},
		bilgi: (ileti: string) => kaydet('pencere:bilgi', { ileti })
	};
}

export type Cagri = { cmd: string; args: Record<string, unknown> | null };

export class Uygulama {
	/** Yakalanmamış sayfa hataları; her testin sonunda boş olmalıdır. */
	hatalar: string[] = [];

	constructor(
		readonly sayfa: Page,
		/** Testlerin dosya yazdığı geçici dizin */
		readonly cikti: string,
		/** Uygulamanın veri dizini (boş başlar) */
		readonly veri: string
	) {
		sayfa.on('pageerror', (e) => this.hatalar.push(String(e?.stack ?? e)));
	}

	async aracKur(): Promise<void> {
		await this.sayfa.waitForFunction(
			() => !!(window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__
		);
		await this.sayfa.evaluate(araciKur);
	}

	get editor() {
		return this.sayfa.locator('.ProseMirror').first();
	}

	/** Editörü verilen HTML ile doldurur; açık öneri, arama ve seçim kalmaz. */
	async icerik(html: string): Promise<void> {
		await this.aracKur();
		await this.kapat();
		await this.sayfa.evaluate((h) => {
			const ed = (document.querySelector('.ProseMirror') as unknown as { editor: any }).editor;
			ed.commands.setContent(h, true);
			ed.commands.focus('start');
		}, html);
		// Tiptap odağı bir sonraki çizimde verir; beklenmezse sonraki adımın odağını geri alır.
		await expect(this.editor).toBeFocused();
	}

	/** Açık pencere, menü ve arama çubuğunu kapatır; ilk kurulum sorusunu geçer. */
	async kapat(): Promise<void> {
		const simdiDegil = this.sayfa.getByRole('button', { name: 'Şimdi değil' });
		if (await simdiDegil.isVisible()) await simdiDegil.click();
		const arama = this.sayfa.getByRole('search', { name: 'Bul ve değiştir' });
		if (await arama.isVisible()) await arama.getByRole('button', { name: 'Kapat' }).click();
		for (let i = 0; i < 3; i++) {
			if ((await this.sayfa.locator('[role="dialog"], [role="menu"]').count()) === 0) break;
			await this.sayfa.keyboard.press('Escape');
			await this.sayfa.waitForTimeout(150);
		}
	}

	metin(): Promise<string> {
		return this.sayfa.evaluate(() =>
			(document.querySelector('.ProseMirror') as unknown as { editor: any }).editor.getText({
				blockSeparator: '\n'
			})
		);
	}

	html(): Promise<string> {
		return this.sayfa.evaluate(() =>
			(document.querySelector('.ProseMirror') as unknown as { editor: any }).editor.getHTML()
		);
	}

	/** Seçili metin */
	secim(): Promise<string> {
		return this.sayfa.evaluate(() => {
			const ed = (document.querySelector('.ProseMirror') as unknown as { editor: any }).editor;
			const s = ed.state.selection;
			return ed.state.doc.textBetween(s.from, s.to, '\n');
		});
	}

	/** Metinde ilk geçen `aranan` parçasını seçer. */
	async sec(aranan: string): Promise<void> {
		const bulundu = await this.sayfa.evaluate((a) => {
			const ed = (document.querySelector('.ProseMirror') as unknown as { editor: any }).editor;
			let yer: { from: number; to: number } | null = null;
			ed.state.doc.descendants((dugum: any, pos: number) => {
				if (yer || !dugum.isText) return;
				const i = (dugum.text as string).indexOf(a);
				if (i >= 0) yer = { from: pos + i, to: pos + i + a.length };
			});
			if (!yer) return false;
			ed.chain().focus().setTextSelection(yer).run();
			return true;
		}, aranan);
		expect(bulundu, `metinde «${aranan}» bulunamadı`).toBe(true);
		await expect(this.editor).toBeFocused();
	}

	/** Uygulamanın bir Rust komutunu doğrudan çağırır. */
	komut<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
		return this.sayfa.evaluate(
			([c, a]) =>
				(
					window as unknown as { __TAURI_INTERNALS__: { invoke: Function } }
				).__TAURI_INTERNALS__.invoke(c, a),
			[cmd, args] as const
		) as Promise<T>;
	}

	/** Sıradaki dosya pencerelerinin döndüreceği yollar (null: kullanıcı vazgeçti). */
	async dosyaYollari(...yollar: (string | null)[]): Promise<void> {
		await this.aracKur();
		await this.sayfa.evaluate((y) => {
			(window as unknown as { __e2e: { yollar: (string | null)[] } }).__e2e.yollar = y;
		}, yollar);
	}

	/** Onay pencerelerine verilecek yanıt (varsayılan: evet). */
	async onay(yanit: boolean): Promise<void> {
		await this.aracKur();
		await this.sayfa.evaluate((y) => {
			(window as unknown as { __e2e: { onay: boolean } }).__e2e.onay = y;
		}, yanit);
	}

	async cagrilar(cmd?: string): Promise<Cagri[]> {
		const hepsi = await this.sayfa.evaluate(
			() => (window as unknown as { __e2e?: { cagrilar: unknown[] } }).__e2e?.cagrilar ?? []
		);
		return (hepsi as Cagri[]).filter((c) => !cmd || c.cmd === cmd);
	}

	async cagrilariSil(): Promise<void> {
		await this.aracKur();
		await this.sayfa.evaluate(() => {
			(window as unknown as { __e2e: { cagrilar: unknown[] } }).__e2e.cagrilar = [];
		});
	}

	/** Dosya menüsünden bir komut seçer. */
	async dosyaMenusu(ad: string | RegExp): Promise<void> {
		await this.sayfa.getByRole('button', { name: 'Dosya', exact: true }).click();
		await this.sayfa.getByRole('menuitem', { name: ad }).click();
	}

	/** Sağ paneldeki sekmeyi açar (ör. "Dil", sonra "Editör"). */
	async sekme(...adlar: string[]): Promise<void> {
		for (const ad of adlar) {
			// Sekme adının yanında sayı olabilir ("Düzeltmeler 2"). Etkin sekmeye tıklamak paneli
			// kapatır; bu yüzden zaten açık olan sekmeye dokunulmaz.
			const sekme = this.sayfa.getByRole('tab', { name: new RegExp(`^\\s*${ad}(\\s|\\d|$)`) });
			if ((await sekme.getAttribute('aria-selected')) !== 'true') await sekme.click();
		}
	}

	ciktiYolu(ad: string): string {
		return join(this.cikti, ad);
	}
}

/** Uygulama açılamadığında nedenini bulmaya yarayan bilgiler. */
function teshis(kok: string, hataCiktisi: string, kapi: number): string {
	const dene = (ad: string, is: () => string) => {
		try {
			return `${ad}: ${is()}`;
		} catch (e) {
			return `${ad}: (okunamadı: ${(e as Error).message.split('\n')[0]})`;
		}
	};
	const web = join(kok, 'webview');
	return [
		dene('Uygulamanın hata çıktısı', () => hataCiktisi.trim() || '(boş)'),
		dene('WebView2 veri dizini', () =>
			existsSync(web) ? readdirSync(join(web, 'EBWebView')).join(', ') : '(oluşmadı)'
		),
		dene('İstenen kapı', () => String(kapi)),
		dene('DevToolsActivePort', () =>
			readFileSync(join(web, 'EBWebView', 'DevToolsActivePort'), 'utf8').replace(/\n/g, ' ')
		),
		dene('Dinlenen kapılar', () =>
			execSync('netstat -ano -p TCP', { encoding: 'utf8' })
				.split('\n')
				.filter((s) => s.includes('LISTENING') && (s.includes(`:${kapi} `) || /:9\d{3} /.test(s)))
				.slice(0, 8)
				.join(' | ')
		),
		dene('WebView2 komut satırı', () =>
			execSync(
				"powershell -NoProfile -Command \"(Get-CimInstance Win32_Process -Filter \\\"name='msedgewebview2.exe'\\\" | Where-Object { $_.CommandLine -notmatch '--type=' } | Select-Object -First 2 -ExpandProperty CommandLine) -join ' || '\"",
				{ encoding: 'utf8' }
			)
				.trim()
				.slice(0, 1500)
		),
		dene('WebView2 süreçleri', () =>
			execSync('tasklist /FI "IMAGENAME eq msedgewebview2.exe" /FO CSV /NH', { encoding: 'utf8' })
				.trim()
				.split('\n')
				.slice(0, 6)
				.join(' | ')
		),
		dene('WebView2 sürümü', () =>
			execSync(
				'reg query "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v pv',
				{ encoding: 'utf8' }
			).trim()
		)
	].join('\n');
}

/** Anlık görüntü: `testler/beklenen/<ad>`. `KATIP_BEKLENEN_YAZ=1` ise dosya yeniden yazılır. */
export function anlik(ad: string, cikti: string): void {
	const yol = join(BEKLENEN, ad);
	const duz = cikti.replace(/\r\n/g, '\n');
	if (YAZ) {
		mkdirSync(dirname(yol), { recursive: true });
		writeFileSync(yol, duz, 'utf8');
		return;
	}
	expect(existsSync(yol), `${yol} yok; KATIP_BEKLENEN_YAZ=1 ile üretin`).toBe(true);
	expect(
		duz,
		`testler/beklenen/${ad} değişti (isteniyorsa KATIP_BEKLENEN_YAZ=1 ile yeniden yazın)`
	).toBe(beklenenOku(ad));
}

type Calisan = { tarayici: Browser; surec: ChildProcess; uygulama: Uygulama; kok: string };

export const test = temel.extend<{ uyg: Uygulama }, { calisan: Calisan }>({
	// Uygulama bütün testler için bir kez açılır.
	calisan: [
		async ({}, kullan) => {
			if (process.platform !== 'win32') {
				throw new Error('Arayüz testleri yalnızca Windows’ta (WebView2) çalışır.');
			}
			const exe = uygulamaYolu();
			if (!existsSync(exe)) {
				throw new Error(`${exe} yok. Önce "npm run test:derle" ile uygulamayı derleyin.`);
			}
			const kok = mkdtempSync(join(tmpdir(), 'katip-e2e-'));
			// Varsayılan: boş veri dizini (model yok, her çalıştırma aynı). KATIP_E2E_VERI verilirse
			// o dizin kullanılır; içinde modeller varsa modele bağlı testler de çalışır.
			const veri = process.env.KATIP_E2E_VERI
				? resolve(process.env.KATIP_E2E_VERI)
				: join(kok, 'veri');
			const cikti = join(kok, 'cikti');
			mkdirSync(veri, { recursive: true });
			mkdirSync(cikti);
			const kapi = 0;
			const acilis = Date.now();
			const surec = spawn(exe, [], {
				env: {
					...process.env,
					KATIP_VERI_DIZINI: veri,
					WEBVIEW2_USER_DATA_FOLDER: join(kok, 'webview'),
					// Uygulama hata ayıklama kapısını açar; numarayı WebView2 seçer (0) ve
					// DevToolsActivePort dosyasına yazar.
					KATIP_E2E_KAPI: '0'
				},
				stdio: ['ignore', 'ignore', 'pipe']
			});
			let hataCiktisi = '';
			surec.stderr?.on('data', (v) => (hataCiktisi = (hataCiktisi + String(v)).slice(-4000)));
			let tarayici: Browser | undefined;
			try {
				let adres: string;
				try {
					adres = await kapiyiBekle(kapi, surec, 90_000, join(kok, 'webview'));
				} catch (e) {
					throw new Error(`${(e as Error).message}\n${teshis(kok, hataCiktisi, kapi)}`);
				}
				tarayici = await chromium.connectOverCDP(adres);
				// Bağlanır bağlanmaz pencere sayfası listede olmayabilir (yavaş makinede).
				const bagli = tarayici;
				const bul = () =>
					bagli
						.contexts()
						.flatMap((c) => c.pages())
						.find((s) => !s.url().startsWith('devtools://'));
				await expect
					.poll(() => !!bul(), { timeout: 60_000, message: 'Katip penceresi bulunamadı' })
					.toBe(true);
				const sayfa = bul()!;
				await sayfa.locator('.ProseMirror').first().waitFor({ timeout: 60_000 });
				// Açılış süresi: sürecin başlatılmasından yazı alanının görünmesine kadar.
				// `arayuz.modelli`: testler model dizinle çalıştıysa sayıları karneye girmez.
				olcumYaz('arayuz-acilis', {
					'sure.acilis_ms': Date.now() - acilis,
					'arayuz.modelli': process.env.KATIP_E2E_VERI ? 1 : 0
				});
				const uygulama = new Uygulama(sayfa, cikti, veri);
				await uygulama.aracKur();
				// İlk açılış sorusu açılış işleri bitince gelir; testler onun durumunu bilerek başlasın.
				await sayfa
					.getByRole('dialog', { name: 'Akıllı özellikleri indir' })
					.waitFor({ timeout: 20_000 })
					.catch(() => {});
				await kullan({ tarayici, surec, uygulama, kok });
			} finally {
				await tarayici?.close().catch(() => {});
				// Yalnızca bu testin açtığı süreç kapatılır.
				if (surec.exitCode === null) {
					surec.kill();
					await new Promise((r) => setTimeout(r, 1500));
				}
				try {
					rmSync(kok, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
				} catch {
					// WebView2 dosyaları bir süre kilitli kalabilir; geçici dizin sonra silinir.
				}
			}
		},
		{ scope: 'worker', timeout: 180_000 }
	],

	uyg: async ({ calisan }, kullan, bilgi) => {
		const u = calisan.uygulama;
		u.hatalar = [];
		await u.aracKur();
		await kullan(u);
		if (bilgi.status !== bilgi.expectedStatus) {
			const resim = await u.sayfa.screenshot().catch(() => null);
			if (resim) await bilgi.attach('ekran', { body: resim, contentType: 'image/png' });
		}
		expect(u.hatalar, 'Sayfada yakalanmamış hata oluştu').toEqual([]);
	}
});

export { expect };
