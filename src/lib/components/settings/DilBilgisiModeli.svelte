<script lang="ts">
	// Model Merkezi'ndeki LLM'siz küçük modeller: dil bilgisi denetimi (GECTurk)
	// ve eş anlamlıları cümleye göre sıralama (BERTurk).
	import { baglamIndir, baglamSil, dilbilgisiIndir, dilbilgisiSil } from '$lib/api';
	import { baglamStore } from '$lib/stores/baglamStore.svelte';
	import { dilBilgisiStore } from '$lib/stores/dilBilgisiStore.svelte';
	import KucukModel from './KucukModel.svelte';
</script>

<section>
	<h3 class="mb-1 text-sm font-medium">Küçük modeller</h3>
	<p class="text-muted-foreground mb-2 text-xs">
		İşlemcide çalışır, AI sunucusu gerekmez. Her biri isteğe bağlıdır ve bir kez indirilir.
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
	</div>
</section>
