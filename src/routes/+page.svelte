<script lang="ts">
	import { onMount } from 'svelte';
	import BulDegistir from '$lib/components/BulDegistir.svelte';
	import Dipnotlar from '$lib/components/Dipnotlar.svelte';
	import { aramaStore } from '$lib/stores/aramaStore.svelte';
	import { guncellemeStore } from '$lib/stores/guncellemeStore.svelte';
	import type { Editor as TipTapEditor } from '@tiptap/core';
	import { ModeWatcher } from 'mode-watcher';
	import {
		checkSetupStatus,
		getConfig,
		getLlmStatus,
		getSystemMonitor,
		startLlmServer,
		type SetupStatus,
		type SystemMonitor
	} from '$lib/api';
	import AppFooter from '$lib/components/AppFooter.svelte';
	import AppHeader, { type RightPanelTab } from '$lib/components/AppHeader.svelte';
	import CommentPanel from '$lib/components/CommentPanel.svelte';
	import { izlemeyiEsitle } from '$lib/components/dil/islemler';
	import DilPanel from '$lib/components/DilPanel.svelte';
	import Editor from '$lib/components/Editor.svelte';
	import ReviewPanel from '$lib/components/ReviewPanel.svelte';
	import SettingsDialog from '$lib/components/SettingsDialog.svelte';
	import IlkKurulum from '$lib/components/IlkKurulum.svelte';
	import OcrIlerleme from '$lib/components/OcrIlerleme.svelte';
	import StreamPreview from '$lib/components/StreamPreview.svelte';
	import SummaryPanel from '$lib/components/SummaryPanel.svelte';
	import Toolbar from '$lib/components/Toolbar.svelte';
	import { Toaster } from '$lib/components/ui/sonner';
	import * as Tabs from '$lib/components/ui/tabs';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import {
		acceptReview,
		decideDiffItem,
		rejectReview,
		requestImprovement,
		scrollToReview
	} from '$lib/editor/aiReviewService';
	import { imlecHedefi } from '$lib/editor/kelime';
	import {
		iceAktarilabilir,
		importDocument,
		openKitapFile,
		saveKitapFile,
		saveKitapFileAs
	} from '$lib/editor/kitapFile';
	import { aiStore, type LLMState } from '$lib/stores/aiStore.svelte';
	import { dilStore } from '$lib/stores/dilStore.svelte';
	import { fileStore } from '$lib/stores/fileStore.svelte';
	import { ilkKurulumStore } from '$lib/stores/ilkKurulumStore.svelte';
	import { reviewStore } from '$lib/stores/reviewStore.svelte';
	import { settingsStore } from '$lib/stores/settingsStore.svelte';

	let editor = $state.raw<TipTapEditor | null>(null);

	let activePanel = $state<RightPanelTab>('reviews');
	let showSettings = $state(false);

	/** null: henüz bilinmiyor ya da arka uç erişilemez (ör. tarayıcıda çalışırken). */
	let setupInfo = $state<SetupStatus | null>(null);
	let loading = $state(true);

	let llmState = $state<LLMState>('off');
	let systemMonitor = $state<SystemMonitor | null>(null);
	let autoStartAttempted = false;

	// Sohbet modeli (LLM) ilk açılışta kurulmaz; kurulu değilse başlıkta not gösterilir.
	let llmKurulu = $derived(setupInfo === null || setupInfo.status === 'ready');

	async function pollSystemMonitor() {
		try {
			systemMonitor = await getSystemMonitor();
		} catch {
			systemMonitor = null;
		}
	}

	async function pollLLMStatus() {
		try {
			const status = await getLlmStatus();
			llmState = status.healthy ? 'ready' : status.running ? 'loading' : 'off';
		} catch {
			llmState = 'off';
		}
	}

	async function tryAutoStartLLM() {
		if (autoStartAttempted) return;
		autoStartAttempted = true;
		try {
			const setup = await checkSetupStatus();
			if (setup.status !== 'ready') return;
			const cfg = await getConfig();
			if (cfg.autoStartLLM === false) return;
			const status = await getLlmStatus();
			if (status.healthy || status.running) return;
			await startLlmServer();
			llmState = 'loading';
		} catch {
			/* kullanıcı ayarlardan başlatabilir */
		}
	}

	onMount(() => {
		(async () => {
			try {
				setupInfo = await checkSetupStatus();
			} catch (e) {
				// Tauri dışında (tarayıcı) ya da arka uç hatasında editör yine de açılır.
				console.error('Setup durumu kontrol edilemedi:', e);
				setupInfo = null;
			}
			loading = false;

			if (setupInfo?.status === 'ready') tryAutoStartLLM();
		})();

		guncellemeStore.acilistaDenetle();
		void ilkKurulumStore.acilis();
		pollLLMStatus();
		pollSystemMonitor();
		const statusTimer = setInterval(pollLLMStatus, 5000);
		const monitorTimer = setInterval(pollSystemMonitor, 3000);

		// Kaydedilmemiş değişiklik varken pencere kapatılırsa onay iste.
		let unlistenClose: (() => void) | null = null;
		let unlistenDrop: (() => void) | null = null;
		let disposed = false;
		// Pencereye bırakılan Word, InDesign, PDF, metin ya da görüntü dosyası içe aktarılır.
		(async () => {
			try {
				const { getCurrentWebview } = await import('@tauri-apps/api/webview');
				const off = await getCurrentWebview().onDragDropEvent((event) => {
					if (event.payload.type !== 'drop' || !editor) return;
					const yol = event.payload.paths.find(iceAktarilabilir);
					if (yol) void importDocument(editor, yol);
				});
				if (disposed) off();
				else unlistenDrop = off;
			} catch {
				/* Tauri dışında (tarayıcı) sürükle-bırak olayı yok */
			}
		})();
		(async () => {
			try {
				const { getCurrentWindow } = await import('@tauri-apps/api/window');
				const { confirm } = await import('$lib/api/kopru');
				const off = await getCurrentWindow().onCloseRequested(async (event) => {
					if (!fileStore.dirty) return;
					const leave = await confirm(
						'Kaydedilmemiş değişiklikler var. Kaydetmeden çıkılsın mı?',
						{ title: 'Katip', kind: 'warning', okLabel: 'Çık', cancelLabel: 'Vazgeç' }
					);
					if (!leave) event.preventDefault();
				});
				if (disposed) off();
				else unlistenClose = off;
			} catch {
				/* Tauri dışında (tarayıcı) pencere olayı yok */
			}
		})();

		return () => {
			disposed = true;
			unlistenClose?.();
			unlistenDrop?.();
			clearInterval(statusTimer);
			clearInterval(monitorTimer);
		};
	});

	function handleAccept(reviewId: string) {
		if (editor) acceptReview(editor, reviewId);
	}

	function handleReject(reviewId: string) {
		if (editor) rejectReview(editor, reviewId);
	}

	function handleAcceptDiff(reviewId: string, diffIndex: number) {
		if (editor) decideDiffItem(editor, reviewId, diffIndex, true);
	}

	function handleRejectDiff(reviewId: string, diffIndex: number) {
		if (editor) decideDiffItem(editor, reviewId, diffIndex, false);
	}

	/**
	 * Dil panelini "Kelime" sekmesinde açar. Kelime verilirse ona bakar; verilmezse
	 * arama kutusuna odaklanır.
	 */
	function openDilPanel(word?: string, multiWord?: boolean) {
		activePanel = 'dil';
		dilStore.sekme = 'kelime';
		if (word) {
			// İmleç izleme aynı kelime için ikinci bir arama başlatmasın.
			if (editor) izlemeyiEsitle(editor);
			void dilStore.ara(word, { cokSozcuklu: multiWord });
		} else {
			dilStore.odakIstegi = true;
		}
	}

	// --- Klavye kısayolları (capture: editörün kendi kısayollarından önce) ---
	function overlayOpen(): boolean {
		return !!document.querySelector('[role="dialog"], [role="menu"], [role="listbox"]');
	}

	function handleKeydown(e: KeyboardEvent) {
		if (!editor) return;
		const ctrl = e.ctrlKey || e.metaKey;
		const handled = () => {
			e.preventDefault();
			e.stopPropagation();
		};

		// F7: Dil panelini imlecin altındaki kelimeyle aç (Word'deki yazım/eş anlamlılar tuşu).
		if (e.key === 'F7' && !ctrl && !e.altKey && !e.shiftKey) {
			if (showSettings || overlayOpen()) return;
			handled();
			const target = imlecHedefi(editor.state);
			openDilPanel(target?.metin, target?.cokSozcuklu);
			return;
		}

		// AltGr (Ctrl+Alt) birleşimleri karakter girişidir; dokunma.
		if (ctrl && !e.altKey) {
			if (e.code === 'KeyS') {
				handled();
				if (e.shiftKey) saveKitapFileAs(editor);
				else saveKitapFile(editor);
				return;
			}
			if ((e.code === 'KeyF' || e.code === 'KeyH') && !e.shiftKey) {
				if (showSettings) return;
				handled();
				aramaStore.ac(e.code === 'KeyH');
				return;
			}
			if (e.code === 'KeyO' && !e.shiftKey) {
				handled();
				openKitapFile(editor);
				return;
			}
			if (e.code === 'KeyI' && e.shiftKey) {
				handled();
				requestImprovement(editor, { scope: 'paragraph', mode: aiStore.mode, llmState });
				return;
			}
			if (e.shiftKey && (e.code === 'BracketRight' || e.key === ']' || e.key === '}')) {
				handled();
				const next = reviewStore.nextPending;
				if (next) scrollToReview(editor, next.id);
				return;
			}
			if (e.shiftKey && (e.code === 'BracketLeft' || e.key === '[' || e.key === '{')) {
				handled();
				const prev = reviewStore.prevPending;
				if (prev) scrollToReview(editor, prev.id);
				return;
			}
		}

		// Onay/ret kısayolları: açık menü/diyalog ya da form alanı varken devreye girmez.
		const isAccept = ctrl && !e.altKey && !e.shiftKey && e.key === 'Enter';
		const isReject = !ctrl && !e.altKey && !e.shiftKey && e.key === 'Escape';
		if (!isAccept && !isReject) return;
		if (showSettings || overlayOpen()) return;
		if (e.target instanceof Element && e.target.closest('input, textarea, select')) return;

		const active = reviewStore.activeOpenReview;
		if (!active) return;
		handled();
		if (isAccept) handleAccept(active.id);
		else handleReject(active.id);
	}
</script>

<svelte:window onkeydowncapture={handleKeydown} />

<ModeWatcher modeStorageKey="katip-theme" defaultMode="light" track={false} />
<Toaster position="bottom-center" richColors closeButton />
<IlkKurulum />
<OcrIlerleme />

<Tooltip.Provider delayDuration={400}>
	{#if loading}
		<div class="bg-background flex h-screen w-screen items-center justify-center">
			<div class="text-muted-foreground text-sm">Yükleniyor...</div>
		</div>
	{:else}
		<Tabs.Root
			bind:value={() => activePanel, (v) => (activePanel = v as RightPanelTab)}
			class="flex h-screen w-screen flex-col gap-0"
		>
			<AppHeader
				{editor}
				{llmState}
				{llmKurulu}
				{activePanel}
				onClosePanel={() => (activePanel = "closed")}
				onOpenSettings={() => (showSettings = true)}
			/>

			{#if editor}
				<Toolbar {editor} {llmState} />
			{/if}

			<div class="flex min-h-0 flex-1 overflow-hidden">
				<div class="relative flex min-w-0 flex-1 flex-col">
					{#if editor}
						<BulDegistir {editor} />
					{/if}
					<main
						class="bg-background min-h-0 flex-1 overflow-y-auto"
						style="font-size: {settingsStore.fontSize}px; font-family: {settingsStore.fontFamily};"
					>
						<div class="editor-root mx-auto min-h-full max-w-3xl px-20 py-8">
							<Editor
								onReady={(e) => (editor = e)}
								{llmState}
								onLookup={(word) => openDilPanel(word)}
							/>
							{#if editor}
								<Dipnotlar {editor} />
							{/if}
						</div>
					</main>
					<StreamPreview />
				</div>

				{#if editor && activePanel !== 'closed'}
					<!-- Dil paneli tablolar (çekim) ve uzun tanımlar için daha geniştir. -->
					<aside
						class="bg-background flex shrink-0 flex-col overflow-hidden border-l {activePanel === 'dil'
							? 'w-96'
							: 'w-72'}"
					>
						<Tabs.Content value="reviews" class="min-h-0">
							<ReviewPanel
								{editor}
								onAccept={handleAccept}
								onReject={handleReject}
								onAcceptDiff={handleAcceptDiff}
								onRejectDiff={handleRejectDiff}
								onOpenSettings={() => (showSettings = true)}
							/>
						</Tabs.Content>
						<Tabs.Content value="comments" class="min-h-0">
							<CommentPanel {editor} />
						</Tabs.Content>
						<Tabs.Content value="summary" class="min-h-0">
							<SummaryPanel {editor} {llmState} />
						</Tabs.Content>
						<Tabs.Content value="dil" class="min-h-0">
							{#if activePanel === 'dil'}
								<DilPanel {editor} />
							{/if}
						</Tabs.Content>
					</aside>
				{/if}
			</div>

			<AppFooter {editor} {systemMonitor} />
		</Tabs.Root>

		<SettingsDialog open={showSettings} onClose={() => (showSettings = false)} />
	{/if}
</Tooltip.Provider>
