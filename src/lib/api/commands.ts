// Tauri komut sarmalayıcıları. Her fonksiyon src-tauri/src/commands.rs içindeki
// tırnak içindeki adla (snake_case) tanımlı #[tauri::command] ile birebir eşleşir.
// Argüman anahtarları camelCase'dir (Tauri, Rust tarafında snake_case'e çevirir).
// Hata durumunda Promise, Türkçe bir hata metni (string) ile reddedilir.
import { invoke } from './kopru';
import type {
	AppConfig,
	DiffResult,
	DiskUsage,
	DownloadProgress,
	HardwareProfile,
	HfRepoFile,
	ImprovementMode,
	KitapDocument,
	LlamaServerInfo,
	LlmStatus,
	ModelInfo,
	SetupStatus,
	StreamProgress,
	StyleViolation,
	SystemMonitor
} from './types';

// --- AI metin işlemleri ---
export const improveParagraph = (
	paragraphId: string,
	text: string,
	plotSummary: string,
	mode: ImprovementMode
) => invoke<DiffResult>('improve_paragraph', { paragraphId, text, plotSummary, mode });

export const improveSelection = (
	selectionId: string,
	text: string,
	plotSummary: string,
	mode: ImprovementMode
) => invoke<DiffResult>('improve_selection', { selectionId, text, plotSummary, mode });

export const cancelImprovement = () => invoke<void>('cancel_improvement');
export const getImproveStreamProgress = () => invoke<StreamProgress>('get_improve_stream_progress');
export const generatePlotSummary = (fullText: string) =>
	invoke<string>('generate_plot_summary', { fullText });
export const checkConsistency = (text: string, plotSummary: string) =>
	invoke<string>('check_consistency', { text, plotSummary });

// --- .tarz profilleri ---
export const getTarzProfiles = () => invoke<string[]>('get_tarz_profiles');
export const checkTarzStyle = (profileName: string, text: string) =>
	invoke<StyleViolation[]>('check_tarz_style', { profileName, text });

// --- Ayarlar ---
export const getConfig = () => invoke<AppConfig>('get_config');
export const updateConfig = (cfg: AppConfig) => invoke<void>('update_config', { cfg });

// --- llama-server yaşam döngüsü ---
export const getLlmStatus = () => invoke<LlmStatus>('get_llm_status');
export const getServerLog = () => invoke<string>('get_server_log');
export const startLlmServer = () => invoke<void>('start_llm_server');
export const stopLlmServer = () => invoke<void>('stop_llm_server');

// --- Kurulum / llama-server indirme ---
export const checkSetupStatus = () => invoke<SetupStatus>('check_setup_status');
export const checkLlamaServer = () => invoke<LlamaServerInfo>('check_llama_server');
export const downloadLlamaServer = () => invoke<void>('download_llama_server');
export const downloadLlamaServerForBackend = (backend: string) =>
	invoke<void>('download_llama_server_for_backend', { backend });
export const reextractLlamaServer = () => invoke<void>('reextract_llama_server');
export const getDownloadProgress = () => invoke<DownloadProgress>('get_download_progress');

// --- Modeller ---
export const getModelCatalog = () => invoke<ModelInfo[]>('get_model_catalog');
export const getInstalledModels = () => invoke<string[]>('get_installed_models');
export const downloadModel = (modelId: string) => invoke<void>('download_model', { modelId });
export const getModelDownloadProgress = () =>
	invoke<DownloadProgress>('get_model_download_progress');
export const selectModel = (modelId: string) => invoke<void>('select_model', { modelId });
export const deleteModel = (modelId: string) => invoke<void>('delete_model', { modelId });
export const getDiskUsage = () => invoke<DiskUsage>('get_disk_usage');
export const listHuggingFaceGguf = (repoId: string) =>
	invoke<HfRepoFile[]>('list_hugging_face_gguf', { repoId });
export const downloadHuggingFaceModel = (repoId: string, filename: string) =>
	invoke<void>('download_hugging_face_model', { repoId, filename });

// --- Donanım ---
export const getHardwareProfile = () => invoke<HardwareProfile>('get_hardware_profile');
export const refreshHardwareProfile = () => invoke<HardwareProfile>('refresh_hardware_profile');
export const getSystemMonitor = () => invoke<SystemMonitor>('get_system_monitor');

// --- .kitap paketi ---
export const saveKitap = (filePath: string, doc: KitapDocument) =>
	invoke<void>('save_kitap', { filePath, doc });
export const loadKitap = (filePath: string) => invoke<KitapDocument>('load_kitap', { filePath });

/** İçe aktarılan belge: düzenleyiciye konacak sade HTML. */
export interface IceAktarilan {
	html: string;
	/** Uzantısız dosya adı */
	ad: string;
	paragraf: number;
	/** Kullanıcıya gösterilecek not (ör. PDF'te paragrafların tahminî olduğu) */
	not: string | null;
	/** PDF'te metni olmayan (taranmış, metin tanıma gerektiren) sayfa sayısı; öteki türlerde 0 */
	taranmisSayfa: number;
	/** Metin tanıma sonrası otomatik Türkçe düzeltme sayısı; metin tanıma dışında 0 */
	duzeltme: number;
}

/**
 * Word (.docx), InDesign (.icml), PDF ya da düz metin (.txt, .md) dosyasını içe aktarır. Görüntü dosyaları hata
 * verir (metin tanıma ile aktarılır); tümüyle taranmış PDF boş sonuç ve `taranmisSayfa` döner.
 */
export const belgeIceAktar = (yol: string) => invoke<IceAktarilan>('belge_ice_aktar', { yol });

/** Desteklenen görüntü uzantıları (metin tanıma ile içe aktarılır). */
export const GORUNTU_UZANTILARI = ['png', 'jpg', 'jpeg', 'tif', 'tiff', 'bmp', 'webp'];

/**
 * Görüntü dosyasını ya da PDF'i metin tanıma (OCR) ile içe aktarır; PDF'in metinli sayfaları
 * olduğu gibi alınır. İlerleme `ocr-ilerleme` olayıyla gelir. Model kurulu değilse
 * "Metin tanıma modeli kurulu değil." hatası, iptal edilirse "İptal edildi." hatası verir.
 */
export const ocrIceAktar = (yol: string) => invoke<IceAktarilan>('ocr_ice_aktar', { yol });

/** Süren metin tanıma işini iptal eder (o anda tanınan sayfalar bitince durur). */
export const ocrIptal = () => invoke<void>('ocr_iptal');

/** Dışa aktarılan metin parçası (aynı biçimde). Satır sonu, metin içinde "\n" ile gösterilir. */
export interface DisaAktarmaParcasi {
	metin: string;
	kalin?: boolean;
	italik?: boolean;
	altiCizili?: boolean;
	ustuCizili?: boolean;
	ustSimge?: boolean;
	altSimge?: boolean;
	/** Yabancı dildeki söz: dil kodu ("en", "fr"…) */
	dil?: string;
	/** Dipnot: `metin` boştur, dipnotun metni buradadır */
	dipnot?: string;
}

/** Dışa aktarılan blok: başlık (h1, h2) ya da paragraf. */
export interface DisaAktarmaBlogu {
	tur: 'h1' | 'h2' | 'p';
	ortali?: boolean;
	/** Başlık düzeyi (1–6) */
	duzey?: number;
	/** Hizalama: "right" ya da "justify" (ortalama için `ortali`) */
	hiza?: string;
	/** Alıntı (blockquote) içindeki paragraf */
	alinti?: boolean;
	parcalar: DisaAktarmaParcasi[];
}

/**
 * Belgeyi Word (.docx), InDesign/InCopy (.icml) ya da düz metin (.txt) olarak yazar; biçim
 * uzantıdan seçilir.
 * `hecele` açıksa hece sınırlarına yumuşak tire konur (baskıda satır sonu bölmesi).
 */
export const belgeDisaAktar = (yol: string, bloklar: DisaAktarmaBlogu[], hecele: boolean) =>
	invoke<void>('belge_disa_aktar', { yol, bloklar, hecele });
