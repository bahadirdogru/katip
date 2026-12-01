<script lang="ts">
	import { onMount } from 'svelte';
	import CheckIcon from '@lucide/svelte/icons/check';
	import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';
	import { downloadLlamaServer, downloadModel, reextractLlamaServer, type SetupStatus } from '$lib/api';
	import * as Alert from '$lib/components/ui/alert';
	import { Button } from '$lib/components/ui/button';
	import { Progress } from '$lib/components/ui/progress';
	import { cn } from '$lib/utils';
	import { DownloadTracker } from './settings/downloadTracker.svelte';
	import { clampPercent, errText, formatBytes } from './settings/format';

	interface Props {
		setupInfo: SetupStatus;
		onComplete: () => void;
		onSkip: () => void;
	}

	let { setupInfo, onComplete, onSkip }: Props = $props();

	type WizardStep = 'welcome' | 'llama' | 'model' | 'done';

	let currentStep = $state<WizardStep>('welcome');
	let error = $state('');
	let advanceTimer: ReturnType<typeof setTimeout> | null = null;

	let needsLlama = $derived(!setupInfo.llamaInstalled);
	let needsModel = $derived(!setupInfo.modelInstalled);

	let totalSteps = $derived(2 + (needsLlama ? 1 : 0) + (needsModel ? 1 : 0));

	function getStepNumber(step: WizardStep): number {
		let n = 1;
		if (step === 'welcome') return n;
		if (needsLlama) {
			n++;
			if (step === 'llama') return n;
		}
		if (needsModel) {
			n++;
			if (step === 'model') return n;
		}
		n++;
		return n;
	}

	// Kurulu bileşenlerin adımları otomatik atlanır.
	function nextAfterWelcome() {
		if (needsLlama) currentStep = 'llama';
		else if (needsModel) currentStep = 'model';
		else currentStep = 'done';
	}

	function nextAfterLlama() {
		if (needsModel) currentStep = 'model';
		else currentStep = 'done';
	}

	function advanceSoon(next: () => void) {
		if (advanceTimer) clearTimeout(advanceTimer);
		advanceTimer = setTimeout(() => {
			advanceTimer = null;
			next();
		}, 600);
	}

	const llama = new DownloadTracker('llama', {
		onDone: () => advanceSoon(nextAfterLlama),
		onError: (message) => (error = message)
	});

	const model = new DownloadTracker('model', {
		onDone: () =>
			advanceSoon(() => {
				currentStep = 'done';
			}),
		onError: (message) => (error = message)
	});

	async function handleLlamaSetup() {
		error = '';
		try {
			if (setupInfo.zipExists) {
				llama.begin('Arşiv açılıyor...');
				llama.percent = 50;
				await reextractLlamaServer();
				llama.active = false;
				llama.percent = 100;
				llama.status = 'Tamamlandı!';
				advanceSoon(nextAfterLlama);
			} else {
				llama.begin('İndirme başlatılıyor...');
				await downloadLlamaServer();
				llama.started();
			}
		} catch (e) {
			llama.active = false;
			error = 'llama-server kurulumu başarısız: ' + errText(e);
		}
	}

	async function handleModelSetup() {
		error = '';
		model.begin('İndirme başlatılıyor...');
		try {
			await downloadModel(setupInfo.defaultModelID);
			model.started();
		} catch (e) {
			model.active = false;
			error = 'Model indirme başarısız: ' + errText(e);
		}
	}

	onMount(() => {
		// Sihirbaz açılırken süren bir indirme varsa (ör. pencere yenilendi) ilgili adıma geç.
		void Promise.all([llama.attach(), model.attach()]).then(() => {
			if (currentStep !== 'welcome') return;
			if (llama.active && needsLlama) currentStep = 'llama';
			else if (model.active && needsModel) currentStep = 'model';
		});
		return () => {
			if (advanceTimer) clearTimeout(advanceTimer);
			llama.detach();
			model.detach();
		};
	});
</script>

{#snippet checklistRow(installed: boolean, order: string, label: string, note: string)}
	<div class="flex items-center gap-3">
		<div
			class={cn(
				'flex size-5 shrink-0 items-center justify-center rounded-full text-xs',
				installed
					? 'bg-green-100 text-green-600 dark:bg-green-900/40 dark:text-green-400'
					: 'bg-primary/10 text-foreground'
			)}
		>
			{#if installed}
				<CheckIcon class="size-3" />
			{:else}
				{order}
			{/if}
		</div>
		<div class="flex-1">
			<span class={cn('text-sm', installed && 'text-muted-foreground line-through')}>{label}</span>
			{#if installed}
				<span class="ml-1 text-xs text-green-600 dark:text-green-400">Kurulu</span>
			{:else if note}
				<span class="text-muted-foreground ml-1 text-xs">{note}</span>
			{/if}
		</div>
	</div>
{/snippet}

{#snippet progressBlock(tracker: DownloadTracker, barClass: string)}
	{#if tracker.active || tracker.percent > 0}
		<div class="mb-6">
			<Progress value={clampPercent(tracker.percent)} class={cn('mb-2', barClass)} />
			<p class="text-muted-foreground text-xs">
				{tracker.status}
				{#if tracker.percent > 0 && tracker.percent < 100}
					({tracker.percent}%)
				{/if}
			</p>
		</div>
	{/if}
{/snippet}

{#snippet errorBlock()}
	{#if error}
		<Alert.Root variant="destructive" class="border-destructive/30 bg-destructive/5 mb-4">
			<TriangleAlertIcon />
			<Alert.Description class="text-xs break-words">{error}</Alert.Description>
		</Alert.Root>
	{/if}
{/snippet}

<div class="bg-background text-foreground flex h-screen w-screen items-center justify-center">
	<div class="w-full max-w-md px-8">
		<!-- Adım göstergesi -->
		<div class="mb-10 flex items-center justify-center gap-1.5">
			{#each { length: totalSteps }, i (i)}
				<div
					class={cn(
						'h-1 rounded-full transition-all duration-300',
						i < getStepNumber(currentStep) ? 'bg-primary w-8' : 'bg-muted w-6'
					)}
				></div>
			{/each}
		</div>

		{#if currentStep === 'welcome'}
			<div class="text-center">
				<h1 class="mb-2 text-2xl font-bold">Katip'e Hoş Geldiniz</h1>
				<p class="text-muted-foreground mb-4 text-sm leading-relaxed">
					Katip, AI destekli Türkçe metin düzeltme aracıdır. Başlamak için birkaç bileşenin
					kurulması gerekiyor.
				</p>

				{#if setupInfo.hardwareSummary}
					<div class="mb-4 rounded-lg border p-3 text-left">
						<p class="mb-1 text-xs font-medium">Cihazınız</p>
						<p class="text-muted-foreground text-xs">{setupInfo.hardwareSummary}</p>
						{#if setupInfo.recommendedBackend}
							<p class="text-muted-foreground mt-1 text-[11px]">
								Önerilen backend: {setupInfo.recommendedBackend.toUpperCase()}
							</p>
						{/if}
						<p class="text-muted-foreground mt-1 text-[11px]">
							Önerilen model: {setupInfo.defaultModelName} ({setupInfo.defaultModelSize})
						</p>
					</div>
				{/if}

				<div class="bg-muted/50 mb-8 space-y-2.5 rounded-lg p-4 text-left">
					{@render checklistRow(
						setupInfo.llamaInstalled,
						'1',
						`llama-server ${setupInfo.zipExists ? '(arşiv mevcut, açılacak)' : ''}`.trim(),
						''
					)}
					{@render checklistRow(
						setupInfo.modelInstalled,
						needsLlama ? '2' : '1',
						`${setupInfo.defaultModelName || 'Varsayılan Model'} (${setupInfo.defaultModelSize || '~4.5 GB'})`,
						setupInfo.modelPartialBytes > 0
							? `${formatBytes(setupInfo.modelPartialBytes)} indirilmiş`
							: ''
					)}
				</div>

				<Button class="w-full" size="lg" onclick={nextAfterWelcome}>Kuruluma Başla</Button>
				<Button class="text-muted-foreground mt-3 w-full" variant="ghost" onclick={onSkip}>
					Şimdi değil, daha sonra kur
				</Button>
			</div>
		{:else if currentStep === 'llama'}
			<div class="text-center">
				<h1 class="mb-2 text-xl font-bold">llama-server Kurulumu</h1>
				<p class="text-muted-foreground mb-6 text-sm leading-relaxed">
					{#if setupInfo.zipExists}
						Arşiv dosyası mevcut. Dosyalar çıkarılacak.
					{:else}
						llama-server GitHub'dan indirilecek (~37 MB).
					{/if}
				</p>

				{@render progressBlock(llama, 'h-2')}
				{@render errorBlock()}

				{#if !llama.active && llama.percent < 100}
					<Button class="w-full" size="lg" onclick={handleLlamaSetup}>
						{setupInfo.zipExists ? 'Arşivi Aç' : 'İndir ve Kur'}
					</Button>
					<Button class="text-muted-foreground mt-3 w-full" variant="ghost" onclick={onSkip}>
						Sonra Yap
					</Button>
				{/if}
			</div>
		{:else if currentStep === 'model'}
			<div class="text-center">
				<h1 class="mb-2 text-xl font-bold">Model İndirme</h1>
				<p class="text-muted-foreground mb-6 text-sm leading-relaxed">
					{setupInfo.defaultModelName || 'Varsayılan model'} indiriliyor ({setupInfo.defaultModelSize ||
						'~4.5 GB'}).
					{#if setupInfo.modelPartialBytes > 0}
						<br /><span class="text-foreground">
							{formatBytes(setupInfo.modelPartialBytes)} daha önce indirilmiş, kaldığı yerden devam
							edilecek.
						</span>
					{/if}
				</p>

				{@render progressBlock(model, 'h-2.5')}
				{@render errorBlock()}

				{#if !model.active && model.percent < 100}
					<Button class="w-full" size="lg" onclick={handleModelSetup}>
						{setupInfo.modelPartialBytes > 0 ? 'Kaldığı Yerden Devam Et' : 'İndirmeye Başla'}
					</Button>
					<Button class="text-muted-foreground mt-3 w-full" variant="ghost" onclick={onSkip}>
						Sonra Yap
					</Button>
				{/if}
			</div>
		{:else if currentStep === 'done'}
			<div class="text-center">
				<div
					class="mx-auto mb-4 flex size-14 items-center justify-center rounded-full bg-green-100 text-green-600 dark:bg-green-900/40 dark:text-green-400"
				>
					<CheckIcon class="size-7" />
				</div>
				<h1 class="mb-2 text-xl font-bold">Kurulum Tamamlandı!</h1>
				<p class="text-muted-foreground mb-8 text-sm leading-relaxed">
					Katip kullanıma hazır. Metin yazın ve AI ile düzeltme yapın.
				</p>
				<Button class="w-full" size="lg" onclick={onComplete}>Kullanmaya Başla</Button>
			</div>
		{/if}
	</div>
</div>
