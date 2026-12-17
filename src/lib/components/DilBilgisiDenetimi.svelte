<script lang="ts">
	// Düzeltmeler panelinin başındaki LLM'siz dil bilgisi denetimi.
	import { onMount } from 'svelte';
	import type { Editor } from '@tiptap/core';
	import SpellCheckIcon from '@lucide/svelte/icons/spell-check';
	import { Button } from '$lib/components/ui/button';
	import { Progress } from '$lib/components/ui/progress';
	import { Switch } from '$lib/components/ui/switch';
	import { dilBilgisiStore } from '$lib/stores/dilBilgisiStore.svelte';

	interface Props {
		editor: Editor;
		onOpenSettings: () => void;
	}

	let { editor, onOpenSettings }: Props = $props();

	const kimlik = $props.id();

	onMount(() => void dilBilgisiStore.yenile());
</script>

{#if dilBilgisiStore.denetleniyor}
	<div class="flex items-center gap-2">
		<Progress value={dilBilgisiStore.ilerleme} class="flex-1" aria-label="Dil bilgisi denetimi" />
		<span class="text-muted-foreground text-[11px] tabular-nums">%{dilBilgisiStore.ilerleme}</span>
		<Button variant="ghost" size="xs" class="text-[11px]" onclick={() => dilBilgisiStore.iptal()}>
			Durdur
		</Button>
	</div>
{:else if dilBilgisiStore.kurulu}
	<div class="flex flex-col gap-1.5">
		<Button
			variant="outline"
			size="xs"
			class="self-start text-[11px]"
			onclick={() => dilBilgisiStore.denetle(editor)}
		>
			<SpellCheckIcon /> Dil bilgisini denetle
		</Button>
		<div class="flex items-center gap-1.5">
			<Switch
				id="{kimlik}-ayri-de"
				size="sm"
				bind:checked={() => dilBilgisiStore.ayriDe, (v) => dilBilgisiStore.setAyriDe(v)}
			/>
			<label
				for="{kimlik}-ayri-de"
				class="text-muted-foreground cursor-pointer text-[11px] leading-tight select-none"
				title="“Kitabım sen de kalmış” → “sende”. Doğru yazılmış “de/da”yı da işaretleyebilir."
			>
				ayrı yazılmış “-de/-da” ekini de ara
			</label>
		</div>
	</div>
{:else if dilBilgisiStore.kurulu === false}
	<p class="text-muted-foreground text-[11px] leading-snug">
		Dil bilgisi denetimi için küçük bir model gerekir.
		<button
			type="button"
			class="text-foreground underline underline-offset-2"
			onclick={onOpenSettings}
		>
			Ayarlardan indirin
		</button>
	</p>
{/if}
