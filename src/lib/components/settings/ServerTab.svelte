<script lang="ts">
	import DownloadIcon from '@lucide/svelte/icons/download';
	import PackageOpenIcon from '@lucide/svelte/icons/package-open';
	import PlayIcon from '@lucide/svelte/icons/play';
	import SquareIcon from '@lucide/svelte/icons/square';
	import TerminalIcon from '@lucide/svelte/icons/terminal';
	import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';
	import * as Alert from '$lib/components/ui/alert';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { Progress } from '$lib/components/ui/progress';
	import * as Select from '$lib/components/ui/select';
	import { Switch } from '$lib/components/ui/switch';
	import { cn } from '$lib/utils';
	import type { ServerErrorType, SettingsController } from './settingsController.svelte';

	interface Props {
		ctrl: SettingsController;
	}

	let { ctrl }: Props = $props();

	const backends = [
		{ value: 'auto', label: 'Otomatik' },
		{ value: 'cuda', label: 'CUDA' },
		{ value: 'vulkan', label: 'Vulkan' },
		{ value: 'metal', label: 'Metal' },
		{ value: 'cpu', label: 'CPU' }
	];

	let backendLabel = $derived(
		backends.find((b) => b.value === ctrl.backend)?.label ?? ctrl.backend.toUpperCase()
	);

	const errorBanners: Record<ServerErrorType, { title: string; hint: string; class: string }> = {
		ram: {
			title: 'Bellek yetersiz',
			hint: 'Model belleğe sığmadı. Model Merkezi\'nden daha küçük bir model seçmeyi deneyin.',
			class:
				'border-amber-300 bg-amber-50 text-amber-800 dark:border-amber-500/40 dark:bg-amber-950/40 dark:text-amber-200'
		},
		model: {
			title: 'Model yüklenemedi',
			hint: 'Model dosyası bozuk veya eksik olabilir. Modeli silip yeniden indirmeyi deneyin.',
			class:
				'border-red-300 bg-red-50 text-red-800 dark:border-red-500/40 dark:bg-red-950/40 dark:text-red-200'
		},
		port: {
			title: 'Port kullanımda',
			hint: 'Gelişmiş sekmesinden farklı bir port seçin veya portu kullanan uygulamayı kapatın.',
			class:
				'border-amber-300 bg-amber-50 text-amber-800 dark:border-amber-500/40 dark:bg-amber-950/40 dark:text-amber-200'
		},
		generic: {
			title: 'Sunucu hatası',
			hint: '',
			class:
				'border-red-300 bg-red-50 text-red-800 dark:border-red-500/40 dark:bg-red-950/40 dark:text-red-200'
		}
	};

	let banner = $derived(ctrl.errorType ? errorBanners[ctrl.errorType] : null);
	let status = $derived(ctrl.serverStatus);
</script>

<div class="space-y-6">
	<section>
		<h3 class="mb-2 text-sm font-medium">LLM Sunucu Durumu</h3>
		<div class="bg-muted/50 flex items-center gap-3 rounded-lg p-3">
			{#if status}
				<div
					class={cn(
						'size-2.5 shrink-0 rounded-full',
						status.healthy
							? 'bg-green-500'
							: status.running
								? 'animate-pulse bg-amber-500'
								: 'bg-red-400'
					)}
				></div>
				<span class="text-sm">
					{status.healthy ? 'Çalışıyor' : status.running ? 'Model yükleniyor...' : 'Durdurulmuş'}
				</span>
				<span class="text-muted-foreground ml-auto truncate text-xs">{status.endpoint}</span>
			{:else}
				<span class="text-muted-foreground text-sm">Durum bilinmiyor</span>
			{/if}
		</div>

		{#if banner}
			<Alert.Root class={cn('mt-2', banner.class)}>
				<TriangleAlertIcon />
				<Alert.Title>{banner.title}</Alert.Title>
				<Alert.Description class="text-current/90 text-xs">
					<p class="break-words whitespace-pre-wrap">{ctrl.errorDetail}</p>
					{#if banner.hint}
						<p>{banner.hint}</p>
					{/if}
				</Alert.Description>
			</Alert.Root>
		{/if}

		<div class="mt-2 flex flex-wrap gap-2">
			<Button size="sm" onclick={() => ctrl.handleStart()} disabled={status?.running}>
				<PlayIcon />
				Başlat
			</Button>
			<Button
				size="sm"
				variant="destructive"
				onclick={() => ctrl.handleStop()}
				disabled={!status?.running}
			>
				<SquareIcon />
				Durdur
			</Button>
			<Button size="sm" variant="ghost" onclick={() => ctrl.toggleLog()}>
				<TerminalIcon />
				{ctrl.showLog ? 'Logu Gizle' : 'Sunucu Logu'}
			</Button>
		</div>
		{#if ctrl.showLog}
			<pre
				class="bg-muted text-muted-foreground mt-2 max-h-40 overflow-y-auto rounded-md border p-2 font-mono text-[11px] whitespace-pre-wrap">{ctrl.serverLog ||
					'Henüz log yok...'}</pre>
		{/if}
	</section>

	<section>
		<h3 class="mb-2 text-sm font-medium">llama-server Kurulumu</h3>
		<div class="bg-muted/50 space-y-2 rounded-lg p-3">
			<div class="flex items-center gap-2">
				<div
					class={cn('size-2.5 rounded-full', ctrl.llamaInstalled ? 'bg-green-500' : 'bg-red-400')}
				></div>
				<span class="text-sm">{ctrl.llamaInstalled ? 'Kurulu' : 'Bulunamadı'}</span>
			</div>
			{#if ctrl.llamaInstalled}
				<p class="text-muted-foreground text-xs break-all">{ctrl.llamaPath}</p>
			{/if}
			<div class="flex flex-wrap gap-2">
				{#if ctrl.llamaZipExists}
					<Button
						size="sm"
						variant="outline"
						onclick={() => ctrl.handleReextract()}
						disabled={ctrl.extracting || ctrl.llamaDownload.active}
					>
						<PackageOpenIcon />
						{ctrl.extracting ? 'Çıkarılıyor...' : 'Arşivi Aç'}
					</Button>
				{/if}
				<Button
					size="sm"
					variant="outline"
					onclick={() => ctrl.handleDownload()}
					disabled={ctrl.llamaDownload.active || ctrl.extracting}
				>
					<DownloadIcon />
					{ctrl.llamaDownload.active ? 'İndiriliyor...' : 'llama-server İndir'}
				</Button>
			</div>
			{#if ctrl.llamaDownload.active}
				<Progress value={ctrl.llamaDownload.percent} class="h-2" />
				<p class="text-muted-foreground text-xs">{ctrl.llamaDownload.status}</p>
			{:else if ctrl.llamaDownload.error}
				<p class="text-destructive text-xs">Hata: {ctrl.llamaDownload.error}</p>
			{/if}
		</div>
	</section>

	<section>
		<h3 class="mb-2 text-sm font-medium">Motor Ayarları</h3>
		<div class="grid grid-cols-2 gap-3">
			<div class="space-y-1.5">
				<Label for="backend" class="text-muted-foreground text-xs font-normal">Backend</Label>
				<Select.Root type="single" bind:value={ctrl.backend}>
					<Select.Trigger id="backend" class="w-full">{backendLabel}</Select.Trigger>
					<Select.Content>
						{#each backends as b (b.value)}
							<Select.Item value={b.value} label={b.label} />
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div class="space-y-1.5">
				<Label for="gpuLayers" class="text-muted-foreground text-xs font-normal">
					GPU Katmanları
				</Label>
				<Input id="gpuLayers" type="number" bind:value={ctrl.gpuLayers} min={-1} />
			</div>
		</div>
		<div class="mt-4 flex items-center gap-2">
			<Switch id="autoStartLLM" bind:checked={ctrl.autoStartLLM} />
			<Label for="autoStartLLM" class="font-normal">Açılışta AI sunucusunu otomatik başlat</Label>
		</div>
	</section>
</div>
