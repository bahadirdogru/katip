<script lang="ts">
	// Düzeltmeler panelinin başındaki LLM'siz dil bilgisi ve noktalama denetimi.
	import { onMount } from 'svelte';
	import type { Editor } from '@tiptap/core';
	import SpellCheckIcon from '@lucide/svelte/icons/spell-check';
	import PilcrowIcon from '@lucide/svelte/icons/pilcrow';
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
		<Progress
			value={dilBilgisiStore.ilerleme}
			class="flex-1"
			aria-label={dilBilgisiStore.tur === 'noktalama' ? 'Noktalama denetimi' : 'Dil bilgisi denetimi'}
		/>
		<span class="text-muted-foreground text-[11px] tabular-nums">%{dilBilgisiStore.ilerleme}</span>
		<Button variant="ghost" size="xs" class="text-[11px]" onclick={() => dilBilgisiStore.iptal()}>
			Durdur
		</Button>
	</div>
{:else if dilBilgisiStore.kurulu || dilBilgisiStore.noktalamaKurulu}
	<div class="flex flex-col gap-1.5">
		<div class="flex flex-wrap gap-1.5">
			{#if dilBilgisiStore.kurulu}
				<Button
					variant="outline"
					size="xs"
					class="text-[11px]"
					onclick={() => dilBilgisiStore.denetle(editor)}
				>
					<SpellCheckIcon /> Dil bilgisini denetle
				</Button>
			{/if}
			{#if dilBilgisiStore.noktalamaKurulu}
				<Button
					variant="outline"
					size="xs"
					class="text-[11px]"
					title="Eksik virgül, nokta ve soru işaretlerini önerir. Yazarın bilinçli tercihlerini de işaretleyebilir; her öneriyi kendiniz değerlendirin."
					onclick={() => dilBilgisiStore.denetle(editor, 'noktalama')}
				>
					<PilcrowIcon /> Noktalamayı denetle
				</Button>
			{/if}
		</div>
		{#if dilBilgisiStore.kurulu}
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
		{/if}
	</div>
{:else if dilBilgisiStore.kurulu === false && dilBilgisiStore.noktalamaKurulu === false}
	<p class="text-muted-foreground text-[11px] leading-snug">
		Dil bilgisi ve noktalama denetimi için küçük modeller gerekir.
		<button
			type="button"
			class="text-foreground underline underline-offset-2"
			onclick={onOpenSettings}
		>
			Ayarlardan indirin
		</button>
	</p>
{/if}
