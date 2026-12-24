import { Card, LoadingLines } from "@web/components/ui"
import { useWeights } from "@web/routes/_authenticated/app/produksi/_hooks/use-weights.ts"
import type { ReactElement } from "react"
import { LoadFailed } from "../load-failed.tsx"
import { RankingCard } from "./ranking-card.tsx"
import { WeightsForm } from "./weights-form.tsx"

export function WeightsTab(): ReactElement {
	const view = useWeights()
	return (
		<>
			{view.isLoading && (
				<Card className="overflow-hidden">
					<LoadingLines label="Memuat bobot…" />
				</Card>
			)}
			{view.failure && (
				<Card>
					<LoadFailed
						title="Bobot belum bisa dimuat"
						failure={view.failure}
						onRetry={view.retry}
						isRetrying={view.isRetrying}
					/>
				</Card>
			)}
			{view.isReady && (
				<div className="grid items-start gap-5 min-[1101px]:grid-cols-[minmax(0,1.9fr)_minmax(320px,1fr)]">
					<WeightsForm view={view} />
					<RankingCard
						rows={view.ranking}
						notice={view.rankingNotice}
						isLoading={view.isRankingLoading}
					/>
				</div>
			)}
		</>
	)
}
