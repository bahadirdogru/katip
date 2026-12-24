<script lang="ts" module>
	export type RightPanelTab = 'reviews' | 'comments' | 'summary' | 'dil' | 'closed';
</script>

<script lang="ts">
	import type { Editor } from '@tiptap/core';
	import BookOpenIcon from '@lucide/svelte/icons/book-open';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import FileInputIcon from '@lucide/svelte/icons/file-input';
	import FileOutputIcon from '@lucide/svelte/icons/file-output';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import FolderOpenIcon from '@lucide/svelte/icons/folder-open';
	import MoonIcon from '@lucide/svelte/icons/moon';
	import SaveAllIcon from '@lucide/svelte/icons/save-all';
	import SaveIcon from '@lucide/svelte/icons/save';
	import SettingsIcon from '@lucide/svelte/icons/settings';
	import SunIcon from '@lucide/svelte/icons/sun';
	import { mode, toggleMode } from 'mode-watcher';
	import { Button } from '$lib/components/ui/button';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import * as Tabs from '$lib/components/ui/tabs';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import {
		disaAktarmaHecelemesi,
		disaAktarmaHecelemesiniAyarla,
		exportDocument,
		importDocument,
		openKitapFile,
		openSample,
		saveKitapFile,
		saveKitapFileAs
	} from '$lib/editor/kitapFile';
	import type { LLMState } from '$lib/stores/aiStore.svelte';
	import { commentStore } from '$lib/stores/commentStore.svelte';
	import { DIL_KISAYOLU } from '$lib/stores/dilStore.svelte';
	import { fileStore } from '$lib/stores/fileStore.svelte';
	import { reviewStore } from '$lib/stores/reviewStore.svelte';
	import TooltipButton from './TooltipButton.svelte';

	interface Props {
		editor: Editor | null;
		llmState: LLMState;
		/** Sohbet modeli ve llama-server kurulu mu */
		llmKurulu: boolean;
		/** Tabs.Root üst bileşendedir; burada yalnızca "etkin sekmeye tıkla = kapat" ele alınır. */
		activePanel: RightPanelTab;
		onClosePanel: () => void;
		onOpenSettings: () => void;
	}

	let { editor, llmState, llmKurulu, activePanel, onClosePanel, onOpenSettings }: Props =
		$props();

	let hecele = $state(disaAktarmaHecelemesi());

	let dark = $derived(mode.current === 'dark');
	let reviewCount = $derived(reviewStore.reviews.length);
	let commentCount = $derived(commentStore.openThreads.length);

	let statusLabel = $derived(
		llmState === 'ready' ? 'AI Hazır' : llmState === 'loading' ? 'Yükleniyor' : 'AI Kapalı'
	);
	let statusHint = $derived(
		llmState === 'ready'
			? 'AI Sunucusu hazır'
			: llmState === 'loading'
				? 'AI Sunucusu yükleniyor...'
				: !llmKurulu
					? 'Sohbet modeli kurulu değil — Ayarlar › Model Merkezi’nden kurabilirsiniz'
					: 'AI Sunucusu kapalı — Ayarlardan başlatın'
	);
	let statusDot = $derived(
		llmState === 'ready' ? 'bg-success' : llmState === 'loading' ? 'bg-warning' : 'bg-destructive'
	);

	const tabClass = 'px-2.5 text-xs';

	// Etkin sekmeye yeniden tıklamak paneli kapatır. Fare ile tıklamada sekme, click'ten önce
	// (odaklanınca) etkinleştiği için durum pointerdown anında okunur; kapatma, Tabs kendi
	// click işleyicisini bitirdikten sonra yapılır.
	let panelAtPointerDown: RightPanelTab | null = null;

	function tabEvents(tab: RightPanelTab) {
		return {
			onpointerdown: () => {
				panelAtPointerDown = activePanel;
			},
			onclick: (e: MouseEvent) => {
				const wasActive = (e.detail > 0 ? panelAtPointerDown : activePanel) === tab;
				panelAtPointerDown = null;
				if (wasActive) setTimeout(onClosePanel);
			}
		};
	}
</script>

<header
	class="bg-background flex shrink-0 items-center justify-between gap-3 border-b px-4 py-1.5"
	data-tauri-drag-region
>
	<div class="flex min-w-0 items-center gap-2">
		<h1 class="text-sm font-semibold tracking-tight">Katip</h1>

		<DropdownMenu.Root>
			<DropdownMenu.Trigger>
				{#snippet child({ props })}
					<Button {...props} variant="ghost" size="xs" class="text-muted-foreground">
						Dosya
						<ChevronDownIcon />
					</Button>
				{/snippet}
			</DropdownMenu.Trigger>
			<DropdownMenu.Content class="w-56">
				<DropdownMenu.Item disabled={!editor} onSelect={() => editor && openKitapFile(editor)}>
					<FolderOpenIcon /> Aç...
					<DropdownMenu.Shortcut>Ctrl+O</DropdownMenu.Shortcut>
				</DropdownMenu.Item>
				<DropdownMenu.Item disabled={!editor} onSelect={() => editor && importDocument(editor)}>
					<FileInputIcon /> İçe aktar (Word, InDesign, PDF, metin, görüntü)...
				</DropdownMenu.Item>
				<DropdownMenu.Item disabled={!editor} onSelect={() => editor && openSample(editor)}>
					<FileTextIcon /> Örnek metin
				</DropdownMenu.Item>
				<DropdownMenu.Separator />
				<DropdownMenu.Item disabled={!editor} onSelect={() => editor && saveKitapFile(editor)}>
					<SaveIcon /> Kaydet
					<DropdownMenu.Shortcut>Ctrl+S</DropdownMenu.Shortcut>
				</DropdownMenu.Item>
				<DropdownMenu.Item disabled={!editor} onSelect={() => editor && saveKitapFileAs(editor)}>
					<SaveAllIcon /> Farklı kaydet...
					<DropdownMenu.Shortcut>Ctrl+Shift+S</DropdownMenu.Shortcut>
				</DropdownMenu.Item>
				<DropdownMenu.Separator />
				<DropdownMenu.Item disabled={!editor} onSelect={() => editor && exportDocument(editor)}>
					<FileOutputIcon /> Dışa aktar (Word, InDesign, metin)...
				</DropdownMenu.Item>
				<DropdownMenu.CheckboxItem
					bind:checked={hecele}
					onCheckedChange={disaAktarmaHecelemesiniAyarla}
					title="Baskıda satır sonunda kelimelerin hece sınırından bölünebilmesi için yumuşak tire koyar"
				>
					Dışa aktarırken hecele
				</DropdownMenu.CheckboxItem>
			</DropdownMenu.Content>
		</DropdownMenu.Root>

		<div
			class="text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs"
			title={fileStore.path ?? 'Henüz kaydedilmedi'}
		>
			<span class="truncate">{fileStore.fileName}</span>
			{#if fileStore.dirty}
				<span
					class="bg-warning size-1.5 shrink-0 rounded-full"
					role="img"
					aria-label="Kaydedilmemiş değişiklikler var"
					title="Kaydedilmemiş değişiklikler var"
				></span>
			{/if}
		</div>

		<Tooltip.Root>
			<Tooltip.Trigger>
				{#snippet child({ props })}
					<Button
						{...props}
						variant="ghost"
						size="xs"
						class="text-muted-foreground text-[11px]"
						onclick={onOpenSettings}
					>
						<span class="relative flex size-2.5">
							{#if llmState === 'loading'}
								<span
									class="bg-warning absolute inline-flex size-full animate-ping rounded-full opacity-75"
								></span>
							{/if}
							<span class="relative inline-flex size-2.5 rounded-full {statusDot}"></span>
						</span>
						{statusLabel}
					</Button>
				{/snippet}
			</Tooltip.Trigger>
			<Tooltip.Content side="bottom" sideOffset={6}>{statusHint}</Tooltip.Content>
		</Tooltip.Root>
	</div>

	<div class="flex shrink-0 items-center gap-1">
		<Tabs.List class="h-8!" aria-label="Sağ panel">
			<Tabs.Trigger
				value="reviews"
				class={tabClass}
				title="AI Metin Düzeltmeleri"
				{...tabEvents('reviews')}
			>
				Düzeltmeler{reviewCount > 0 ? ` (${reviewCount})` : ''}
			</Tabs.Trigger>
			<Tabs.Trigger
				value="comments"
				class={tabClass}
				title="Kullanıcı Yorumları"
				{...tabEvents('comments')}
			>
				Yorumlar{commentCount > 0 ? ` (${commentCount})` : ''}
			</Tabs.Trigger>
			<Tabs.Trigger
				value="summary"
				class={tabClass}
				title="Bağlam ve Hikaye Özeti"
				{...tabEvents('summary')}
			>
				Özet
			</Tabs.Trigger>
			<Tabs.Trigger
				value="dil"
				class={tabClass}
				title="Dil araçları: sözlük, eş anlamlılar, çekim, deyimler ({DIL_KISAYOLU})"
				{...tabEvents('dil')}
			>
				<BookOpenIcon class="size-3.5" /> Dil
			</Tabs.Trigger>
		</Tabs.List>

		<TooltipButton
			label={dark ? 'Gündüz modu' : 'Gece modu'}
			class="text-muted-foreground"
			onclick={toggleMode}
		>
			{#if dark}<SunIcon />{:else}<MoonIcon />{/if}
		</TooltipButton>
		<TooltipButton label="Ayarlar" class="text-muted-foreground" onclick={onOpenSettings}>
			<SettingsIcon />
		</TooltipButton>
	</div>
</header>
