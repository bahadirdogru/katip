<script lang="ts">
	// "Dil" paneli: LLM gerektirmeyen dil araçları — sözlük, eş/zıt anlamlılar, deyimler,
	// kök/ek çözümlemesi, çekim, yazım ve tekrar analizi. Alt bileşenler: components/dil/.
	import type { Editor } from '@tiptap/core';
	import MonitorIcon from '@lucide/svelte/icons/monitor';
	import * as Tabs from '$lib/components/ui/tabs';
	import { dilStore, type DilSekmesi } from '$lib/stores/dilStore.svelte';
	import DeyimlerSekmesi from './dil/DeyimlerSekmesi.svelte';
	import EditorSekmesi from './dil/EditorSekmesi.svelte';
	import KaynaklarSekmesi from './dil/KaynaklarSekmesi.svelte';
	import KelimeSekmesi from './dil/KelimeSekmesi.svelte';
	import MetinSekmesi from './dil/MetinSekmesi.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	const SEKMELER: { deger: DilSekmesi; ad: string }[] = [
		{ deger: 'kelime', ad: 'Kelime' },
		{ deger: 'deyimler', ad: 'Deyimler' },
		{ deger: 'metin', ad: 'Metin' },
		{ deger: 'editor', ad: 'Editör' },
		{ deger: 'kaynaklar', ad: 'Kaynaklar' }
	];
</script>

{#if !dilStore.masaustu}
	<div class="flex h-full flex-col items-center justify-center px-6 text-center">
		<MonitorIcon class="text-muted-foreground/50 size-6" />
		<p class="mt-2 text-sm font-medium">Dil araçları</p>
		<p class="text-muted-foreground mt-1 text-xs leading-relaxed">
			Sözlük ve biçimbilim araçları yalnızca masaüstü uygulamasında çalışır.
		</p>
	</div>
{:else}
	<Tabs.Root
		bind:value={() => dilStore.sekme, (v) => (dilStore.sekme = v as DilSekmesi)}
		class="flex h-full min-h-0 flex-col gap-0"
	>
		<div class="shrink-0 border-b px-3 py-2">
			<Tabs.List class="h-7! w-full" aria-label="Dil araçları">
				{#each SEKMELER as sekme (sekme.deger)}
					<Tabs.Trigger value={sekme.deger} class="px-1.5 text-xs">{sekme.ad}</Tabs.Trigger>
				{/each}
			</Tabs.List>
		</div>
		<Tabs.Content value="kelime" class="min-h-0">
			{#if dilStore.sekme === 'kelime'}<KelimeSekmesi {editor} />{/if}
		</Tabs.Content>
		<Tabs.Content value="deyimler" class="min-h-0">
			{#if dilStore.sekme === 'deyimler'}<DeyimlerSekmesi {editor} />{/if}
		</Tabs.Content>
		<Tabs.Content value="metin" class="min-h-0">
			{#if dilStore.sekme === 'metin'}<MetinSekmesi {editor} />{/if}
		</Tabs.Content>
		<Tabs.Content value="editor" class="min-h-0">
			{#if dilStore.sekme === 'editor'}<EditorSekmesi {editor} />{/if}
		</Tabs.Content>
		<Tabs.Content value="kaynaklar" class="min-h-0">
			{#if dilStore.sekme === 'kaynaklar'}<KaynaklarSekmesi />{/if}
		</Tabs.Content>
	</Tabs.Root>
{/if}
