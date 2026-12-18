<script lang="ts">
	// "Metin" sekmesinde anlamsal arama: paragraflar Bilge-embedding-1B ile vektöre çevrilir
	// (llama-server, ayrı süreç), sorguya anlamca en yakın olanlar listelenir.
	import type { Editor } from '@tiptap/core';
	import type { Node as PMNode } from '@tiptap/pm/model';
	import SearchIcon from '@lucide/svelte/icons/search';
	import { anlamAra, anlamDizinle } from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import { araligiSec } from '$lib/editor/kelime';
	import { anlamStore } from '$lib/stores/anlamStore.svelte';
	import { errorText } from '$lib/stores/toastStore.svelte';
	import Bolum from './Bolum.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	/** Bundan kısa paragraflar ("— Evet.") aranmaz: her sorguya yakın çıkarlar. */
	const EN_AZ_KELIME = 4;
	const PARTI = 16;
	const EN_COK = 8;
	const OZET = 180;

	interface Paragraf {
		metin: string;
		from: number;
		to: number;
	}

	interface Sonuc extends Paragraf {
		puan: number;
	}

	let acik = $state(true);
	let sorgu = $state('');
	let calisiyor = $state(false);
	let ilerleme = $state<{ yapilan: number; toplam: number; yeni: number } | null>(null);
	let sonuclar = $state.raw<Sonuc[] | null>(null);
	let hata = $state<string | null>(null);
	let arananBelge: PMNode | null = null;
	let iptal = false;

	$effect(() => {
		if (anlamStore.kurulu === null) void anlamStore.yenile();
	});

	function paragraflar(doc: PMNode): Paragraf[] {
		const liste: Paragraf[] = [];
		doc.descendants((node, pos) => {
			if (!node.isTextblock) return true;
			const metin = node.textContent.trim();
			if (metin.split(/\s+/).filter((k) => /\p{L}/u.test(k)).length >= EN_AZ_KELIME) {
				liste.push({ metin, from: pos + 1, to: pos + 1 + node.content.size });
			}
			return false;
		});
		return liste;
	}

	async function ara() {
		const q = sorgu.trim();
		if (!q || calisiyor) return;
		const belge = editor.state.doc;
		const liste = paragraflar(belge);
		hata = null;
		sonuclar = null;
		if (liste.length === 0) {
			hata = 'Metinde aranacak paragraf yok.';
			return;
		}
		calisiyor = true;
		anlamStore.mesgul = true;
		iptal = false;
		const metinler = liste.map((p) => p.metin);
		try {
			// Önce parça parça dizinle (ilerleme gösterilsin); önbellekteki paragraflar anında geçer.
			ilerleme = { yapilan: 0, toplam: metinler.length, yeni: 0 };
			for (let i = 0; i < metinler.length; i += PARTI) {
				if (iptal) return;
				const yeni = await anlamDizinle(metinler.slice(i, i + PARTI));
				ilerleme = {
					yapilan: Math.min(i + PARTI, metinler.length),
					toplam: metinler.length,
					yeni: ilerleme.yeni + yeni
				};
			}
			if (iptal) return;
			const bulunan = await anlamAra(q, metinler, EN_COK);
			arananBelge = belge;
			sonuclar = bulunan.map((s) => ({ ...liste[s.indeks], puan: s.puan }));
		} catch (e) {
			hata = errorText(e);
			void anlamStore.yenile();
		} finally {
			calisiyor = false;
			anlamStore.mesgul = false;
			ilerleme = null;
		}
	}

	function git(s: Sonuc) {
		let hedef: Paragraf | undefined = s;
		if (!arananBelge || !editor.state.doc.eq(arananBelge)) {
			// Metin değişti: paragrafı metninden yeniden bul.
			hedef = paragraflar(editor.state.doc).find((p) => p.metin === s.metin);
		}
		if (hedef) araligiSec(editor, hedef);
		else hata = 'Bu paragraf metinde artık yok (değiştirilmiş olabilir).';
	}

	function ozet(metin: string): string {
		return metin.length > OZET ? metin.slice(0, OZET) + '…' : metin;
	}
</script>

<Bolum baslik="Anlamsal arama" sayi={sonuclar?.length} bind:acik>
	<div class="flex flex-col gap-2">
		<p class="text-muted-foreground text-[11px] leading-snug">
			Kelimeye değil anlama göre arar: “sadrazamın korktuğu an” gibi bir şey yazın, aradığınız
			kelimeler geçmese de o konudaki paragraflar bulunur.
		</p>
		{#if anlamStore.kurulu === false}
			<p class="text-muted-foreground text-xs">
				Bu arama için Bilge-embedding-1B modeli ve llama-server gerekir: Ayarlar › Model Merkezi ›
				Küçük modeller.
			</p>
		{:else}
			<form
				class="flex gap-1"
				onsubmit={(e) => {
					e.preventDefault();
					void ara();
				}}
			>
				<input
					type="search"
					bind:value={sorgu}
					placeholder="Ne arıyorsunuz?"
					aria-label="Anlamsal arama"
					class="border-input bg-background focus-visible:ring-ring/50 h-7 min-w-0 flex-1 rounded-md border px-2 text-xs outline-none focus-visible:ring-2"
				/>
				{#if calisiyor}
					<Button type="button" variant="ghost" size="xs" class="text-[11px]" onclick={() => (iptal = true)}>
						Durdur
					</Button>
				{:else}
					<Button type="submit" variant="outline" size="xs" class="text-[11px]" disabled={!sorgu.trim()}>
						<SearchIcon /> Ara
					</Button>
				{/if}
			</form>
			{#if ilerleme}
				<p class="text-muted-foreground text-[11px] tabular-nums" role="status">
					{#if ilerleme.yeni > 0 || ilerleme.yapilan < ilerleme.toplam}
						Paragraflar işleniyor: {ilerleme.yapilan}/{ilerleme.toplam}. İlk aramada uzun sürebilir;
						sonraki aramalarda yalnızca değişen paragraflar işlenir.
					{:else}
						Aranıyor…
					{/if}
				</p>
			{:else if calisiyor}
				<p class="text-muted-foreground text-[11px]" role="status">Aranıyor…</p>
			{/if}
			{#if hata}
				<p class="text-muted-foreground text-xs" role="alert">{hata}</p>
			{/if}
			{#if sonuclar}
				{#if sonuclar.length === 0}
					<p class="text-muted-foreground py-2 text-center text-xs">Sonuç yok.</p>
				{:else}
					<ul class="flex flex-col" aria-label="Anlamsal arama sonuçları">
						{#each sonuclar as s (s.from)}
							<li>
								<button
									type="button"
									class="hover:bg-muted/70 focus-visible:bg-muted -mx-1 flex w-[calc(100%+0.5rem)] items-baseline gap-2 rounded px-1 py-1 text-left outline-none"
									title="Paragrafa git"
									onclick={() => git(s)}
								>
									<span class="min-w-0 flex-1 text-[12px] leading-snug">{ozet(s.metin)}</span>
									<span class="text-muted-foreground shrink-0 text-[10px] tabular-nums" title="Anlam yakınlığı">
										{Math.round(s.puan * 100)}
									</span>
								</button>
							</li>
						{/each}
					</ul>
				{/if}
			{/if}
		{/if}
	</div>
</Bolum>
