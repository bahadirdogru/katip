<script lang="ts">
	// İpucu balonlu düğme: etiket + klavye kısayolu + (varsa) Markdown/öğretici ipucu.
	// Devre dışıyken de ipucu görünsün diye tetikleyici bir sarmalayıcıya taşınır.
	import { mergeProps } from 'bits-ui';
	import { Button, type ButtonProps } from '$lib/components/ui/button';
	import * as Tooltip from '$lib/components/ui/tooltip';

	type Props = ButtonProps & {
		label: string;
		shortcut?: string;
		tip?: string;
		active?: boolean;
		side?: 'top' | 'bottom' | 'left' | 'right';
	};

	let {
		label,
		shortcut,
		tip,
		active,
		side = 'bottom',
		disabled = false,
		variant = 'ghost',
		size = 'icon-sm',
		class: className,
		children,
		...rest
	}: Props = $props();
</script>

<Tooltip.Root>
	<Tooltip.Trigger>
		{#snippet child({ props })}
			{#if disabled}
				<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
				<span {...props} tabindex={-1} class="inline-flex shrink-0">
					<Button {variant} {size} class={className} disabled aria-label={label} {...rest}>
						{@render children?.()}
					</Button>
				</span>
			{:else}
				<Button
					{variant}
					{size}
					class={className}
					aria-label={label}
					aria-pressed={active}
					{...mergeProps(props, rest)}
				>
					{@render children?.()}
				</Button>
			{/if}
		{/snippet}
	</Tooltip.Trigger>
	<Tooltip.Content {side} sideOffset={6}>
		<div class="flex flex-col gap-0.5">
			<div class="flex items-center gap-2">
				<span>{label}</span>
				{#if shortcut}
					<kbd class="font-mono text-[10px] opacity-70">{shortcut}</kbd>
				{/if}
			</div>
			{#if tip}
				<span class="text-[10px] opacity-70">{tip}</span>
			{/if}
		</div>
	</Tooltip.Content>
</Tooltip.Root>
