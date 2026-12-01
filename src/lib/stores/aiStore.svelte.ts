// Devam eden AI isteğinin (tekil iyileştirme veya toplu tarama) ve editör
// işlemlerinin bileşenler arası paylaşılan durumu.
export type LLMState = 'off' | 'loading' | 'ready';

class AiStore {
	/** Bir AI isteği sürüyor. */
	processing = $state(false);
	/** LLM'den o ana dek akan metin (improve-stream olayı). */
	streamText = $state('');
	/** Her TipTap işleminde artar; toolbar/sayaç gibi türetilmiş arayüzü tazeler. */
	editorTick = $state(0);
}

export const aiStore = new AiStore();
