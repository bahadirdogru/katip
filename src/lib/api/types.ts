// Rust (src-tauri) <-> Svelte veri sözleşmesi.
// Rust tarafındaki struct'lar bu JSON şekline serileştirilir (camelCase; kısaltmalar aynen:
// minRAM, totalRAMBytes, vramMB, autoStartLLM, hasGPU, recommendedModelID ...).
// .kitap paket tipleri dosya biçimiyle aynı snake_case anahtarları kullanır.

export type ImprovementMode = 'fix' | 'shorten' | 'flow' | 'formal';
export type DiffType = 'equal' | 'insert' | 'delete';
export type ChangeType = 'spelling' | 'grammar' | 'style' | 'consistency';

export interface DiffItem {
	type: DiffType;
	text: string;
}

export interface DiffResult {
	paragraphId: string;
	summary: string;
	original: string;
	improved: string;
	diffs: DiffItem[];
	changeType?: ChangeType;
	ruleName?: string;
}

export interface AppConfig {
	modelPath: string;
	serverBinary: string;
	serverHost: string;
	serverPort: number;
	ctxSize: number;
	threads: number;
	systemPrompt: string;
	gpuLayers: number;
	/** "auto" | "cpu" | "cuda" | "vulkan" | "metal" ... */
	backend: string;
	autoStartLLM: boolean;
	huggingFaceToken: string;
}

export interface LlmStatus {
	running: boolean;
	healthy: boolean;
	endpoint: string;
	modelPath: string;
	/** Boş string = hata yok. */
	lastError: string;
}

export interface StreamProgress {
	text: string;
	streaming: boolean;
}

export interface DownloadProgress {
	status: string;
	/** 0-100; hata durumunda -1 */
	percent: number;
	downloaded: number;
	total: number;
	error?: string;
}

export type SetupState = 'ready' | 'zip_found' | 'llama_missing' | 'model_partial' | 'model_missing';

export interface SetupStatus {
	status: SetupState;
	llamaInstalled: boolean;
	llamaPath: string;
	zipExists: boolean;
	modelInstalled: boolean;
	modelPath: string;
	modelPartialBytes: number;
	recommendedModelID: string;
	defaultModelName: string;
	defaultModelSize: string;
	defaultModelID: string;
	hardwareSummary: string;
	recommendedBackend: string;
	hasGPU: boolean;
}

export interface LlamaServerInfo {
	installed: boolean;
	path: string;
	zipExists: boolean;
}

export interface ModelInfo {
	id: string;
	name: string;
	description: string;
	sizeLabel: string;
	sizeBytes: number;
	filename: string;
	url: string;
	language: string;
	minRAM: string;
	isDefault: boolean;
	fitStatus?: string;
	recommendedQuant?: string;
	quantTier?: string;
	familyId?: string;
}

export interface GpuInfo {
	id: string;
	name: string;
	vramMB: number;
	backend: string;
}

export interface HardwareProfile {
	totalRAMBytes: number;
	availableRAMBytes: number;
	usedRAMBytes: number;
	cpuCores: number;
	gpus: GpuInfo[];
	recommendedBackend: string;
	hasGPUAcceleration: boolean;
	platform: string;
	arch: string;
}

export interface SystemMonitor {
	totalRAMBytes: number;
	availableRAMBytes: number;
	usedRAMBytes: number;
	cpuCores: number;
	gpus: GpuInfo[];
	llmRunning: boolean;
	llmHealthy: boolean;
}

export interface DiskUsage {
	totalBytes: number;
	modelCount: number;
}

export interface HfRepoFile {
	filename: string;
	size: number;
	url: string;
}

export interface StyleViolation {
	ruleId: string;
	ruleName: string;
	original: string;
	suggestion: string;
	description: string;
}

// --- .kitap paketi (dosya biçimi anahtarları: snake_case, zamanlar RFC 3339) ---

export interface KitapMetadata {
	title: string;
	author: string;
	created_at: string;
	updated_at: string;
	plot_summary: string;
	base_font_size?: number;
	font_family?: string;
}

export interface KitapRevision {
	id: string;
	timestamp: string;
	author: string;
	change_log: string;
}

export interface KitapCommentReply {
	id: string;
	author: string;
	text: string;
	timestamp: string;
}

export interface KitapCommentThread {
	id: string;
	quote: string;
	resolved: boolean;
	replies: KitapCommentReply[];
}

export interface KitapDocument {
	metadata: KitapMetadata;
	history: KitapRevision[];
	comments: KitapCommentThread[];
	/** Editör içeriği (HTML) */
	content: string;
}
