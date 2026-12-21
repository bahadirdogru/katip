<script lang="ts">
	// Editörün sağ tık menüsü: yazım önerileri (yanlış yazılmış kelimede) ve "Sözlükte ara".
	import BookOpenIcon from '@lucide/svelte/icons/book-open';
	import SparklesIcon from '@lucide/svelte/icons/sparkles';
	import { sozlukYanlisYazim } from '$lib/api';
	import { buyukHarfiKoru } from '$lib/editor/kelime';
	import { addWord, getSuggestions } from '$lib/editor/spellChecker';
	import { baglamStore } from '$lib/stores/baglamStore.svelte';
	import { DIL_KISAYOLU, dilStore } from '$lib/stores/dilStore.svelte';

	const GORUNEN_ONERI = 5;
	/** Cümleye göre sıralanacak aday sayısı; doğru kelime çoğu kez ilk beşin dışındadır. */
	const ADAY = 12;

	interface Props {
		word: string;
		x: number;
		y: number;
		/** Kelime yazım denetiminde hatalı mı? Değilse yalnızca "Sözlükte ara" gösterilir. */
		misspelled?: boolean;
		/** Sözlükte aranacak metin (kelimenin tamamı ya da kısa seçim) */
		lookupWord?: string;
		/** Kelimenin paragrafındaki önceki ve sonraki metin */
		baglam?: { once: string; sonra: string };
		onReplace: (newWord: string) => void;
		onClose: () => void;
		onAIImprove?: () => void;
		onLookup?: (word: string) => void;
	}

	let {
		word,
		x,
		y,
		misspelled = true,
		lookupWord,
		baglam,
		onReplace,
		onClose,
		onAIImprove,
		onLookup
	}: Props = $props();

	/** Sözlükteki "sık yapılan yanlış" kaydının doğrusu (varsa önerilerin başına gelir). */
	let bilinenDogru = $state<string | null>(null);

	$effect(() => {
		const kelime = word;
		bilinenDogru = null;
		if (!dilStore.masaustu) return;
		let gecerli = true;
		sozlukYanlisYazim(kelime)
			.then((d) => {
				if (gecerli && d) bilinenDogru = buyukHarfiKoru(kelime, d.dogru);
			})
			.catch(() => {});
		return () => {
			gecerli = false;
		};
	});

	let adaylar = $derived(misspelled ? getSuggestions(word, ADAY) : []);
	/** Bağlam modeli (BERTurk) kuruluysa adayların cümleye göre sırası */
	let sirali = $state.raw<string[] | null>(null);

	$effect(() => {
		const liste = adaylar;
		const kelime = word;
		const b = baglam;
		sirali = null;
		if (!b || liste.length < 2 || !dilStore.masaustu) return;
		let gecerli = true;
		void (async () => {
			if (baglamStore.kurulu === null) await baglamStore.yenile();
			const sonuc = await baglamStore.sirala(b.once, b.sonra, kelime, null, liste);
			if (gecerli && sonuc) sirali = sonuc.map((a) => a.kelime);
		})();
		return () => {
			gecerli = false;
		};
	});

	let suggestions = $derived(
		(sirali ?? adaylar).filter((s) => s !== bilinenDogru).slice(0, GORUNEN_ONERI)
	);

	function handleAddToDictionary() {
		addWord(word);
		onClose();
	}
</script>

<!-- mousedown engellenir ki editör seçimi/odağı kaybolmasın -->
<div
	class="spell-popup"
	style="left: {x}px; top: {y}px;"
	role="menu"
	tabindex="-1"
	aria-label={misspelled ? `Yazım önerileri: ${word}` : `Kelime menüsü: ${lookupWord ?? word}`}
	onmousedown={(e) => e.preventDefault()}
>
	{#if bilinenDogru || suggestions.length > 0}
		<div class="spell-popup-section">
			{#if bilinenDogru}
				{@const dogru = bilinenDogru}
				<button class="spell-popup-item" role="menuitem" onclick={() => onReplace(dogru)}>
					<span class="font-medium">{dogru}</span>
					<span class="spell-popup-note">sık yapılan yanlış</span>
				</button>
			{/if}
			{#each suggestions as suggestion, i (suggestion)}
				<button class="spell-popup-item" role="menuitem" onclick={() => onReplace(suggestion)}>
					{suggestion}
					{#if sirali && i === 0}
						<span class="spell-popup-note">cümleye en uygun</span>
					{/if}
				</button>
			{/each}
		</div>
		<div class="spell-popup-divider"></div>
	{:else if misspelled}
		<div class="spell-popup-empty">Öneri bulunamadı</div>
		<div class="spell-popup-divider"></div>
	{/if}

	{#if onLookup && lookupWord}
		{@const aranan = lookupWord}
		<button
			class="spell-popup-item spell-popup-action spell-popup-ai"
			role="menuitem"
			onclick={() => onLookup(aranan)}
		>
			<BookOpenIcon class="size-3.5 shrink-0" />
			<span class="min-w-0 flex-1 truncate">Sözlükte ara</span>
			<kbd class="spell-popup-note">{DIL_KISAYOLU}</kbd>
		</button>
	{/if}

	{#if misspelled}
		<button class="spell-popup-item spell-popup-action" role="menuitem" onclick={handleAddToDictionary}>
			Sözlüğe ekle
		</button>
		{#if onAIImprove}
			<button
				class="spell-popup-item spell-popup-action spell-popup-ai"
				role="menuitem"
				onclick={onAIImprove}
			>
				<SparklesIcon class="size-3.5" /> AI ile düzelt
			</button>
		{/if}
		<button class="spell-popup-item spell-popup-action" role="menuitem" onclick={onClose}>
			Yoksay
		</button>
	{/if}
</div>
