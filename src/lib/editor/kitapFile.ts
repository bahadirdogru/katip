// .kitap paketlerini açma / kaydetme (Tauri dialog eklentisi + load_kitap / save_kitap).
import type { Editor } from '@tiptap/core';
import { EditorState } from '@tiptap/pm/state';
import { confirm, open, save } from '@tauri-apps/plugin-dialog';
import { loadKitap, saveKitap, type KitapDocument } from '$lib/api';
import { commentStore } from '$lib/stores/commentStore.svelte';
import { documentStore } from '$lib/stores/documentStore.svelte';
import { fileStore, titleOf } from '$lib/stores/fileStore.svelte';
import { reviewStore } from '$lib/stores/reviewStore.svelte';
import { settingsStore } from '$lib/stores/settingsStore.svelte';
import { errorText, toastStore } from '$lib/stores/toastStore.svelte';
import { versionHistoryStore } from '$lib/stores/versionHistoryStore.svelte';
import { clearReviewDecorations } from './diffDecorations';
import { ORNEK_ADI, ornekHtml } from './ornek';

const FILTERS = [{ name: 'Katip Belgesi', extensions: ['kitap'] }];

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

/** Aç: kaydedilmemiş değişiklik varsa onay ister. */
export async function openKitapFile(editor: Editor): Promise<void> {
	if (!requireDesktop()) return;
	try {
		if (fileStore.dirty) {
			const proceed = await confirm(
				'Kaydedilmemiş değişiklikler var. Yine de başka bir dosya açılsın mı?',
				{ title: 'Katip', kind: 'warning', okLabel: 'Aç', cancelLabel: 'Vazgeç' }
			);
			if (!proceed) return;
		}
		const path = await open({ multiple: false, directory: false, filters: FILTERS });
		if (!path) return;
		const doc = await loadKitap(path);
		applyDocument(editor, path, doc);
		toastStore.success(`"${fileStore.fileName}" açıldı.`);
	} catch (err) {
		toastStore.error('Dosya açılamadı: ' + errorText(err));
	}
}

/** Örnek metni (Pembe İncili Kaftan) kaydedilmemiş yeni bir belge olarak açar. */
export async function openSample(editor: Editor): Promise<void> {
	if (fileStore.dirty) {
		const soru = 'Kaydedilmemiş değişiklikler var. Yine de örnek metin açılsın mı?';
		const proceed = isTauri()
			? await confirm(soru, { title: 'Katip', kind: 'warning', okLabel: 'Aç', cancelLabel: 'Vazgeç' })
			: window.confirm(soru);
		if (!proceed) return;
	}
	setFreshContent(editor, ornekHtml());
	documentStore.setPlotSummary('');
	commentStore.load([]);
	versionHistoryStore.loadRevisions([]);
	fileStore.yeniTaslak(ORNEK_ADI);
	toastStore.success(`Örnek metin açıldı: Ömer Seyfettin, “${ORNEK_ADI}”.`);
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
