<script lang="ts">
	// Model Merkezi'ndeki LLM'siz küçük modeller: dil bilgisi denetimi (GECTurk)
	// eş anlamlıları cümleye göre sıralama (BERTurk), anlamsal arama (Bilge-embedding-1B),
	// kişi/yer tanıma, noktalama önerisi, duygu tonu ve metin tanıma (OCR).
	import { openUrl } from '@tauri-apps/plugin-opener';
	import {
		anlamIndir,
		anlamSil,
		baglamIndir,
		baglamSil,
		dilbilgisiIndir,
		dilbilgisiSil,
		kucukModelIndir,
		kucukModelSil
	} from '$lib/api';
	import { anlamStore } from '$lib/stores/anlamStore.svelte';
	import { baglamStore } from '$lib/stores/baglamStore.svelte';
	import { dilBilgisiStore } from '$lib/stores/dilBilgisiStore.svelte';
	import { duyguModeli, ocrModeli, varlikModeli } from '$lib/stores/kucukModelStore.svelte';
	import { ocrStore } from '$lib/stores/ocrStore.svelte';
	import KucukModel from './KucukModel.svelte';
</script>

<section>
	<h3 class="mb-1 text-sm font-medium">Küçük modeller</h3>
	<p class="text-muted-foreground mb-2 text-xs">
		İşlemcide çalışır; yalnızca Bilge yardımcı bir sunucu (llama-server) kullanır, hiçbiri sohbet
		modeli gerektirmez. Her biri isteğe bağlıdır ve bir kez indirilir.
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
		<KucukModel
			tur="varlik"
			ad="Kişi ve yer adları"
			aciklama="Metin sekmesinde kitaptaki kişi, yer ve kurum adlarını çıkarır; farklı yazılmış olabilecek adları gösterir ve konuşmaları adıyla anılan kişilere atar."
			kurulu={varlikModeli.kurulu}
			boyut={varlikModeli.boyut}
			masaustu={varlikModeli.masaustu}
			indir={() => kucukModelIndir('varlik')}
			sil={() => kucukModelSil('varlik')}
			yenile={() => varlikModeli.yenile()}
		>
			{#snippet ek()}
				<p class="text-muted-foreground mt-1 text-[11px]">
					MIT lisansı ·
					<button
						type="button"
						class="underline underline-offset-2"
						onclick={() => void openUrl('https://huggingface.co/akdeniz27/bert-base-turkish-cased-ner').catch(() => {})}
					>
						akdeniz27/bert-base-turkish-cased-ner
					</button>
				</p>
			{/snippet}
		</KucukModel>
		<KucukModel
			tur="noktalama"
			ad="Noktalama önerisi"
			aciklama="Düzeltmeler panelinden çalıştırılır: eksik olabilecek virgül, nokta ve soru işaretlerini öneri kartı olarak gösterir. Yalnızca emin olduğu yerlerde öneri yapar."
			kurulu={dilBilgisiStore.noktalamaKurulu}
			boyut={dilBilgisiStore.noktalamaBoyut}
			masaustu={dilBilgisiStore.masaustu}
			mesgul={dilBilgisiStore.denetleniyor}
			indir={() => kucukModelIndir('noktalama')}
			sil={() => kucukModelSil('noktalama')}
			yenile={() => dilBilgisiStore.noktalamaYenile()}
		>
			{#snippet ek()}
				<p class="text-muted-foreground mt-1 text-[11px]">
					MIT lisansı ·
					<button
						type="button"
						class="underline underline-offset-2"
						onclick={() => void openUrl('https://huggingface.co/uygarkurt/bert-restore-punctuation-turkish').catch(() => {})}
					>
						uygarkurt/bert-restore-punctuation-turkish
					</button>
				</p>
			{/snippet}
		</KucukModel>
		<KucukModel
			tur="duygu"
			ad="Duygu akışı"
			aciklama="Metin sekmesinde kitap boyunca paragrafların olumlu/olumsuz tonunu çizer; bölümlerin duygusal eğilimini görmeye yarar."
			kurulu={duyguModeli.kurulu}
			boyut={duyguModeli.boyut}
			masaustu={duyguModeli.masaustu}
			indir={() => kucukModelIndir('duygu')}
			sil={() => kucukModelSil('duygu')}
			yenile={() => duyguModeli.yenile()}
		>
			{#snippet ek()}
				<p class="text-muted-foreground mt-1 text-[11px]">
					MIT lisansı ·
					<button
						type="button"
						class="underline underline-offset-2"
						onclick={() => void openUrl('https://huggingface.co/emrecan/bert-base-turkish-cased-allnli_tr').catch(() => {})}
					>
						emrecan/bert-base-turkish-cased-allnli_tr
					</button>
				</p>
			{/snippet}
		</KucukModel>
		<KucukModel
			tur="ocr"
			ad="Metin tanıma (OCR)"
			aciklama="Taranmış PDF ve görüntülerden (PNG, JPEG, TIFF, BMP, WebP) Türkçe metin okur; İçe aktar menüsünden kullanılır."
			kurulu={ocrModeli.kurulu}
			boyut={ocrModeli.boyut}
			masaustu={ocrModeli.masaustu}
			mesgul={ocrStore.asama !== null}
			indir={() => kucukModelIndir('ocr')}
			sil={() => kucukModelSil('ocr')}
			yenile={() => ocrModeli.yenile()}
		>
			{#snippet ek()}
				<p class="text-muted-foreground mt-1 text-[11px]">
					Tesseract · Apache-2.0 lisansı ·
					<button
						type="button"
						class="underline underline-offset-2"
						onclick={() =>
							void openUrl('https://github.com/tesseract-ocr/tessdata_fast').catch(() => {})}
					>
						tesseract-ocr/tessdata_fast
					</button>
				</p>
			{/snippet}
		</KucukModel>
	</div>
</section>
