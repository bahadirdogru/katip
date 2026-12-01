<script lang="ts">
	import type { Editor } from '@tiptap/core';
	import type { SystemMonitor } from '$lib/api';
	import { aiStore } from '$lib/stores/aiStore.svelte';

	interface Props {
		editor: Editor | null;
		systemMonitor: SystemMonitor | null;
	}

	let { editor, systemMonitor }: Props = $props();

	let counts = $derived.by(() => {
		void aiStore.editorTick;
		if (!editor || editor.isDestroyed) return null;
		const storage = editor.storage.characterCount as {
			words: () => number;
			characters: () => number;
		};
		return { words: storage.words(), characters: storage.characters() };
	});

	function formatBytes(bytes: number): string {
		if (!bytes) return '—';
		const gb = bytes / (1024 * 1024 * 1024);
		if (gb >= 1) return gb.toFixed(1) + ' GB';
		return Math.round(bytes / (1024 * 1024)) + ' MB';
	}

	let ramPercent = $derived(
		systemMonitor?.totalRAMBytes
			? Math.round((systemMonitor.usedRAMBytes / systemMonitor.totalRAMBytes) * 100)
			: 0
	);
</script>

<footer
	class="bg-background text-muted-foreground z-10 flex shrink-0 items-center justify-between border-t px-4 py-1.5 text-[10px]"
>
	<div class="flex items-center gap-4">
		{#if counts}
			<span class="font-medium tracking-wide">{counts.words} kelime</span>
			<span class="opacity-75">{counts.characters} karakter</span>
		{/if}
		{#if systemMonitor}
			<span class="hidden opacity-75 sm:inline" title="RAM kullanımı">
				RAM {ramPercent}% ({formatBytes(systemMonitor.availableRAMBytes)} boş)
			</span>
			{#if systemMonitor.llmRunning}
				<span class="text-warning">AI aktif</span>
			{/if}
		{/if}
	</div>
	<div>Katip Yazım Motoru v0.0.1</div>
</footer>
