<script lang="ts">
	import { onDestroy } from 'svelte';
	import type { Editor } from '@tiptap/core';
	import HistoryIcon from '@lucide/svelte/icons/history';
	import LoaderCircleIcon from '@lucide/svelte/icons/loader-circle';
	import SearchIcon from '@lucide/svelte/icons/search';
	import SparklesIcon from '@lucide/svelte/icons/sparkles';
	import { checkConsistency, checkTarzStyle, generatePlotSummary, getTarzProfiles } from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card';
	import { ScrollArea } from '$lib/components/ui/scroll-area';
	import * as Select from '$lib/components/ui/select';
	import { Textarea } from '$lib/components/ui/textarea';
	import { collectParagraphs, findPhraseRange } from '$lib/editor/aiReviewService';
	import type { LLMState } from '$lib/stores/aiStore.svelte';
	import { documentStore } from '$lib/stores/documentStore.svelte';
	import { reviewStore } from '$lib/stores/reviewStore.svelte';
	import { errorText, toastStore } from '$lib/stores/toastStore.svelte';
	import { versionHistoryStore } from '$lib/stores/versionHistoryStore.svelte';

	interface Props {
		editor: Editor;
		llmState?: LLMState;
	}

	let { editor, llmState = 'off' }: Props = $props();
	let generating = $state(false);
	let checkingConsistency = $state(false);
	let consistencyProgress = $state({ current: 0, total: 0 });
	let consistencyStop = false;
	let checkingTarz = $state(false);
	let tarzProfiles = $state<string[]>([]);
	let selectedProfile = $state('varsayilan');
	let showHistory = $state(false);

	let aiReady = $derived(llmState === 'ready');

	async function loadProfiles() {
		try {
			const profiles = await getTarzProfiles();
			if (profiles?.length) {
				tarzProfiles = profiles;
				if (!profiles.includes(selectedProfile)) selectedProfile = profiles[0];
			}
		} catch {
			tarzProfiles = ['varsayilan'];
		}
	}

	// Tarz denetimi LLM gerektirmez; profiller panel açılır açılmaz (ve AI hazır olunca) yüklenir.
	$effect(() => {
		void aiReady;
		loadProfiles();
	});

	async function handleAutoSummarize() {
		if (generating) return;
		if (!aiReady) {
			toastStore.error('AI sunucusu çalışmıyor. Ayarlardan başlatın.');
			return;
		}
		const fullText = editor.getText().trim();
		if (fullText.length < 50) {
			toastStore.warning('Metin özet çıkarmak için çok kısa! Önce hikayenizi yazmalısınız.');
			return;
		}

		generating = true;
		try {
			const summary = await generatePlotSummary(fullText);
			if (summary) {
				documentStore.setPlotSummary(summary);
				toastStore.success('Hikaye özeti oluşturuldu.');
			}
		} catch (err) {
			toastStore.error('AI bağlantı hatası: ' + errorText(err));
		} finally {
			generating = false;
		}
	}

	// Panel kapanırsa süren tarama da durur; yoksa arka planda bütün belgeyi dolaşır.
	onDestroy(() => {
		consistencyStop = true;
	});

	async function handleConsistencyCheck() {
		if (checkingConsistency) {
			// İkinci tıklama taramayı durdurur; süren paragraf bitince döngüden çıkılır.
			consistencyStop = true;
			return;
		}
		if (!aiReady) return;
		const plotSummary = documentStore.plotSummary;
		if (!plotSummary) {
			toastStore.warning('Önce hikaye özeti oluşturun veya yazın.');
			return;
		}

		const paragraphs = collectParagraphs(editor, 20);
		if (paragraphs.length === 0) return;

		checkingConsistency = true;
		consistencyStop = false;
		consistencyProgress = { current: 0, total: paragraphs.length };
		let found = 0;
		try {
			for (const para of paragraphs) {
				if (consistencyStop) break;
				consistencyProgress.current++;
				const result = await checkConsistency(para.text, plotSummary);
				if (result && !result.toLowerCase().includes('tutarlı')) {
					reviewStore.addReview({
						paragraphId: para.id,
						paragraphPos: para.pos,
						summary: 'Tutarlılık uyarısı',
						original: para.text,
						improved: para.text,
						diffs: [{ type: 'equal', text: result }],
						kind: 'consistency',
						changeType: 'consistency'
					});
					found++;
				}
			}
			const { current, total } = consistencyProgress;
			const kapsam =
				consistencyStop && current < total
					? `Tarama durduruldu (${current}/${total} paragraf). `
					: '';
			toastStore.info(
				kapsam +
					(found > 0 ? `${found} tutarlılık uyarısı bulundu.` : 'Tutarlılık sorunu bulunamadı.')
			);
		} catch (err) {
			toastStore.error('Tutarlılık denetimi hatası: ' + errorText(err));
		} finally {
			checkingConsistency = false;
		}
	}

	async function handleTarzCheck() {
		if (checkingTarz) return;
		const paragraphs = collectParagraphs(editor, 10);
		if (paragraphs.length === 0) return;

		checkingTarz = true;
		let found = 0;
		try {
			for (const para of paragraphs) {
				const violations = await checkTarzStyle(selectedProfile, para.text);
				for (const v of violations ?? []) {
					// Sözün metindeki yeri: onay yalnızca orayı değiştirir.
					const yer = findPhraseRange(editor, para.pos, v.original);
					if (!yer) continue;
					reviewStore.addReview({
						paragraphId: para.id,
						paragraphPos: para.pos,
						selectionFrom: yer.from,
						selectionTo: yer.to,
						summary: v.ruleName || 'Tarz kuralı',
						original: v.original,
						improved: v.suggestion,
						diffs: [
							{ type: 'delete', text: v.original },
							{ type: 'insert', text: v.suggestion }
						],
						kind: 'style',
						changeType: 'style',
						ruleName: v.ruleName
					});
					found++;
				}
			}
			toastStore.info(
				found > 0 ? `${found} tarz uyarısı bulundu.` : 'Tarz kuralı ihlali bulunamadı.'
			);
		} catch (err) {
			toastStore.error('Tarz denetimi hatası: ' + errorText(err));
		} finally {
			checkingTarz = false;
		}
	}

	function excerpt(text: string): string {
		return text.length > 60 ? text.slice(0, 60) + '...' : text;
	}
</script>

<div class="flex h-full flex-col">
	<div class="flex shrink-0 items-center justify-between border-b px-4 py-2">
		<h2 class="review-panel-header">
			{showHistory ? 'Değişiklik Geçmişi' : 'Hikaye Özeti (Bağlam)'}
		</h2>
		<Button
			variant="ghost"
			size="xs"
			class="text-muted-foreground text-[11px]"
			onclick={() => (showHistory = !showHistory)}
		>
			{#if showHistory}
				Özet
			{:else}
				<HistoryIcon /> Geçmiş
			{/if}
		</Button>
	</div>

	{#if showHistory}
		<ScrollArea class="min-h-0 flex-1">
			<div class="flex flex-col gap-2 p-4">
				<p class="text-muted-foreground text-[11px]">Onaylanan AI değişiklikleri geçmişi</p>
				{#if versionHistoryStore.entries.length === 0}
					<p class="text-muted-foreground/70 text-xs italic">Henüz geçmiş yok.</p>
				{:else}
					{#each versionHistoryStore.entries as entry (entry.id)}
						<Card.Root size="sm" class="gap-0 rounded-md py-0 shadow-none">
							<Card.Content class="gap-1 px-2.5 py-2 text-[11px]">
								<div class="text-muted-foreground">{entry.summary}</div>
								{#if entry.original}
									<div class="text-foreground/70 line-through">{excerpt(entry.original)}</div>
								{/if}
								{#if entry.improved}
									<div class="text-success">{excerpt(entry.improved)}</div>
								{/if}
							</Card.Content>
						</Card.Root>
					{/each}
				{/if}
			</div>
		</ScrollArea>
	{:else}
		<div class="flex min-h-0 flex-1 flex-col gap-3 p-4">
			<p class="text-muted-foreground text-[11px] leading-relaxed">
				Yapay zekanın düzeltme yaparken karakter kopukluğu yaşamaması için buraya olay örgüsü ya da
				karakter notları yazabilirsiniz. Verileriniz cihazınızdan çıkmaz.
			</p>

			<Button
				variant="secondary"
				size="sm"
				class="w-full text-xs"
				disabled={generating || !aiReady}
				onclick={handleAutoSummarize}
			>
				{#if generating}
					<LoaderCircleIcon class="animate-spin" /> Analiz Ediliyor...
				{:else}
					<SparklesIcon /> Otomatik Bağlam Çıkar
				{/if}
			</Button>

			<Button
				variant="outline"
				size="sm"
				class="w-full text-xs"
				disabled={!checkingConsistency && !aiReady}
				title={checkingConsistency ? 'Taramayı durdur' : 'Bütün paragrafları özetle karşılaştırır'}
				onclick={handleConsistencyCheck}
			>
				{#if checkingConsistency}
					<LoaderCircleIcon class="animate-spin" /> Durdur ({consistencyProgress.current}/{consistencyProgress.total})
				{:else}
					<SearchIcon /> Tutarlılık Tara
				{/if}
			</Button>

			<div class="flex gap-1">
				{#if tarzProfiles.length > 0}
					<Select.Root type="single" bind:value={selectedProfile}>
						<Select.Trigger size="sm" class="min-w-0 flex-1 text-xs" aria-label="Tarz profili">
							<span class="truncate">{selectedProfile}</span>
						</Select.Trigger>
						<Select.Content>
							{#each tarzProfiles as profile (profile)}
								<Select.Item value={profile} label={profile} />
							{/each}
						</Select.Content>
					</Select.Root>
				{/if}
				<Button
					variant="outline"
					size="sm"
					class="text-warning text-xs"
					disabled={checkingTarz}
					onclick={handleTarzCheck}
				>
					{#if checkingTarz}
						<LoaderCircleIcon class="animate-spin" />
					{/if}
					Tarz Denetimi
				</Button>
			</div>

			<Textarea
				class="min-h-24 flex-1 resize-none text-xs [field-sizing:fixed] md:text-xs"
				placeholder="Örn: Hikaye 19. yüzyıl Londra'sında geçiyor. Baş karakter Arthur, şüpheci ve zeki bir dedektiftir..."
				value={documentStore.plotSummary}
				oninput={(e) => documentStore.setPlotSummary(e.currentTarget.value)}
			/>
		</div>
	{/if}
</div>
