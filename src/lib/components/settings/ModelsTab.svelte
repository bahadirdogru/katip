<script lang="ts">
	import DownloadIcon from '@lucide/svelte/icons/download';
	import SearchIcon from '@lucide/svelte/icons/search';
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Progress } from '$lib/components/ui/progress';
	import { cn } from '$lib/utils';
	import DilBilgisiModeli from './DilBilgisiModeli.svelte';
	import { formatBytes } from './format';
	import type { SettingsController } from './settingsController.svelte';

	interface Props {
		ctrl: SettingsController;
	}

	let { ctrl }: Props = $props();

	/** Silme onayı bekleyen modelin kimliği. */
	let pendingDeleteID = $state('');

	function fitLabel(status: string | undefined): { text: string; class: string } {
		switch (status) {
			case 'fits':
				return {
					text: 'Sığar',
					class: 'bg-green-100 text-green-700 dark:bg-green-900/40 dark:text-green-300'
				};
			case 'may_be_slow':
				return {
					text: 'Yavaş olabilir',
					class: 'bg-amber-100 text-amber-700 dark:bg-amber-900/40 dark:text-amber-300'
				};
			case 'wont_fit':
				return {
					text: 'Sığmaz',
					class: 'bg-red-100 text-red-700 dark:bg-red-900/40 dark:text-red-300'
				};
			default:
				return { text: '', class: '' };
		}
	}

	function quantLabel(tier: string | undefined): string {
		switch (tier) {
			case 'small':
				return 'Küçük';
			case 'balanced':
				return 'Dengeli';
			case 'large':
				return 'Büyük';
			default:
				return '';
		}
	}

	async function confirmDelete(id: string) {
		pendingDeleteID = '';
		await ctrl.handleDeleteModel(id);
	}

	function onRepoKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			e.preventDefault();
			void ctrl.handleHFSearch();
		}
	}
</script>

<div class="space-y-6">
	<DilBilgisiModeli />

	<section>
		<div class="mb-1 flex items-baseline justify-between gap-2">
			<h3 class="text-sm font-medium">GGUF Model Kataloğu</h3>
			{#if ctrl.diskUsage}
				<span class="text-muted-foreground text-xs">
					Disk: {ctrl.diskUsage.modelCount} model, {formatBytes(ctrl.diskUsage.totalBytes)}
				</span>
			{/if}
		</div>
		<p class="text-muted-foreground mb-3 text-xs">
			Uygunluk rozeti donanımınıza göre hesaplanır. İndirdikten sonra "Kullan" ile aktif modeli
			değiştirin.
		</p>
		<div class="space-y-2">
			{#each ctrl.catalog as model (model.id)}
				{@const isInstalled = ctrl.installedModelIDs.includes(model.id)}
				{@const isActive = ctrl.isActiveModel(model)}
				{@const isThisDownloading = ctrl.isModelDownloading(model)}
				{@const fit = fitLabel(model.fitStatus)}
				{@const quant = quantLabel(model.quantTier)}
				<div
					class={cn(
						'rounded-lg border p-3 transition-colors',
						isActive
							? 'border-foreground/30 bg-muted/60'
							: isInstalled
								? 'border-green-500/30 bg-green-500/5'
								: 'border-border'
					)}
				>
					<div class="flex items-start justify-between gap-3">
						<div class="min-w-0 flex-1">
							<div class="flex flex-wrap items-center gap-1.5">
								<span class="text-sm font-medium">{model.name}</span>
								{#if isActive}
									<Badge>Aktif</Badge>
								{/if}
								{#if model.isDefault}
									<Badge variant="outline">Varsayılan</Badge>
								{/if}
								{#if fit.text}
									<Badge variant="secondary" class={fit.class}>{fit.text}</Badge>
								{/if}
								{#if quant}
									<Badge variant="secondary">{quant}</Badge>
								{/if}
								<Badge variant="secondary">{model.sizeLabel}</Badge>
								<Badge
									variant="secondary"
									class={model.language === 'Türkçe'
										? 'bg-blue-100 text-blue-700 dark:bg-blue-900/40 dark:text-blue-300'
										: ''}
								>
									{model.language}
								</Badge>
							</div>
							<p class="text-muted-foreground mt-1 text-xs">{model.description}</p>
						</div>
						<div class="flex shrink-0 flex-col items-end gap-1">
							{#if isInstalled}
								{#if pendingDeleteID === model.id}
									<span class="text-muted-foreground max-w-36 text-right text-[11px] leading-tight">
										Bu modeli silmek istediğinize emin misiniz?
									</span>
									<div class="flex gap-1">
										<Button size="xs" variant="destructive" onclick={() => confirmDelete(model.id)}>
											Sil
										</Button>
										<Button size="xs" variant="ghost" onclick={() => (pendingDeleteID = '')}>
											Vazgeç
										</Button>
									</div>
								{:else}
									{#if !isActive}
										<Button size="xs" onclick={() => ctrl.handleSelectModel(model.id)}>Kullan</Button>
									{/if}
									<Button
										size="xs"
										variant="ghost"
										class="text-destructive hover:text-destructive hover:bg-destructive/10"
										onclick={() => (pendingDeleteID = model.id)}
									>
										Sil
									</Button>
								{/if}
							{:else if isThisDownloading}
								<span class="text-muted-foreground text-xs tabular-nums">
									%{ctrl.modelDownload.percent}
								</span>
							{:else}
								<Button
									size="sm"
									variant="outline"
									onclick={() => ctrl.handleModelDownload(model.id)}
									disabled={ctrl.modelDownload.active ||
										ctrl.llamaDownload.active ||
										model.fitStatus === 'wont_fit'}
								>
									<DownloadIcon />
									İndir
								</Button>
							{/if}
						</div>
					</div>
					{#if isThisDownloading}
						<div class="mt-2 space-y-1">
							<Progress value={ctrl.modelDownload.percent} />
							<p class="text-muted-foreground text-[11px]">{ctrl.modelDownload.status}</p>
						</div>
					{/if}
				</div>
			{/each}
		</div>
	</section>

	<section>
		<h3 class="mb-2 text-sm font-medium">HuggingFace'den İçe Aktar</h3>
		<div class="mb-2 flex gap-2">
			<Input
				type="text"
				bind:value={ctrl.hfRepoID}
				placeholder="ör: TheBloke/Mistral-7B-GGUF"
				aria-label="HuggingFace depo kimliği"
				class="flex-1"
				onkeydown={onRepoKeydown}
			/>
			<Button variant="outline" onclick={() => ctrl.handleHFSearch()} disabled={ctrl.hfLoading}>
				<SearchIcon />
				{ctrl.hfLoading ? 'Aranıyor...' : 'Ara'}
			</Button>
		</div>
		{#if ctrl.hfError}
			<p class="text-destructive mb-2 text-xs">{ctrl.hfError}</p>
		{/if}
		{#if ctrl.hasUnlistedModelDownload}
			<div class="mb-2 space-y-1 rounded-md border p-2">
				<div class="flex items-center justify-between gap-2 text-xs">
					<span class="truncate">
						{ctrl.modelDownloadID.startsWith('hf:')
							? ctrl.modelDownloadID.slice(3)
							: 'Model indiriliyor'}
					</span>
					<span class="text-muted-foreground shrink-0 tabular-nums">
						%{ctrl.modelDownload.percent}
					</span>
				</div>
				<Progress value={ctrl.modelDownload.percent} />
				<p class="text-muted-foreground text-[11px]">{ctrl.modelDownload.status}</p>
			</div>
		{/if}
		{#if ctrl.hfFiles.length > 0}
			<div class="max-h-40 space-y-1 overflow-y-auto rounded-md border p-2">
				{#each ctrl.hfFiles as f (f.filename)}
					<div class="flex items-center justify-between gap-2 text-xs">
						<span class="flex-1 truncate">{f.filename} ({formatBytes(f.size)})</span>
						<Button
							size="xs"
							variant="outline"
							class="shrink-0"
							onclick={() => ctrl.handleHFDownload(f.filename)}
							disabled={ctrl.modelDownload.active}
						>
							İndir
						</Button>
					</div>
				{/each}
			</div>
		{/if}
	</section>
</div>
