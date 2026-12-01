import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

/** @type {import('@sveltejs/kit').Config} */
const config = {
	preprocess: vitePreprocess(),
	compilerOptions: { runes: true },
	kit: {
		// Tauri: SSR yok, tek sayfalık statik çıktı
		adapter: adapter({ fallback: 'index.html' })
	}
};

export default config;
