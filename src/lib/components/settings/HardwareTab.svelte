<script lang="ts">
	import RefreshCwIcon from '@lucide/svelte/icons/refresh-cw';
	import { Button } from '$lib/components/ui/button';
	import { formatBytes } from './format';
	import type { SettingsController } from './settingsController.svelte';

	interface Props {
		ctrl: SettingsController;
	}

	let { ctrl }: Props = $props();

	let refreshing = $state(false);

	async function refresh() {
		refreshing = true;
		try {
			await ctrl.handleRefreshHardware();
			await ctrl.loadDiskUsage();
		} finally {
			refreshing = false;
		}
	}

	let hw = $derived(ctrl.hardwareProfile);
</script>

<div class="space-y-6">
	<section>
		<div class="mb-2 flex items-center justify-between">
			<h3 class="text-sm font-medium">Donanım Profili</h3>
			<Button size="xs" variant="ghost" onclick={refresh} disabled={refreshing}>
				<RefreshCwIcon class={refreshing ? 'animate-spin' : ''} />
				Yenile
			</Button>
		</div>
		{#if hw}
			<dl class="divide-border divide-y rounded-lg border text-sm">
				<div class="flex items-center justify-between gap-4 px-3 py-2">
					<dt class="text-muted-foreground">RAM</dt>
					<dd>{formatBytes(hw.totalRAMBytes)} ({formatBytes(hw.availableRAMBytes)} boş)</dd>
				</div>
				<div class="flex items-center justify-between gap-4 px-3 py-2">
					<dt class="text-muted-foreground">CPU</dt>
					<dd>{hw.cpuCores} çekirdek</dd>
				</div>
				<div class="flex items-center justify-between gap-4 px-3 py-2">
					<dt class="text-muted-foreground">Backend</dt>
					<dd>{hw.recommendedBackend.toUpperCase()}</dd>
				</div>
				{#if hw.gpus?.length}
					{#each hw.gpus as gpu, i (gpu.id || i)}
						<div class="flex items-center justify-between gap-4 px-3 py-2">
							<dt class="text-muted-foreground">GPU{hw.gpus.length > 1 ? ` ${i + 1}` : ''}</dt>
							<dd class="text-right">{gpu.name} ({gpu.vramMB} MB)</dd>
						</div>
					{/each}
				{:else}
					<div class="flex items-center justify-between gap-4 px-3 py-2">
						<dt class="text-muted-foreground">GPU</dt>
						<dd>
							{hw.recommendedBackend === 'metal' ? 'Apple Silicon (Metal)' : 'Yok (CPU modu)'}
						</dd>
					</div>
				{/if}
				{#if hw.platform || hw.arch}
					<div class="flex items-center justify-between gap-4 px-3 py-2">
						<dt class="text-muted-foreground">Platform</dt>
						<dd>{[hw.platform, hw.arch].filter(Boolean).join(' / ')}</dd>
					</div>
				{/if}
			</dl>
		{:else}
			<p class="text-muted-foreground text-sm">Donanım bilgisi alınamadı.</p>
		{/if}
	</section>

	{#if ctrl.diskUsage}
		<section>
			<h3 class="mb-2 text-sm font-medium">Disk Kullanımı</h3>
			<p class="text-muted-foreground text-sm">
				Disk: {ctrl.diskUsage.modelCount} model, {formatBytes(ctrl.diskUsage.totalBytes)}
			</p>
		</section>
	{/if}
</div>
