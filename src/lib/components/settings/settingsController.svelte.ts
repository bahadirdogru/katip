import {
	checkLlamaServer,
	deleteModel,
	downloadHuggingFaceModel,
	downloadLlamaServer,
	downloadLlamaServerForBackend,
	downloadModel,
	getConfig,
	getDiskUsage,
	getHardwareProfile,
	getInstalledModels,
	getLlmStatus,
	getModelCatalog,
	getServerLog,
	listHuggingFaceGguf,
	reextractLlamaServer,
	refreshHardwareProfile,
	selectModel,
	startLlmServer,
	stopLlmServer,
	updateConfig,
	type AppConfig,
	type DiskUsage,
	type HardwareProfile,
	type HfRepoFile,
	type LlmStatus,
	type ModelInfo
} from '$lib/api';
import { DownloadTracker } from './downloadTracker.svelte';
import { errText } from './format';

export type ServerErrorType = 'ram' | 'model' | 'port' | 'generic';

export const SETTINGS_TABS = ['models', 'server', 'hardware', 'appearance', 'advanced'] as const;
export type SettingsTab = (typeof SETTINGS_TABS)[number];

export function isSettingsTab(v: string): v is SettingsTab {
	return (SETTINGS_TABS as readonly string[]).includes(v);
}

const STATUS_POLL_MS = 3000;

function num(value: unknown, fallback: number): number {
	const n = typeof value === 'number' ? value : Number(value);
	return value === null || value === '' || !Number.isFinite(n) ? fallback : n;
}

/** Ayarlar diyaloğunun tüm durumu ve işlemleri; sekme bileşenleri bunu paylaşır. */
export class SettingsController {
	// --- Yapılandırma (AppConfig) ---
	modelPath = $state('');
	serverBinary = $state('');
	serverHost = $state('127.0.0.1');
	serverPort = $state(8089);
	ctxSize = $state(4096);
	threads = $state(4);
	systemPrompt = $state('');
	gpuLayers = $state(-1);
	backend = $state('auto');
	autoStartLLM = $state(true);
	huggingFaceToken = $state('');

	// --- Genel ---
	activeTab = $state<SettingsTab>('models');
	saving = $state(false);
	statusMessage = $state('');
	statusIsError = $state(false);

	// --- Donanım / disk ---
	hardwareProfile = $state<HardwareProfile | null>(null);
	diskUsage = $state<DiskUsage | null>(null);

	// --- Sunucu ---
	serverStatus = $state<LlmStatus | null>(null);
	serverLog = $state('');
	showLog = $state(false);
	errorType = $state<ServerErrorType | null>(null);
	errorDetail = $state('');

	// --- llama-server kurulumu ---
	llamaInstalled = $state(false);
	llamaPath = $state('');
	llamaZipExists = $state(false);
	extracting = $state(false);
	readonly llamaDownload = new DownloadTracker('llama', {
		onDone: () => {
			void this.#afterLlamaDownload();
		},
		onError: (message) => this.setStatus('Hata: ' + message, true)
	});

	// --- Modeller ---
	catalog = $state<ModelInfo[]>([]);
	installedModelIDs = $state<string[]>([]);
	/** Katalog kimliği veya HuggingFace indirmeleri için `hf:<dosya adı>`. */
	modelDownloadID = $state('');
	readonly modelDownload = new DownloadTracker('model', {
		onDone: () => {
			void this.#afterModelDownload();
		},
		onError: (message) => this.setStatus('Hata: ' + message, true)
	});

	// --- HuggingFace ---
	hfRepoID = $state('');
	hfFiles = $state<HfRepoFile[]>([]);
	hfLoading = $state(false);
	hfError = $state('');

	#statusTimer: ReturnType<typeof setInterval> | null = null;
	#stopRefreshTimer: ReturnType<typeof setTimeout> | null = null;
	/** Başlatma sonrası "hazır / kapandı" geçişini bekliyor muyuz? */
	#watchingStartup = false;
	#session = 0;

	// ------------------------------------------------------------------ yaşam döngüsü

	/** Diyalog açıldığında: her şeyi yükle, durum takibini ve indirme dinleyicilerini başlat. */
	open(): void {
		const session = ++this.#session;
		void this.loadConfig();
		void this.checkLlama();
		void this.loadCatalog();
		void this.loadHardware();
		void this.loadDiskUsage();
		void this.llamaDownload.attach();
		void this.modelDownload.attach();

		void this.refreshStatus().then(() => {
			if (session !== this.#session) return;
			const s = this.serverStatus;
			if (!s) return;
			if (s.running && !s.healthy) this.#watchingStartup = true;
			else if (!s.running && s.lastError) this.parseServerError(s.lastError);
		});

		this.#stopStatusPoll();
		this.#statusTimer = setInterval(() => void this.#statusTick(session), STATUS_POLL_MS);
	}

	/** Diyalog kapandığında / bileşen yok edildiğinde. */
	close(): void {
		this.#session++;
		this.#stopStatusPoll();
		if (this.#stopRefreshTimer) {
			clearTimeout(this.#stopRefreshTimer);
			this.#stopRefreshTimer = null;
		}
		this.#watchingStartup = false;
		this.llamaDownload.detach();
		this.modelDownload.detach();
	}

	setStatus(message: string, isError = false): void {
		this.statusMessage = message;
		this.statusIsError = isError;
	}

	// ------------------------------------------------------------------ yapılandırma

	buildConfig(): AppConfig {
		return {
			modelPath: this.modelPath,
			serverBinary: this.serverBinary,
			serverHost: this.serverHost,
			serverPort: num(this.serverPort, 8089),
			ctxSize: num(this.ctxSize, 4096),
			threads: num(this.threads, 4),
			systemPrompt: this.systemPrompt,
			gpuLayers: num(this.gpuLayers, -1),
			backend: this.backend,
			autoStartLLM: this.autoStartLLM,
			huggingFaceToken: this.huggingFaceToken
		};
	}

	async loadConfig(): Promise<void> {
		try {
			const cfg = await getConfig();
			if (cfg) {
				this.modelPath = cfg.modelPath || '';
				this.serverBinary = cfg.serverBinary || '';
				this.serverHost = cfg.serverHost || '127.0.0.1';
				this.serverPort = cfg.serverPort || 8089;
				this.ctxSize = cfg.ctxSize || 4096;
				this.threads = cfg.threads || 4;
				this.systemPrompt = cfg.systemPrompt || '';
				this.gpuLayers = cfg.gpuLayers ?? -1;
				this.backend = cfg.backend || 'auto';
				this.autoStartLLM = cfg.autoStartLLM ?? true;
				this.huggingFaceToken = cfg.huggingFaceToken || '';
			}
		} catch (e) {
			console.error('Ayarlar yüklenemedi:', e);
		}
	}

	async handleSave(): Promise<void> {
		this.saving = true;
		this.setStatus('');
		try {
			await updateConfig(this.buildConfig());
			this.setStatus('Ayarlar kaydedildi.');
		} catch (e) {
			this.setStatus('Hata: ' + errText(e), true);
		} finally {
			this.saving = false;
		}
	}

	// ------------------------------------------------------------------ llama-server kurulumu

	async checkLlama(): Promise<void> {
		try {
			const info = await checkLlamaServer();
			this.llamaInstalled = info.installed ?? false;
			this.llamaPath = info.path ?? '';
			this.llamaZipExists = info.zipExists ?? false;
			if (this.llamaInstalled && !this.serverBinary) {
				this.serverBinary = this.llamaPath;
			}
		} catch {
			this.llamaInstalled = false;
		}
	}

	async handleReextract(): Promise<void> {
		this.extracting = true;
		this.setStatus('');
		try {
			await reextractLlamaServer();
			this.setStatus('DLL dosyaları başarıyla çıkarıldı!');
			await this.checkLlama();
			await this.loadConfig();
		} catch (e) {
			this.setStatus('Çıkarma hatası: ' + errText(e), true);
		} finally {
			this.extracting = false;
		}
	}

	async handleDownload(): Promise<void> {
		this.llamaDownload.begin('Başlatılıyor...');
		try {
			const resolvedBackend = this.backend === 'auto' ? '' : this.backend;
			if (resolvedBackend && resolvedBackend !== 'cpu') {
				await downloadLlamaServerForBackend(resolvedBackend);
			} else {
				await downloadLlamaServer();
			}
			this.llamaDownload.started();
		} catch (e) {
			this.llamaDownload.fail(errText(e));
		}
	}

	async #afterLlamaDownload(): Promise<void> {
		await this.checkLlama();
		await this.loadConfig();
	}

	// ------------------------------------------------------------------ donanım / disk

	async loadHardware(): Promise<void> {
		try {
			this.hardwareProfile = await getHardwareProfile();
		} catch {
			this.hardwareProfile = null;
		}
	}

	async loadDiskUsage(): Promise<void> {
		try {
			this.diskUsage = await getDiskUsage();
		} catch {
			this.diskUsage = null;
		}
	}

	async handleRefreshHardware(): Promise<void> {
		try {
			this.hardwareProfile = await refreshHardwareProfile();
			await this.loadCatalog();
		} catch {
			/* ignore */
		}
	}

	// ------------------------------------------------------------------ modeller

	async loadCatalog(): Promise<void> {
		try {
			this.catalog = (await getModelCatalog()) ?? [];
			this.installedModelIDs = (await getInstalledModels()) ?? [];
		} catch (e) {
			console.error('Katalog yüklenemedi:', e);
		}
	}

	isActiveModel(model: ModelInfo): boolean {
		if (!this.modelPath) return false;
		return this.modelPath.endsWith(model.filename);
	}

	isModelDownloading(model: ModelInfo): boolean {
		return (
			this.modelDownload.active &&
			(this.modelDownloadID === model.id || this.modelDownloadID === 'hf:' + model.filename)
		);
	}

	/** Süren indirme katalogdaki hiçbir kartla eşleşmiyor mu? (HF dosyası veya devralınan indirme) */
	get hasUnlistedModelDownload(): boolean {
		return this.modelDownload.active && !this.catalog.some((m) => this.isModelDownloading(m));
	}

	async handleSelectModel(id: string): Promise<void> {
		this.setStatus('');
		try {
			await selectModel(id);
			await this.loadConfig();
			this.setStatus('Aktif model değiştirildi.');
			await this.refreshStatus();
		} catch (e) {
			this.setStatus('Hata: ' + errText(e), true);
		}
	}

	/** Onay arayüzde alınır (ModelsTab); burada doğrudan silinir. */
	async handleDeleteModel(id: string): Promise<void> {
		this.setStatus('');
		try {
			await deleteModel(id);
			await this.loadCatalog();
			await this.loadDiskUsage();
			await this.loadConfig();
			this.setStatus('Model silindi.');
		} catch (e) {
			this.setStatus('Hata: ' + errText(e), true);
		}
	}

	async handleModelDownload(id: string): Promise<void> {
		this.modelDownloadID = id;
		this.modelDownload.begin('Başlatılıyor...');
		try {
			await downloadModel(id);
			this.modelDownload.started();
		} catch (e) {
			this.modelDownload.fail(errText(e));
		}
	}

	async #afterModelDownload(): Promise<void> {
		await this.loadCatalog();
		await this.loadConfig();
		await this.loadDiskUsage();
	}

	// ------------------------------------------------------------------ HuggingFace

	async handleHFSearch(): Promise<void> {
		this.hfError = '';
		this.hfFiles = [];
		const repo = this.hfRepoID.trim();
		if (!repo) return;
		this.hfLoading = true;
		try {
			if (this.huggingFaceToken) {
				// Token'ın arka uçta kullanılabilmesi için önce kaydedilir.
				await updateConfig(this.buildConfig());
			}
			this.hfFiles = (await listHuggingFaceGguf(repo)) ?? [];
		} catch (e) {
			this.hfError = errText(e);
		} finally {
			this.hfLoading = false;
		}
	}

	async handleHFDownload(filename: string): Promise<void> {
		this.modelDownloadID = 'hf:' + filename;
		this.modelDownload.begin('Başlatılıyor...');
		try {
			await downloadHuggingFaceModel(this.hfRepoID.trim(), filename);
			this.modelDownload.started();
		} catch (e) {
			this.modelDownload.fail(errText(e));
		}
	}

	// ------------------------------------------------------------------ sunucu

	async refreshStatus(): Promise<void> {
		try {
			this.serverStatus = await getLlmStatus();
		} catch {
			this.serverStatus = null;
		}
	}

	async refreshLog(): Promise<void> {
		try {
			this.serverLog = (await getServerLog()) ?? '';
		} catch {
			/* ignore */
		}
	}

	parseServerError(lastError: string): void {
		if (!lastError) {
			this.errorType = null;
			this.errorDetail = '';
			return;
		}
		if (lastError.startsWith('BELLEK_YETERSIZ:')) {
			this.errorType = 'ram';
			this.errorDetail = lastError.replace(/^BELLEK_YETERSIZ:\s*/, '');
		} else if (
			lastError.startsWith('MODEL_BOZUK:') ||
			lastError.startsWith('MODEL_YÜKLENEMEDI:') ||
			lastError.startsWith('MODEL_BULUNAMADI:')
		) {
			this.errorType = 'model';
			this.errorDetail = lastError.replace(/^[A-ZÜĞŞÇÖİ_]+:\s*/, '');
		} else if (lastError.startsWith('PORT_KULLANILIYOR:')) {
			this.errorType = 'port';
			this.errorDetail = lastError.replace(/^PORT_KULLANILIYOR:\s*/, '');
		} else {
			this.errorType = 'generic';
			this.errorDetail = lastError;
		}
	}

	async handleStart(): Promise<void> {
		this.setStatus('');
		this.serverLog = '';
		this.errorType = null;
		this.errorDetail = '';
		try {
			await startLlmServer();
			this.setStatus('Sunucu başlatılıyor... Model yükleniyor, bu birkaç dakika sürebilir.');
			this.#watchingStartup = true;
			await this.refreshStatus();
		} catch (e) {
			this.setStatus('Başlatma hatası: ' + errText(e), true);
		}
	}

	async handleStop(): Promise<void> {
		this.setStatus('');
		this.#watchingStartup = false;
		const session = this.#session;
		try {
			await stopLlmServer();
			this.setStatus('Sunucu durduruldu.');
			if (this.#stopRefreshTimer) clearTimeout(this.#stopRefreshTimer);
			this.#stopRefreshTimer = setTimeout(() => {
				this.#stopRefreshTimer = null;
				if (session === this.#session) void this.refreshStatus();
			}, 1000);
		} catch (e) {
			this.setStatus('Durdurma hatası: ' + errText(e), true);
		}
	}

	async toggleLog(): Promise<void> {
		this.showLog = !this.showLog;
		if (this.showLog) await this.refreshLog();
	}

	async #statusTick(session: number): Promise<void> {
		await this.refreshStatus();
		if (session !== this.#session) return;
		if (this.showLog || this.#watchingStartup) await this.refreshLog();
		if (session !== this.#session) return;

		const s = this.serverStatus;
		if (!s || !this.#watchingStartup) return;
		if (s.healthy) {
			this.setStatus('Sunucu hazır!');
			this.errorType = null;
			this.errorDetail = '';
			this.#watchingStartup = false;
		} else if (!s.running) {
			this.parseServerError(s.lastError);
			this.setStatus('Sunucu kapandı.', true);
			this.#watchingStartup = false;
		}
	}

	#stopStatusPoll(): void {
		if (this.#statusTimer) {
			clearInterval(this.#statusTimer);
			this.#statusTimer = null;
		}
	}
}
