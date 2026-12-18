<script lang="ts">
	// Model Merkezi'ndeki LLM'siz küçük modeller: dil bilgisi denetimi (GECTurk)
	// eş anlamlıları cümleye göre sıralama (BERTurk) ve anlamsal arama (Bilge-embedding-1B).
	import { openUrl } from '@tauri-apps/plugin-opener';
	import {
		anlamIndir,
		anlamSil,
		baglamIndir,
		baglamSil,
		dilbilgisiIndir,
		dilbilgisiSil
	} from '$lib/api';
	import { anlamStore } from '$lib/stores/anlamStore.svelte';
	import { baglamStore } from '$lib/stores/baglamStore.svelte';
	import { dilBilgisiStore } from '$lib/stores/dilBilgisiStore.svelte';
	import KucukModel from './KucukModel.svelte';
</script>

<section>
	<h3 class="mb-1 text-sm font-medium">Küçük modeller</h3>
	<p class="text-muted-foreground mb-2 text-xs">
		İşlemcide çalışır; ilk ikisi AI sunucusu gerektirmez. Her biri isteğe bağlıdır ve bir kez
		indirilir.
	</p>
	<div class="space-y-2">
		<KucukModel
			tur="dilbilgisi"
			ad="GECTurk · Dil bilgisi denetimi"
			aciklama="Ayrı/bitişik yazılan “de”, “ki”, “mi” ve birleşik kelimeler gibi yazım kurallarını denetler. Düzeltmeler panelinden çalıştırılır."
			kurulu={dilBilgisiStore.kurulu}
			boyut={dilBilgisiStore.boyut}
			masaustu={dilBilgisiStore.masaustu}
			mesgul={dilBilgisiStore.denetleniyor}
			indir={dilbilgisiIndir}
			sil={dilbilgisiSil}
			yenile={() => dilBilgisiStore.yenile()}
		/>
		<KucukModel
			tur="baglam"
			ad="BERTurk · Cümleye göre eş anlamlı"
			aciklama="Dil panelinde eş anlamlıları, imlecin bulunduğu cümleye en iyi oturandan başlayarak sıralar ve kelimenin eklerine göre çekimler."
			kurulu={baglamStore.kurulu}
			boyut={baglamStore.boyut}
			masaustu={baglamStore.masaustu}
			indir={baglamIndir}
			sil={baglamSil}
			yenile={() => baglamStore.yenile()}
		/>
		<KucukModel
			tur="anlam"
			ad="Bilge-embedding-1B · Anlamsal arama"
			aciklama="Dil panelinin Metin sekmesinde metni anlama göre arar: aradığınız kelimeler geçmese de o konudaki paragrafları bulur. llama-server ile ayrı bir süreçte çalışır (Motor & Sunucu'dan indirilir); sohbet modeli gerekmez."
			kurulu={anlamStore.kurulu}
			boyut={anlamStore.boyut}
			masaustu={anlamStore.masaustu}
			mesgul={anlamStore.mesgul}
			indir={anlamIndir}
			sil={anlamSil}
			yenile={() => anlamStore.yenile()}
		>
			{#snippet ek()}
				<p class="text-muted-foreground mt-1 text-[11px]">
					Bilge ile geliştirilmiştir ·
					<button
						type="button"
						class="underline underline-offset-2"
						onclick={() => void openUrl('https://bilge.gov.tr/license').catch(() => {})}
					>
						bilge.gov.tr/license
					</button>
					· TÜBİTAK BİLGEM, bilge-community-1.0
				</p>
			{/snippet}
		</KucukModel>
	</div>
</section>
