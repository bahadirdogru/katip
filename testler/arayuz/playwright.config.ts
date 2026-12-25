import { defineConfig } from '@playwright/test';

// Tek uygulama penceresi paylaşıldığı için testler sırayla, tek işçiyle çalışır.
export default defineConfig({
	testDir: '.',
	testMatch: '*.spec.ts',
	fullyParallel: false,
	workers: 1,
	retries: 0,
	// Uygulama hiç açılamıyorsa her test ayrı ayrı beklemesin.
	maxFailures: 5,
	timeout: 60_000,
	expect: { timeout: 10_000 },
	reporter: [
		['list'],
		['html', { outputFolder: '../../src-tauri/target/e2e/rapor', open: 'never' }],
		// Geçen, atlanan ve başarısız test sayıları karneye buradan girer (tools/olcum.mjs).
		['json', { outputFile: '../../src-tauri/target/e2e/olcum/arayuz-testleri.json' }]
	],
	outputDir: '../../src-tauri/target/e2e/sonuc',
	use: { actionTimeout: 10_000 }
});
