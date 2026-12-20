// Rust -> Svelte olayları (polling yerine tercih edilir; polling komutları da mevcuttur).
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { DownloadProgress, StreamProgress } from "./types";

export const EVENT_IMPROVE_STREAM = "improve-stream";
export const EVENT_DOWNLOAD_PROGRESS = "download-progress";

export interface DownloadProgressEvent {
  kind:
    | "llama"
    | "model"
    | "dilbilgisi"
    | "baglam"
    | "anlam"
    | "varlik"
    | "noktalama"
    | "duygu";
  progress: DownloadProgress;
}

/** LLM akışı sırasında biriken metin; istek bitince streaming=false ile son bir olay gelir. */
export const onImproveStream = (
  cb: (p: StreamProgress) => void,
): Promise<UnlistenFn> =>
  listen<StreamProgress>(EVENT_IMPROVE_STREAM, (e) => cb(e.payload));

/** llama-server ('llama'), model ('model') , dil bilgisi modeli ('dilbilgisi') bağlam modeli ('baglam'), anlamsal arama modeli ('anlam') ve çözümleme modelleri ('varlik', 'noktalama', 'duygu') indirme ilerlemesi. percent=100 bitti, -1 hata. */
export const onDownloadProgress = (
  cb: (e: DownloadProgressEvent) => void,
): Promise<UnlistenFn> =>
  listen<DownloadProgressEvent>(EVENT_DOWNLOAD_PROGRESS, (e) => cb(e.payload));
