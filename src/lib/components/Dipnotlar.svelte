<script lang="ts">
	// Sayfanın altındaki dipnot listesi: her dipnotun metni burada yazılır. Numaraya
	// tıklamak metindeki yerine götürür; metindeki numaraya tıklamak buraya getirir.
	import type { Editor } from '@tiptap/core';
	import { tick } from 'svelte';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import { Button } from '$lib/components/ui/button';
	import { dipnotlar, dipnotuGuncelle, dipnotuSil } from '$lib/editor/dipnot';
	import { araligiSec } from '$lib/editor/kelime';
	import { aiStore } from '$lib/stores/aiStore.svelte';
	import { dipnotStore } from '$lib/stores/dipnotStore.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	let liste = $derived.by(() => {
		void aiStore.editorTick;
		return dipnotlar(editor.state.doc);
	});
	let kutular = $state<(HTMLTextAreaElement | null)[]>([]);

	$effect(() => {
		void dipnotStore.istek;
		const sira = dipnotStore.odak;
		if (sira === null) return;
		// Yeni dipnotun kutusu liste yeniden çizildikten sonra vardır.
		void tick().then(() => {
			const kutu = kutular[sira];
			if (!kutu) return;
			kutu.focus();
			kutu.scrollIntoView({ block: 'nearest' });
			dipnotStore.odak = null;
		});
	});
</script>

{#if liste.length > 0}
	<section class="dipnot-listesi mt-10 border-t pt-3" aria-label="Dipnotlar">
		<ol class="flex flex-col gap-1.5">
			{#each liste as d, i (i)}
				<li class="group flex items-start gap-2">
					<button
						type="button"
						class="text-muted-foreground hover:text-foreground w-6 shrink-0 pt-1 text-right text-xs tabular-nums"
						title="Metindeki yerine git"
						onclick={() => araligiSec(editor, { from: d.pos, to: d.pos + 1 })}
					>
						{i + 1}
					</button>
					<textarea
						bind:this={kutular[i]}
						class="border-input focus-visible:ring-ring/50 min-h-7 flex-1 resize-y rounded-md border bg-transparent px-2 py-1 text-[0.85em] leading-snug outline-none focus-visible:ring-2"
						rows={Math.min(6, Math.max(1, Math.ceil(d.metin.length / 80)))}
						placeholder="Dipnot metni"
						aria-label="{i + 1}. dipnotun metni"
						value={d.metin}
						oninput={(e) => dipnotuGuncelle(editor, d.pos, e.currentTarget.value)}
					></textarea>
					<Button
						variant="ghost"
						size="icon-xs"
						class="text-muted-foreground mt-0.5 opacity-0 group-focus-within:opacity-100 group-hover:opacity-100"
						title="Dipnotu sil"
						aria-label="{i + 1}. dipnotu sil"
						onclick={() => dipnotuSil(editor, d.pos)}
					>
						<Trash2Icon />
					</Button>
				</li>
			{/each}
		</ol>
	</section>
{/if}
