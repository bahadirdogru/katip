// .kitap paketlerini açma / kaydetme (Tauri dialog eklentisi + load_kitap / save_kitap).
import type { Editor, JSONContent } from '@tiptap/core';
import { EditorState } from '@tiptap/pm/state';
import { confirm, message, open, save } from '$lib/api/kopru';
import {
	belgeDisaAktar,
	belgeIceAktar,
	GORUNTU_UZANTILARI,
	loadKitap,
	saveKitap,
	type DisaAktarmaBlogu,
	type DisaAktarmaParcasi,
	type IceAktarilan,
	type KitapDocument
} from '$lib/api';
import { commentStore } from '$lib/stores/commentStore.svelte';
import { documentStore } from '$lib/stores/documentStore.svelte';
import { fileNameOf, fileStore, titleOf } from '$lib/stores/fileStore.svelte';
import { ocrModeli } from '$lib/stores/kucukModelStore.svelte';
import { iptalMi, ocrStore } from '$lib/stores/ocrStore.svelte';
import { reviewStore } from '$lib/stores/reviewStore.svelte';
import { settingsStore } from '$lib/stores/settingsStore.svelte';
import { readStored, writeStored } from '$lib/stores/storage';
import { errorText, toastStore } from '$lib/stores/toastStore.svelte';
import { versionHistoryStore } from '$lib/stores/versionHistoryStore.svelte';
import { clearReviewDecorations } from './diffDecorations';
import { ORNEK_ADI, ornekHtml } from './ornek';

const FILTERS = [{ name: 'Katip Belgesi', extensions: ['kitap'] }];
const BELGE_UZANTILARI = ['docx', 'icml', 'pdf', 'txt', 'md'];
const ICE_AKTARMA_FILTRELERI = [
	{
		name: 'Word, InDesign, PDF, metin ve görüntü',
		extensions: [...BELGE_UZANTILARI, ...GORUNTU_UZANTILARI]
	},
	{ name: 'Word belgesi', extensions: ['docx'] },
	{ name: 'InDesign / InCopy (ICML)', extensions: ['icml'] },
	{ name: 'PDF', extensions: ['pdf'] },
	{ name: 'Düz metin', extensions: ['txt', 'md'] },
	{ name: 'Görüntü (metin tanıma)', extensions: GORUNTU_UZANTILARI }
];
const DISA_AKTARMA_FILTRELERI = [
	{ name: 'Word belgesi', extensions: ['docx'] },
	{ name: 'InDesign / InCopy (ICML)', extensions: ['icml'] },
	{ name: 'Düz metin', extensions: ['txt'] }
];
const HECELEME_ANAHTARI = 'katip-disaAktarHecele';

function isTauri(): boolean {
	return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

function requireDesktop(): boolean {
	if (isTauri()) return true;
	toastStore.warning('Dosya işlemleri yalnızca masaüstü uygulamasında kullanılabilir.');
	return false;
}

function buildDocument(editor: Editor, path: string): KitapDocument {
	const now = new Date().toISOString();
	return {
		metadata: {
			title: titleOf(path),
			author: fileStore.author,
			created_at: fileStore.createdAt ?? now,
			updated_at: now,
			plot_summary: documentStore.plotSummary,
			base_font_size: settingsStore.fontSize,
			font_family: settingsStore.fontFamily
		},
		history: versionHistoryStore.toRevisions(),
		comments: commentStore.snapshot(),
		content: editor.getHTML()
	};
}

/** Editöre yeni içerik koyar; öneriler, vurgular ve geri alma geçmişi sıfırlanır. */
function setFreshContent(editor: Editor, html: string) {
	reviewStore.clear();
	clearReviewDecorations(editor);
	editor.commands.setContent(html || '<p></p>', false);
	// Geri alma geçmişini sıfırla: Ctrl+Z açılan dosyanın yerine önceki belgeyi getirmemeli.
	// Eklenti durumları (geçmiş, fark vurguları, yazım denetimi) yeni belgeyle baştan kurulur.
	const { state } = editor.view;
	editor.view.updateState(EditorState.create({ doc: state.doc, plugins: state.plugins }));
}

function applyDocument(editor: Editor, path: string, doc: KitapDocument) {
	const meta = doc.metadata;

	setFreshContent(editor, doc.content);

	documentStore.setPlotSummary(meta?.plot_summary ?? '');
	if (meta?.base_font_size) settingsStore.setFontSize(meta.base_font_size);
	if (meta?.font_family) settingsStore.setFontFamily(meta.font_family);
	commentStore.load(doc.comments ?? []);
	versionHistoryStore.loadRevisions(doc.history ?? []);

	// En sonda: yukarıdaki store güncellemeleri "kaydedilmemiş" işaretini kaldırmış olur.
	fileStore.setFile(path, {
		createdAt: meta?.created_at || new Date().toISOString(),
		author: meta?.author
	});
}

async function writeTo(editor: Editor, path: string): Promise<boolean> {
	const doc = buildDocument(editor, path);
	const changesAtSave = fileStore.changeCount;
	try {
		await saveKitap(path, doc);
	} catch (err) {
		toastStore.error('Dosya kaydedilemedi: ' + errorText(err));
		return false;
	}
	fileStore.setFile(path, { createdAt: doc.metadata.created_at, author: doc.metadata.author });
	// Kayıt sürerken yazılanlar dosyaya girmedi: belge hâlâ "kaydedilmemiş".
	if (fileStore.changeCount !== changesAtSave) fileStore.dirty = true;
	toastStore.success(`"${fileStore.fileName}" kaydedildi.`);
	return true;
}

let iceAktariliyor = false;

/** İçe aktarma (metin tanıma dakikalar sürebilir) bitmeden başka belge açılmaz. */
function iceAktarmaSuruyor(): boolean {
	if (iceAktariliyor) toastStore.info('Başka bir içe aktarma sürüyor.');
	return iceAktariliyor;
}

/** Aç: kaydedilmemiş değişiklik varsa onay ister. */
export async function openKitapFile(editor: Editor): Promise<void> {
	if (!requireDesktop() || iceAktarmaSuruyor()) return;
	try {
		if (fileStore.dirty) {
			const proceed = await confirm(
				'Kaydedilmemiş değişiklikler var. Yine de başka bir dosya açılsın mı?',
				{ title: 'Katip', kind: 'warning', okLabel: 'Aç', cancelLabel: 'Vazgeç' }
			);
			if (!proceed) return;
		}
		const path = await open({ multiple: false, directory: false, filters: FILTERS });
		// Dosya seçici açıkken sürükle-bırakla içe aktarma başlamış olabilir.
		if (!path || iceAktarmaSuruyor()) return;
		const doc = await loadKitap(path);
		applyDocument(editor, path, doc);
		toastStore.success(`"${fileStore.fileName}" açıldı.`);
	} catch (err) {
		toastStore.error('Dosya açılamadı: ' + errorText(err));
	}
}

async function degisikliklerGitsinMi(soru: string): Promise<boolean> {
	if (!fileStore.dirty) return true;
	return isTauri()
		? await confirm(soru, { title: 'Katip', kind: 'warning', okLabel: 'Aç', cancelLabel: 'Vazgeç' })
		: window.confirm(soru);
}

/** Metni kaydedilmemiş yeni bir belge olarak açar (kaydederken `ad` önerilir). */
function taslakAc(editor: Editor, html: string, ad: string): void {
	setFreshContent(editor, html);
	documentStore.setPlotSummary('');
	commentStore.load([]);
	versionHistoryStore.loadRevisions([]);
	fileStore.yeniTaslak(ad);
}

/** Örnek metni (Pembe İncili Kaftan) kaydedilmemiş yeni bir belge olarak açar. */
export async function openSample(editor: Editor): Promise<void> {
	if (iceAktarmaSuruyor()) return;
	if (
		!(await degisikliklerGitsinMi(
			'Kaydedilmemiş değişiklikler var. Yine de örnek metin açılsın mı?'
		))
	)
		return;
	taslakAc(editor, ornekHtml(), ORNEK_ADI);
	toastStore.success(`Örnek metin açıldı: Ömer Seyfettin, “${ORNEK_ADI}”.`);
}

function uzantiVar(yol: string, uzantilar: string[]): boolean {
	const ad = fileNameOf(yol);
	const nokta = ad.lastIndexOf('.');
	return nokta >= 0 && uzantilar.includes(ad.slice(nokta + 1).toLowerCase());
}

/** İçe aktarılabilen dosya mı (sürükle-bırak için)? */
export function iceAktarilabilir(yol: string): boolean {
	return uzantiVar(yol, BELGE_UZANTILARI) || uzantiVar(yol, GORUNTU_UZANTILARI);
}

/** Metin tanıma ile okur; model kurulu değilse indirme onayı ister. null: vazgeçildi. */
async function metinTani(yol: string): Promise<IceAktarilan | null> {
	await ocrModeli.yenile();
	if (!ocrModeli.kurulu) {
		const indirilsin = await confirm('Metin tanıma modeli (4,3 MB) indirilsin mi?', {
			title: 'Katip',
			kind: 'info',
			okLabel: 'İndir',
			cancelLabel: 'Vazgeç'
		});
		if (!indirilsin) return null;
	}
	return ocrStore.oku(yol);
}

/** Dosyayı okur; taranmış sayfalar için metin tanıma önerir. null: vazgeçildi. */
async function dosyayiOku(yol: string): Promise<IceAktarilan | null> {
	if (uzantiVar(yol, GORUNTU_UZANTILARI)) return metinTani(yol);
	const sonuc = await belgeIceAktar(yol);
	const taranmis = sonuc.taranmisSayfa;
	if (taranmis === 0) return sonuc;
	if (sonuc.paragraf === 0) {
		const okunsun = await confirm(
			`Bu PDF taranmış görüntülerden oluşuyor (${taranmis} sayfa). Metin tanıma ile okunsun mu?`,
			{ title: 'Katip', kind: 'info', okLabel: 'Oku', cancelLabel: 'Vazgeç' }
		);
		return okunsun ? metinTani(yol) : null;
	}
	const dugmeler = { yes: 'Metin tanımayla oku', no: 'Yalnız metni al', cancel: 'Vazgeç' };
	const secim = await message(
		`Bu PDF’in ${taranmis} sayfasında metin bulunamadı (taranmış görüntü olabilir). Bu sayfalar metin tanımayla okunsun mu?`,
		{ title: 'Katip', kind: 'info', buttons: dugmeler }
	);
	if (secim === dugmeler.yes) return metinTani(yol);
	return secim === dugmeler.no ? sonuc : null;
}

/**
 * Word (.docx), InDesign (.icml), PDF, düz metin ya da görüntü dosyasını yeni bir belge olarak
 * içe aktarır; dışa aktarılan her biçim geri alınabilir. Görüntüler ve taranmış PDF sayfaları metin tanıma (OCR) ile okunur.
 * Özgün dosyaya dokunulmaz; kaydederken .kitap olarak kaydedilir.
 */
export async function importDocument(editor: Editor, yol?: string): Promise<void> {
	if (!requireDesktop() || iceAktarmaSuruyor()) return;
	const soru = 'Kaydedilmemiş değişiklikler var. Yine de dosya içe aktarılsın mı?';
	iceAktariliyor = true;
	try {
		if (!(await degisikliklerGitsinMi(soru))) return;
		const secilen =
			yol ?? (await open({ multiple: false, directory: false, filters: ICE_AKTARMA_FILTRELERI }));
		if (!secilen) return;
		const onceki = fileStore.changeCount;
		const sonuc = await dosyayiOku(secilen);
		if (!sonuc) return;
		if (sonuc.paragraf === 0) {
			toastStore.warning(sonuc.not ?? 'Metin bulunamadı.');
			return;
		}
		// Okuma sürerken belge değiştiyse onay yeniden istenir.
		if (fileStore.changeCount !== onceki && !(await degisikliklerGitsinMi(soru))) return;
		taslakAc(editor, sonuc.html, sonuc.ad);
		const ozet = `“${sonuc.ad}” içe aktarıldı (${sonuc.paragraf} paragraf).`;
		if (sonuc.not) toastStore.warning(`${ozet} ${sonuc.not}`);
		else toastStore.success(ozet);
	} catch (err) {
		if (iptalMi(err)) toastStore.info('Metin tanıma durduruldu; belge değişmedi.');
		else toastStore.error('Dosya içe aktarılamadı: ' + errorText(err));
	} finally {
		iceAktariliyor = false;
	}
}

/** Farklı kaydet: her zaman konum sorar. */
export async function saveKitapFileAs(editor: Editor): Promise<boolean> {
	if (!requireDesktop()) return false;
	let path: string | null;
	try {
		path = await save({
			filters: FILTERS,
			defaultPath: fileStore.path ?? `${fileStore.taslakAdi ?? 'Adsız belge'}.kitap`
		});
	} catch (err) {
		toastStore.error('Dosya kaydedilemedi: ' + errorText(err));
		return false;
	}
	if (!path) return false;
	if (!/\.kitap$/i.test(path)) path += '.kitap';
	return writeTo(editor, path);
}

/** Kaydet: dosya yolu biliniyorsa üzerine yazar, yoksa konum sorar. */
export async function saveKitapFile(editor: Editor): Promise<boolean> {
	if (!requireDesktop()) return false;
	return fileStore.path ? writeTo(editor, fileStore.path) : saveKitapFileAs(editor);
}

/** Dışa aktarırken heceleme (yumuşak tire) tercihi; varsayılan açık. */
export function disaAktarmaHecelemesi(): boolean {
	return readStored(HECELEME_ANAHTARI) !== '0';
}

export function disaAktarmaHecelemesiniAyarla(acik: boolean): void {
	writeStored(HECELEME_ANAHTARI, acik ? '1' : '0');
}

type Bicim = Omit<DisaAktarmaParcasi, 'metin'>;

function ayniBicim(a: Bicim, b: Bicim): boolean {
	return (
		!!a.kalin === !!b.kalin &&
		!!a.italik === !!b.italik &&
		!!a.altiCizili === !!b.altiCizili &&
		!!a.ustuCizili === !!b.ustuCizili &&
		!!a.ustSimge === !!b.ustSimge &&
		!!a.altSimge === !!b.altSimge &&
		(a.dil ?? '') === (b.dil ?? '') &&
		a.dipnot === undefined &&
		b.dipnot === undefined
	);
}

function parcaEkle(parcalar: DisaAktarmaParcasi[], metin: string, bicim: Bicim = {}): void {
	if (!metin) return;
	const son = parcalar.at(-1);
	if (son && ayniBicim(son, bicim)) son.metin += metin;
	else parcalar.push({ ...bicim, metin });
}

function satirIciParcalar(dugum: JSONContent, onek: string): DisaAktarmaParcasi[] {
	const parcalar: DisaAktarmaParcasi[] = [];
	parcaEkle(parcalar, onek);
	for (const c of dugum.content ?? []) {
		if (c.type === 'hardBreak') {
			const son = parcalar.at(-1);
			parcaEkle(parcalar, '\n', son && son.dipnot === undefined ? son : {});
			continue;
		}
		if (c.type === 'dipnot') {
			const metin = String(c.attrs?.metin ?? '').trim();
			if (metin) parcalar.push({ metin: '', dipnot: metin });
			continue;
		}
		const isaretler = new Set((c.marks ?? []).map((m) => m.type));
		const yabanci = (c.marks ?? []).find((m) => m.type === 'yabanci');
		parcaEkle(parcalar, c.text ?? '', {
			kalin: isaretler.has('bold'),
			italik: isaretler.has('italic'),
			altiCizili: isaretler.has('underline'),
			ustuCizili: isaretler.has('strike'),
			ustSimge: isaretler.has('superscript'),
			altSimge: isaretler.has('subscript'),
			dil: yabanci ? String(yabanci.attrs?.dil ?? 'und') : undefined
		});
	}
	return parcalar;
}

/**
 * Düzenleyici belgesini dışa aktarma bloklarına çevirir: başlık düzeyi 1 → h1, 2+ → h2;
 * liste öğeleri "• " / "1. " önekli paragraflar olur; alıntı, tablo gibi kapsayıcıların
 * içindeki paragraflar düzleştirilir; görüntüler atlanır.
 */
export function disaAktarmaBloklari(belge: JSONContent): DisaAktarmaBlogu[] {
	const bloklar: DisaAktarmaBlogu[] = [];
	let alinti = 0;
	const gez = (dugum: JSONContent, onek: string, girinti: string): string => {
		const hizalama = dugum.attrs?.textAlign;
		const ortali = hizalama === 'center';
		const hiza = hizalama === 'right' || hizalama === 'justify' ? hizalama : undefined;
		switch (dugum.type) {
			case 'heading':
				bloklar.push({
					tur: (dugum.attrs?.level ?? 1) <= 1 ? 'h1' : 'h2',
					duzey: Number(dugum.attrs?.level ?? 1),
					ortali,
					hiza,
					parcalar: satirIciParcalar(dugum, onek)
				});
				return '';
			case 'paragraph':
			case 'codeBlock':
				bloklar.push({
					tur: 'p',
					ortali,
					hiza,
					alinti: alinti > 0 || undefined,
					parcalar: satirIciParcalar(dugum, onek)
				});
				return '';
			case 'blockquote': {
				alinti++;
				let kalan = onek;
				for (const c of dugum.content ?? []) kalan = gez(c, kalan, girinti);
				alinti--;
				return kalan;
			}
			case 'horizontalRule':
				bloklar.push({ tur: 'p', ortali: true, parcalar: [{ metin: '* * *' }] });
				return onek;
			case 'image':
				return onek;
			case 'bulletList':
			case 'orderedList':
			case 'taskList': {
				const baslangic = Number(dugum.attrs?.start ?? 1);
				(dugum.content ?? []).forEach((oge, i) => {
					const isaret =
						dugum.type === 'orderedList'
							? `${baslangic + i}. `
							: dugum.type === 'taskList'
								? oge.attrs?.checked
									? '☑ '
									: '☐ '
								: '• ';
					// Öğenin yalnızca ilk paragrafı önek alır; iç içe listeler girintilenir.
					let kalan = girinti + isaret;
					for (const c of oge.content ?? []) kalan = gez(c, kalan, girinti + '    ');
				});
				return onek;
			}
			default: {
				let kalan = onek;
				for (const c of dugum.content ?? []) kalan = gez(c, kalan, girinti);
				return kalan;
			}
		}
	};
	gez(belge, '', '');
	return bloklar;
}

/** Word (.docx), InDesign (.icml) ya da düz metin (.txt) olarak dışa aktarır; açık belgeye dokunulmaz. */
export async function exportDocument(editor: Editor): Promise<void> {
	if (!requireDesktop()) return;
	try {
		const ad = fileStore.path ? titleOf(fileStore.path) : (fileStore.taslakAdi ?? 'Adsız belge');
		const onerilen = fileStore.path ? fileStore.path.replace(/\.kitap$/i, '') : ad;
		let yol = await save({ filters: DISA_AKTARMA_FILTRELERI, defaultPath: `${onerilen}.docx` });
		if (!yol) return;
		if (!/\.[^.\\/]+$/.test(yol)) yol += '.docx';
		await belgeDisaAktar(yol, disaAktarmaBloklari(editor.getJSON()), disaAktarmaHecelemesi());
		toastStore.success(`“${fileNameOf(yol)}” dışa aktarıldı.`);
	} catch (err) {
		toastStore.error('Dışa aktarılamadı: ' + errorText(err));
	}
}
