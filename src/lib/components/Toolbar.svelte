<script lang="ts">
	import type { Editor } from '@tiptap/core';
	import type { Component } from 'svelte';
	import AArrowDownIcon from '@lucide/svelte/icons/a-arrow-down';
	import AArrowUpIcon from '@lucide/svelte/icons/a-arrow-up';
	import BoldIcon from '@lucide/svelte/icons/bold';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import Heading1Icon from '@lucide/svelte/icons/heading-1';
	import Heading2Icon from '@lucide/svelte/icons/heading-2';
	import HighlighterIcon from '@lucide/svelte/icons/highlighter';
	import ItalicIcon from '@lucide/svelte/icons/italic';
	import LanguagesIcon from '@lucide/svelte/icons/languages';
	import ListIcon from '@lucide/svelte/icons/list';
	import LoaderCircleIcon from '@lucide/svelte/icons/loader-circle';
	import MessageSquarePlusIcon from '@lucide/svelte/icons/message-square-plus';
	import PauseIcon from '@lucide/svelte/icons/pause';
	import PlayIcon from '@lucide/svelte/icons/play';
	import ScanSearchIcon from '@lucide/svelte/icons/scan-search';
	import SparklesIcon from '@lucide/svelte/icons/sparkles';
	import StrikethroughIcon from '@lucide/svelte/icons/strikethrough';
	import SuperscriptIcon from '@lucide/svelte/icons/superscript';
	import TextAlignCenterIcon from '@lucide/svelte/icons/text-align-center';
	import TextAlignEndIcon from '@lucide/svelte/icons/text-align-end';
	import TextAlignStartIcon from '@lucide/svelte/icons/text-align-start';
	import UnderlineIcon from '@lucide/svelte/icons/underline';
	import XIcon from '@lucide/svelte/icons/x';
	import type { ImprovementMode } from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import { Separator } from '$lib/components/ui/separator';
	import {
		cancelActiveImprovement,
		collectParagraphs,
		requestImprovement,
		scanParagraph,
		withAiTask,
		type ParagraphRef
	} from '$lib/editor/aiReviewService';
	import { addCommentFromSelection } from '$lib/editor/commentMark';
	import { dipnotEkle } from '$lib/editor/dipnot';
	import { YABANCI_DILLER, yabanciIsaretle, yabanciKaldir } from '$lib/editor/yabanci';
	import { aiStore, type LLMState } from '$lib/stores/aiStore.svelte';
	import { MAX_FONT_SIZE, MIN_FONT_SIZE, settingsStore } from '$lib/stores/settingsStore.svelte';
	import { toastStore } from '$lib/stores/toastStore.svelte';
	import TooltipButton from './TooltipButton.svelte';

	interface Props {
		editor: Editor;
		llmState?: LLMState;
	}

	let { editor, llmState = 'off' }: Props = $props();

	const modes: { id: ImprovementMode; label: string; hint: string }[] = [
		{ id: 'fix', label: 'Düzelt', hint: 'Yazım ve anlatım hatalarını giderir' },
		{ id: 'shorten', label: 'Kısalt', hint: 'Anlamı koruyarak kısaltır' },
		{ id: 'flow', label: 'Akıcılaştır', hint: 'Cümle akışını iyileştirir' },
		{ id: 'formal', label: 'Resmileştir', hint: 'Resmî bir üsluba çevirir' }
	];

	let selectedMode = $state<ImprovementMode>('fix');
	let selectedModeLabel = $derived(modes.find((m) => m.id === selectedMode)?.label ?? 'Düzelt');

	let aiReady = $derived(llmState === 'ready');
	let aiDisabledReason = $derived(
		llmState === 'loading'
			? 'AI sunucusu yükleniyor...'
			: llmState === 'off'
				? 'AI sunucusu kapalı — Ayarlardan başlatın'
				: ''
	);

	// --- Toplu tarama durumu ---
	type ScanState = 'idle' | 'running' | 'paused';
	let scanState = $state<ScanState>('idle');
	let scanProgress = $state({ current: 0, total: 0, found: 0 });
	let scanQueue: ParagraphRef[] = [];
	let pauseRequested = $state(false);
	let scanCancelled = false;

	let scanning = $derived(scanState !== 'idle');
	/** Tekil (taramadan bağımsız) bir AI isteği sürüyor. */
	let improving = $derived(aiStore.processing && scanState !== 'running');
	let aiBusy = $derived(aiStore.processing || scanning);

	type FormatAction = {
		label: string;
		shortcut: string;
		tip?: string;
		icon: Component;
		run: () => void;
		isActive: () => boolean;
	};

	const formatGroups: FormatAction[][] = [
		[
			{
				label: 'Kalın',
				shortcut: 'Ctrl+B',
				tip: 'Markdown: **metin**',
				icon: BoldIcon,
				run: () => editor.chain().focus().toggleBold().run(),
				isActive: () => editor.isActive('bold')
			},
			{
				label: 'İtalik',
				shortcut: 'Ctrl+I',
				tip: 'Markdown: *metin*',
				icon: ItalicIcon,
				run: () => editor.chain().focus().toggleItalic().run(),
				isActive: () => editor.isActive('italic')
			},
			{
				label: 'Altı Çizili',
				shortcut: 'Ctrl+U',
				icon: UnderlineIcon,
				run: () => editor.chain().focus().toggleUnderline().run(),
				isActive: () => editor.isActive('underline')
			},
			{
				label: 'Üstü Çizili',
				shortcut: 'Ctrl+Shift+X',
				tip: 'Markdown: ~~metin~~',
				icon: StrikethroughIcon,
				run: () => editor.chain().focus().toggleStrike().run(),
				isActive: () => editor.isActive('strike')
			},
			{
				label: 'Vurgulu',
				shortcut: 'Ctrl+Shift+H',
				tip: 'Markdown: ==metin==',
				icon: HighlighterIcon,
				run: () => editor.chain().focus().toggleHighlight().run(),
				isActive: () => editor.isActive('highlight')
			}
		],
		[
			{
				label: 'Sola Hizala',
				shortcut: 'Ctrl+Shift+L',
				icon: TextAlignStartIcon,
				run: () => editor.chain().focus().setTextAlign('left').run(),
				isActive: () => editor.isActive({ textAlign: 'left' })
			},
			{
				label: 'Ortala',
				shortcut: 'Ctrl+Shift+E',
				icon: TextAlignCenterIcon,
				run: () => editor.chain().focus().setTextAlign('center').run(),
				isActive: () => editor.isActive({ textAlign: 'center' })
			},
			{
				label: 'Sağa Hizala',
				shortcut: 'Ctrl+Shift+R',
				icon: TextAlignEndIcon,
				run: () => editor.chain().focus().setTextAlign('right').run(),
				isActive: () => editor.isActive({ textAlign: 'right' })
			}
		],
		[
			{
				label: 'Başlık 1',
				shortcut: 'Ctrl+Alt+1',
				tip: 'Satır başında: # + boşluk',
				icon: Heading1Icon,
				run: () => editor.chain().focus().toggleHeading({ level: 1 }).run(),
				isActive: () => editor.isActive('heading', { level: 1 })
			},
			{
				label: 'Başlık 2',
				shortcut: 'Ctrl+Alt+2',
				tip: 'Satır başında: ## + boşluk',
				icon: Heading2Icon,
				run: () => editor.chain().focus().toggleHeading({ level: 2 }).run(),
				isActive: () => editor.isActive('heading', { level: 2 })
			}
		],
		[
			{
				label: 'Madde Listesi',
				shortcut: 'Ctrl+Shift+8',
				tip: 'Satır başında: - + boşluk',
				icon: ListIcon,
				run: () => editor.chain().focus().toggleBulletList().run(),
				isActive: () => editor.isActive('bulletList')
			},
			{
				label: 'Yorum Ekle',
				shortcut: 'Ctrl+Alt+C',
				tip: 'Önce yorumlanacak metni seçin',
				icon: MessageSquarePlusIcon,
				run: () => {
					if (!addCommentFromSelection(editor)) {
						toastStore.info('Yorum eklemek için önce metin seçin.');
					}
				},
				isActive: () => editor.isActive('comment')
			},
			{
				label: 'Dipnot Ekle',
				shortcut: 'Ctrl+Alt+F',
				tip: 'Metni sayfanın altındaki listede yazılır',
				icon: SuperscriptIcon,
				run: () => {
					if (!dipnotEkle(editor)) toastStore.info('Dipnot için imleci bir paragrafa koyun.');
				},
				isActive: () => false
			}
		]
	];

	let yabanciDil = $derived.by(() => {
		void aiStore.editorTick;
		return editor.isActive('yabanci') ? String(editor.getAttributes('yabanci').dil ?? 'und') : null;
	});

	function yabanciSec(kod: string) {
		if (!yabanciIsaretle(editor, kod)) toastStore.info('Önce yabancı dildeki sözü seçin.');
	}

	/** editorTick'e bağlanarak her editör işleminde yeniden değerlendirilir. */
	function isActive(action: FormatAction): boolean {
		void aiStore.editorTick;
		return action.isActive();
	}

	function handleAIImprove() {
		if (!aiReady || aiBusy) return;
		requestImprovement(editor, { scope: 'paragraph', mode: selectedMode, llmState });
	}

	function handleAISelection() {
		if (!aiReady || aiBusy) return;
		requestImprovement(editor, { scope: 'selection', mode: selectedMode, llmState });
	}

	function finishScan() {
		const { total, found } = scanProgress;
		scanState = 'idle';
		scanQueue = [];
		toastStore.success(`${total} paragraftan ${found}'ünde öneri bulundu.`);
	}

	async function runScan() {
		scanState = 'running';
		pauseRequested = false;
		scanCancelled = false;

		await withAiTask(async () => {
			while (scanQueue.length > 0) {
				if (scanCancelled || pauseRequested) break;
				const para = scanQueue.shift()!;
				scanProgress.current++;
				try {
					if (await scanParagraph(editor, para, selectedMode)) scanProgress.found++;
				} catch (err) {
					if (!scanCancelled) console.error('Toplu tarama hatası (paragraf atlandı):', err);
				}
			}
		});

		if (scanCancelled) {
			scanProgress.total = scanProgress.current;
			finishScan();
		} else if (pauseRequested && scanQueue.length > 0) {
			scanState = 'paused';
			toastStore.info(`Tarama duraklatıldı (${scanProgress.current}/${scanProgress.total}).`);
		} else {
			finishScan();
		}
	}

	function handleBulkScan() {
		if (!aiReady || aiBusy) return;

		const paragraphs = collectParagraphs(editor, 10);
		if (paragraphs.length === 0) {
			toastStore.warning('Taranacak paragraf bulunamadı.');
			return;
		}

		scanQueue = paragraphs;
		scanProgress = { current: 0, total: paragraphs.length, found: 0 };
		runScan();
	}

	function toggleScanPause() {
		if (scanState === 'running') {
			// Süren paragraf bittikten sonra durur.
			pauseRequested = true;
		} else if (scanState === 'paused' && aiReady && !aiStore.processing) {
			runScan();
		}
	}

	function handleCancel() {
		if (scanState === 'paused') {
			scanProgress.total = scanProgress.current;
			finishScan();
			return;
		}
		if (scanState === 'running') scanCancelled = true;
		cancelActiveImprovement();
	}

	let pausePending = $derived(scanState === 'running' && pauseRequested);
</script>

<div
	class="bg-background flex shrink-0 flex-wrap items-center gap-1 border-b px-3 py-1.5"
	role="toolbar"
	aria-label="Biçimlendirme ve AI araçları"
>
	<div class="bg-muted/60 flex items-center gap-0.5 rounded-md border p-0.5">
		<TooltipButton
			label="Metni Küçült"
			size="icon-xs"
			disabled={settingsStore.fontSize <= MIN_FONT_SIZE}
			onclick={() => settingsStore.setFontSize(settingsStore.fontSize - 1)}
		>
			<AArrowDownIcon />
		</TooltipButton>
		<span class="w-6 text-center font-mono text-xs tabular-nums">{settingsStore.fontSize}</span>
		<TooltipButton
			label="Metni Büyüt"
			size="icon-xs"
			disabled={settingsStore.fontSize >= MAX_FONT_SIZE}
			onclick={() => settingsStore.setFontSize(settingsStore.fontSize + 1)}
		>
			<AArrowUpIcon />
		</TooltipButton>
	</div>

	{#each formatGroups as group, i (i)}
		<Separator orientation="vertical" class="mx-1 h-4! self-center!" />
		{#each group as action (action.label)}
			{@const active = isActive(action)}
			<TooltipButton
				label={action.label}
				shortcut={action.shortcut}
				tip={action.tip}
				{active}
				class={active ? 'bg-accent text-accent-foreground' : 'text-muted-foreground'}
				onclick={action.run}
			>
				<action.icon />
			</TooltipButton>
		{/each}
	{/each}

	<DropdownMenu.Root>
		<DropdownMenu.Trigger>
			{#snippet child({ props })}
				<Button
					{...props}
					variant="ghost"
					size="icon-sm"
					class={yabanciDil ? 'bg-accent text-accent-foreground' : 'text-muted-foreground'}
					title="Yabancı dildeki söz (yazım denetimi atlar, italik dizilir)"
					aria-label="Yabancı dildeki söz"
				>
					<LanguagesIcon />
				</Button>
			{/snippet}
		</DropdownMenu.Trigger>
		<DropdownMenu.Content class="w-52">
			<DropdownMenu.Group>
				<DropdownMenu.Label>Seçili söz hangi dilde?</DropdownMenu.Label>
				{#each YABANCI_DILLER as d (d.kod)}
					<DropdownMenu.CheckboxItem
						checked={yabanciDil === d.kod}
						closeOnSelect
						onSelect={() => yabanciSec(d.kod)}
					>
						{d.ad}
					</DropdownMenu.CheckboxItem>
				{/each}
			</DropdownMenu.Group>
			{#if yabanciDil}
				<DropdownMenu.Separator />
				<DropdownMenu.Item onSelect={() => yabanciKaldir(editor)}>İşareti kaldır</DropdownMenu.Item>
			{/if}
		</DropdownMenu.Content>
	</DropdownMenu.Root>

	<Separator orientation="vertical" class="mx-2 h-5! self-center!" />

	<DropdownMenu.Root>
		<DropdownMenu.Trigger>
			{#snippet child({ props })}
				<Button {...props} variant="outline" size="sm" class="text-xs" aria-label="AI modu">
					{selectedModeLabel}
					<ChevronDownIcon class="text-muted-foreground" />
				</Button>
			{/snippet}
		</DropdownMenu.Trigger>
		<DropdownMenu.Content class="w-60">
			<DropdownMenu.Group>
				<DropdownMenu.Label>AI modu</DropdownMenu.Label>
				<DropdownMenu.RadioGroup
					bind:value={() => selectedMode, (v) => (selectedMode = v as ImprovementMode)}
				>
					{#each modes as mode (mode.id)}
						<DropdownMenu.RadioItem value={mode.id} closeOnSelect>
							<div class="flex flex-col">
								<span>{mode.label}</span>
								<span class="text-muted-foreground text-xs">{mode.hint}</span>
							</div>
						</DropdownMenu.RadioItem>
					{/each}
				</DropdownMenu.RadioGroup>
			</DropdownMenu.Group>
		</DropdownMenu.Content>
	</DropdownMenu.Root>

	<TooltipButton
		label={aiDisabledReason ||
			`İmlecin bulunduğu paragrafı ${selectedModeLabel} modunda iyileştir`}
		shortcut={aiDisabledReason ? undefined : 'Ctrl+Shift+I'}
		variant="default"
		size="sm"
		class="px-3"
		disabled={!aiReady || aiBusy}
		onclick={handleAIImprove}
	>
		{#if improving}
			<LoaderCircleIcon class="animate-spin" />
			<span>Analiz ediliyor...</span>
		{:else}
			<SparklesIcon />
			<span>AI İyileştir</span>
		{/if}
	</TooltipButton>

	<TooltipButton
		label={aiDisabledReason || 'Seçili metni AI ile iyileştir'}
		variant="outline"
		size="sm"
		class="text-xs"
		disabled={!aiReady || aiBusy}
		onclick={handleAISelection}
	>
		Seçimi İyileştir
	</TooltipButton>

	<TooltipButton
		label={aiDisabledReason || 'Belgedeki tüm paragrafları sırayla tarayın'}
		variant="outline"
		size="sm"
		class="text-xs"
		disabled={!aiReady || aiBusy}
		onclick={handleBulkScan}
	>
		{#if scanning}
			<LoaderCircleIcon class={scanState === 'running' ? 'animate-spin' : ''} />
			<span class="tabular-nums">{scanProgress.current} / {scanProgress.total}</span>
		{:else}
			<ScanSearchIcon />
			<span>Tümünü Tara</span>
		{/if}
	</TooltipButton>

	{#if scanning}
		<Button
			variant="outline"
			size="sm"
			class="text-xs"
			disabled={pausePending || (scanState === 'paused' && !aiReady)}
			onclick={toggleScanPause}
		>
			{#if scanState === 'paused'}
				<PlayIcon /> Devam
			{:else if pausePending}
				<LoaderCircleIcon class="animate-spin" /> Duraklatılıyor...
			{:else}
				<PauseIcon /> Durdur
			{/if}
		</Button>
	{/if}

	{#if aiStore.processing || scanning}
		<Button variant="destructive" size="sm" class="text-xs" onclick={handleCancel}>
			<XIcon /> İptal
		</Button>
	{/if}
</div>
