export function formatBytes(bytes: number): string {
	if (bytes >= 1_000_000_000) return (bytes / 1_073_741_824).toFixed(1) + ' GB';
	if (bytes >= 1_000_000) return (bytes / 1_048_576).toFixed(bytes < 10_000_000 ? 1 : 0) + ' MB';
	return (bytes / 1024).toFixed(0) + ' KB';
}

/** Tauri komutları hata durumunda düz string ile reddedilir; diğer durumları da metne çevirir. */
export function errText(e: unknown): string {
	if (typeof e === 'string') return e;
	if (e instanceof Error) return e.message;
	return String(e);
}

export function clampPercent(p: number): number {
	if (!Number.isFinite(p)) return 0;
	return Math.max(0, Math.min(100, p));
}
