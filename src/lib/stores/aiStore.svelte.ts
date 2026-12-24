// Devam eden AI isteğinin (tekil iyileştirme veya toplu tarama) ve editör
// işlemlerinin bileşenler arası paylaşılan durumu.
import type { ImprovementMode } from '$lib/api';

export type LLMState = 'off' | 'loading' | 'ready';

class AiStore {
	/** Bir AI isteği sürüyor. */
	processing = $state(false);
	/** LLM'den o ana dek akan metin (improve-stream olayı). */
	streamText = $state('');
	/** Her TipTap işleminde artar; toolbar/sayaç gibi türetilmiş arayüzü tazeler. */
	editorTick = $state(0);
	/** Araç çubuğunda seçili kip; düğmeler ve Ctrl+Shift+I kısayolu aynı kipi kullanır. */
	mode = $state<ImprovementMode>('fix');
}

export const aiStore = new AiStore();
