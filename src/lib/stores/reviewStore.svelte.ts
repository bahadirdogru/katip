import type { ChangeType, DiffItem as ApiDiffItem, ImprovementMode } from '$lib/api';

export type { ChangeType, ImprovementMode };

export interface DiffItem extends ApiDiffItem {
	rejected?: boolean;
	accepted?: boolean;
}

export type ReviewKind = 'improvement' | 'consistency' | 'style' | 'grammar';
export type ReviewStatus = 'pending' | 'accepted' | 'rejected' | 'partial';

export interface Review {
	id: string;
	paragraphId: string;
	paragraphPos: number;
	selectionFrom?: number;
	selectionTo?: number;
	summary: string;
	original: string;
	improved: string;
	diffs: DiffItem[];
	status: ReviewStatus;
	mode?: ImprovementMode;
	kind?: ReviewKind;
	changeType?: ChangeType;
	ruleName?: string;
}

export function isOpen(review: Review): boolean {
	return review.status === 'pending' || review.status === 'partial';
}

class ReviewStore {
	reviews: Review[] = $state([]);
	activeReviewId: string | null = $state(null);

	addReview(review: Omit<Review, 'id' | 'status'>) {
		const id = `review-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
		this.reviews.push({
			...review,
			id,
			status: 'pending',
			kind: review.kind ?? 'improvement'
		});
		this.activeReviewId = id;
		return id;
	}

	get(id: string): Review | undefined {
		return this.reviews.find((r) => r.id === id);
	}

	acceptReview(id: string) {
		const review = this.get(id);
		if (review) {
			review.status = 'accepted';
			review.diffs.forEach((d) => {
				// Tek tek reddedilmiş parçalar kısmi onayda reddedilmiş kalır.
				if (d.type !== 'equal' && !d.rejected) d.accepted = true;
			});
		}
	}

	rejectReview(id: string) {
		const review = this.get(id);
		if (review) {
			review.status = 'rejected';
			review.diffs.forEach((d) => {
				if (d.type !== 'equal') d.rejected = true;
			});
		}
	}

	acceptDiffItem(reviewId: string, diffIndex: number) {
		const review = this.get(reviewId);
		if (!review) return;
		const diff = review.diffs[diffIndex];
		if (diff && diff.type !== 'equal') {
			diff.accepted = true;
			diff.rejected = false;
		}
		this.updatePartialStatus(review);
	}

	rejectDiffItem(reviewId: string, diffIndex: number) {
		const review = this.get(reviewId);
		if (!review) return;
		const diff = review.diffs[diffIndex];
		if (diff && diff.type !== 'equal') {
			diff.rejected = true;
			diff.accepted = false;
		}
		this.updatePartialStatus(review);
	}

	private updatePartialStatus(review: Review) {
		const changes = review.diffs.filter((d) => d.type !== 'equal');
		const allAccepted = changes.every((d) => d.accepted);
		const allRejected = changes.every((d) => d.rejected);
		if (allAccepted) review.status = 'accepted';
		else if (allRejected) review.status = 'rejected';
		else review.status = 'partial';
	}

	/**
	 * Kısmi kararlarla ortaya çıkan metin. Reddedilen parçalar özgün hâlinde kalır;
	 * henüz karar verilmemiş parçalar onaylanmış sayılır (editördeki önizlemeyle aynı).
	 */
	buildPartialImproved(review: Review): string {
		let result = '';
		for (const d of review.diffs) {
			if (d.type === 'equal') {
				result += d.text;
			} else if (d.type === 'delete') {
				if (d.rejected) result += d.text;
			} else if (d.type === 'insert') {
				if (!d.rejected) result += d.text;
			}
		}
		return result;
	}

	clearCompleted() {
		this.reviews = this.reviews.filter(isOpen);
	}

	removeReview(id: string) {
		this.reviews = this.reviews.filter((r) => r.id !== id);
		if (this.activeReviewId === id) {
			this.activeReviewId = this.pendingReviews[0]?.id ?? null;
		}
	}

	setActiveReview(id: string | null) {
		this.activeReviewId = id;
	}

	get pendingReviews(): Review[] {
		return this.reviews.filter(isOpen);
	}

	/** Etkin öneri hâlâ karar bekliyorsa onu döndürür. */
	get activeOpenReview(): Review | undefined {
		const active = this.activeReviewId ? this.get(this.activeReviewId) : undefined;
		return active && isOpen(active) ? active : undefined;
	}

	get nextPending(): Review | undefined {
		const pending = this.pendingReviews;
		if (!this.activeReviewId) return pending[0];
		const idx = pending.findIndex((r) => r.id === this.activeReviewId);
		return pending[idx + 1] ?? pending[0];
	}

	get prevPending(): Review | undefined {
		const pending = this.pendingReviews;
		if (!this.activeReviewId) return pending[pending.length - 1];
		const idx = pending.findIndex((r) => r.id === this.activeReviewId);
		return pending[idx - 1] ?? pending[pending.length - 1];
	}

	clear() {
		this.reviews = [];
		this.activeReviewId = null;
	}
}

export const reviewStore = new ReviewStore();
