<script lang="ts">
	// Metin tanıma (OCR) sürerken gösterilen pencere: model indirme ve sayfa ilerlemesi,
	// "Durdur". Sonuç açık belgenin yerine geçeceği için bu sırada düzenleme kapalıdır.
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Progress } from '$lib/components/ui/progress';
	import { ocrStore } from '$lib/stores/ocrStore.svelte';

	let indirme = $derived(ocrStore.asama === 'indirme');
	let yuzde = $derived(
		indirme
			? ocrStore.yuzde
			: ocrStore.toplam > 0
				? Math.round((ocrStore.sayfa / ocrStore.toplam) * 100)
				: 0
	);
</script>

<Dialog.Root open={ocrStore.asama !== null}>
	<Dialog.Content
		class="sm:max-w-sm"
		showCloseButton={false}
		escapeKeydownBehavior="ignore"
		interactOutsideBehavior="ignore"
	>
		<Dialog.Header>
			<Dialog.Title>{indirme ? 'Metin tanıma modeli indiriliyor' : 'Metin tanıma'}</Dialog.Title>
			<Dialog.Description aria-live="polite">
				{#if indirme}
					%{Math.round(yuzde)} · Bir kez indirilir, sonra internetsiz çalışır.
				{:else if ocrStore.toplam > 0}
					Metin tanınıyor · sayfa {ocrStore.sayfa}/{ocrStore.toplam}
				{:else}
					Dosya hazırlanıyor…
				{/if}
			</Dialog.Description>
		</Dialog.Header>
		<Progress value={yuzde} />
		<Dialog.Footer>
			<Button
				variant="outline"
				disabled={ocrStore.durduruluyor}
				onclick={() => ocrStore.durdur()}
			>
				{ocrStore.durduruluyor ? 'Durduruluyor…' : 'Durdur'}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
